//! Processor, memory, disks, network traffic. Read only while something shows them.
use std::collections::HashMap;
use std::ffi::{c_char, c_void, CStr};
use std::time::{Duration, Instant};
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::NetworkManagement::IpHelper::*;
use windows::Win32::Storage::FileSystem::*;
use windows::Win32::System::Diagnostics::ToolHelp::*;
use windows::Win32::System::Ioctl::*;
use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryExW, LOAD_LIBRARY_SEARCH_SYSTEM32};
use windows::Win32::System::Power::{CallNtPowerInformation, ProcessorInformation};
use windows::Win32::System::ProcessStatus::*;
use windows::Win32::System::SystemInformation::*;
use windows::Win32::System::Threading::*;
use windows::Win32::System::IO::DeviceIoControl;

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Gpu {
    pub name: String,
    /// 0–1.
    pub load: f32,
    pub temp_c: u32,
    pub vram_used: u64,
    pub vram_total: u64,
    pub power_w: f32,
    pub fan_pct: Option<u32>,
    pub clock_mhz: u32,
}

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Disk {
    pub letter: char,
    pub label: String,
    pub free: u64,
    pub total: u64,
    /// How much of the time the drive it is on was at work, 0–1.
    pub busy: f32,
    /// Bytes per second.
    pub read_bps: f64,
    pub write_bps: f64,
}
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Stats {
    /// 0–1.
    pub cpu: f32,
    pub cpu_mhz: u32,
    pub processes: u32,
    pub threads: u32,
    pub uptime_secs: u64,
    pub mem_used: u64,
    pub mem_avail: u64,
    pub mem_total: u64,
    pub mem_commit: u64,
    pub mem_commit_limit: u64,
    pub disks: Vec<Disk>,
    /// Bytes per second.
    pub down: f64,
    pub up: f64,
    /// Bytes since monitoring began.
    pub net_rx_total: u64,
    pub net_tx_total: u64,
    /// Bits per second.
    pub net_link_bps: u64,
    pub gpu: Option<Gpu>,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Process {
    pub exe: String,
    pub cpu: f32,
    pub memory: u64,
}

#[repr(C)]
struct NvmlUtil {
    gpu: u32,
    memory: u32,
}
#[repr(C)]
struct NvmlMem {
    total: u64,
    free: u64,
    used: u64,
}

struct Nvml {
    lib: HMODULE,
    shutdown: unsafe extern "C" fn() -> i32,
    dev: *mut c_void,
    name: String,
    util: unsafe extern "C" fn(*mut c_void, *mut NvmlUtil) -> i32,
    temp: unsafe extern "C" fn(*mut c_void, u32, *mut u32) -> i32,
    mem: unsafe extern "C" fn(*mut c_void, *mut NvmlMem) -> i32,
    power: Option<unsafe extern "C" fn(*mut c_void, *mut u32) -> i32>,
    fan: Option<unsafe extern "C" fn(*mut c_void, *mut u32) -> i32>,
    clock: Option<unsafe extern "C" fn(*mut c_void, u32, *mut u32) -> i32>,
}
unsafe impl Send for Nvml {}

impl Nvml {
    fn open() -> Option<Self> {
        unsafe {
            let lib = LoadLibraryExW(w!("nvml.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32).ok()?;
            let init: unsafe extern "C" fn() -> i32 = std::mem::transmute(GetProcAddress(lib, s!("nvmlInit_v2"))?);
            let Some(shutdown_p) = GetProcAddress(lib, s!("nvmlShutdown")) else {
                let _ = FreeLibrary(lib);
                return None;
            };
            let shutdown: unsafe extern "C" fn() -> i32 = std::mem::transmute(shutdown_p);
            if init() != 0 {
                let _ = FreeLibrary(lib);
                return None;
            }
            let fail = |lib: HMODULE, shutdown: unsafe extern "C" fn() -> i32| {
                shutdown();
                let _ = FreeLibrary(lib);
            };
            let (Some(get_dev_p), Some(util_p), Some(temp_p), Some(mem_p)) = (
                GetProcAddress(lib, s!("nvmlDeviceGetHandleByIndex_v2")),
                GetProcAddress(lib, s!("nvmlDeviceGetUtilizationRates")),
                GetProcAddress(lib, s!("nvmlDeviceGetTemperature")),
                GetProcAddress(lib, s!("nvmlDeviceGetMemoryInfo")),
            ) else {
                fail(lib, shutdown);
                return None;
            };
            let get_dev: unsafe extern "C" fn(u32, *mut *mut c_void) -> i32 = std::mem::transmute(get_dev_p);
            let mut dev = std::ptr::null_mut();
            if get_dev(0, &mut dev) != 0 || dev.is_null() {
                fail(lib, shutdown);
                return None;
            }
            let name = GetProcAddress(lib, s!("nvmlDeviceGetName"))
                .and_then(|p| {
                    let f: unsafe extern "C" fn(*mut c_void, *mut c_char, u32) -> i32 = std::mem::transmute(p);
                    let mut buf = [0i8; 96];
                    (f(dev, buf.as_mut_ptr(), buf.len() as u32) == 0).then(|| CStr::from_ptr(buf.as_ptr()).to_string_lossy().into_owned())
                })
                .unwrap_or_else(|| "NVIDIA GPU".into());
            Some(Self {
                lib,
                shutdown,
                dev,
                name,
                util: std::mem::transmute::<unsafe extern "system" fn() -> isize, unsafe extern "C" fn(*mut c_void, *mut NvmlUtil) -> i32>(util_p),
                temp: std::mem::transmute::<unsafe extern "system" fn() -> isize, unsafe extern "C" fn(*mut c_void, u32, *mut u32) -> i32>(temp_p),
                mem: std::mem::transmute::<unsafe extern "system" fn() -> isize, unsafe extern "C" fn(*mut c_void, *mut NvmlMem) -> i32>(mem_p),
                power: GetProcAddress(lib, s!("nvmlDeviceGetPowerUsage")).map(|p| std::mem::transmute::<unsafe extern "system" fn() -> isize, unsafe extern "C" fn(*mut c_void, *mut u32) -> i32>(p)),
                fan: GetProcAddress(lib, s!("nvmlDeviceGetFanSpeed")).map(|p| std::mem::transmute::<unsafe extern "system" fn() -> isize, unsafe extern "C" fn(*mut c_void, *mut u32) -> i32>(p)),
                clock: GetProcAddress(lib, s!("nvmlDeviceGetClockInfo")).map(|p| std::mem::transmute::<unsafe extern "system" fn() -> isize, unsafe extern "C" fn(*mut c_void, u32, *mut u32) -> i32>(p)),
            })
        }
    }
    fn read(&self) -> Gpu {
        let mut u = NvmlUtil { gpu: 0, memory: 0 };
        let mut temp_c = 0u32;
        let mut mem = NvmlMem { total: 0, free: 0, used: 0 };
        let mut power_mw = 0u32;
        let mut fan_pct = 0u32;
        let mut clock_mhz = 0u32;
        unsafe {
            let load = if (self.util)(self.dev, &mut u) == 0 { (u.gpu as f32 / 100.0).clamp(0.0, 1.0) } else { 0.0 };
            if (self.temp)(self.dev, 0, &mut temp_c) != 0 {
                temp_c = 0;
            }
            if (self.mem)(self.dev, &mut mem) != 0 {
                mem = NvmlMem { total: 0, free: 0, used: 0 };
            }
            let power_w = self.power.filter(|f| f(self.dev, &mut power_mw) == 0).map_or(0.0, |_| power_mw as f32 / 1000.0);
            let fan = self.fan.and_then(|f| (f(self.dev, &mut fan_pct) == 0).then_some(fan_pct));
            if !self.clock.is_some_and(|f| f(self.dev, 0, &mut clock_mhz) == 0) {
                clock_mhz = 0;
            }
            Gpu { name: self.name.clone(), load, temp_c, vram_used: mem.used, vram_total: mem.total, power_w, fan_pct: fan, clock_mhz }
        }
    }
}

impl Drop for Nvml {
    fn drop(&mut self) {
        unsafe {
            (self.shutdown)();
            let _ = FreeLibrary(self.lib);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct ProcessorPowerInfo {
    number: u32,
    max_mhz: u32,
    current_mhz: u32,
    mhz_limit: u32,
    max_idle_state: u32,
    current_idle_state: u32,
}

fn cpu_base_mhz() -> u32 {
    unsafe {
        let mut si = SYSTEM_INFO::default();
        GetSystemInfo(&mut si);
        let n = (si.dwNumberOfProcessors as usize).clamp(1, 256);
        let mut buf = vec![ProcessorPowerInfo::default(); n];
        let bytes = (n * size_of::<ProcessorPowerInfo>()) as u32;
        if CallNtPowerInformation(ProcessorInformation, None, 0, Some(buf.as_mut_ptr().cast()), bytes).is_err() {
            return 0;
        }
        let max = buf.iter().map(|p| p.max_mhz).max().unwrap_or(0);
        if max > 0 { max } else { buf.iter().map(|p| p.current_mhz).max().unwrap_or(0) }
    }
}

#[repr(C)]
struct PdhFmtValue {
    status: u32,
    double_value: f64,
}
const PDH_FMT_DOUBLE: u32 = 0x0000_0200;

#[link(name = "pdh", kind = "raw-dylib")]
extern "system" {
    fn PdhOpenQueryW(data_source: PCWSTR, user_data: usize, query: *mut *mut c_void) -> u32;
    fn PdhAddEnglishCounterW(query: *mut c_void, path: PCWSTR, user_data: usize, counter: *mut *mut c_void) -> u32;
    fn PdhCollectQueryData(query: *mut c_void) -> u32;
    fn PdhGetFormattedCounterValue(counter: *mut c_void, format: u32, counter_type: *mut u32, value: *mut PdhFmtValue) -> u32;
    fn PdhCloseQuery(query: *mut c_void) -> u32;
}

/// Real-time effective CPU frequency, matching Windows Task Manager (`Base * % Processor Performance`).
struct CpuFreq {
    query: *mut c_void,
    perf: *mut c_void,
    freq: *mut c_void,
    base_mhz: u32,
}
unsafe impl Send for CpuFreq {}

impl CpuFreq {
    fn open() -> Option<Self> {
        unsafe {
            let mut query = std::ptr::null_mut();
            if PdhOpenQueryW(PCWSTR::null(), 0, &mut query) != 0 || query.is_null() {
                return None;
            }
            let mut perf = std::ptr::null_mut();
            if PdhAddEnglishCounterW(query, w!(r"\Processor Information(_Total)\% Processor Performance"), 0, &mut perf) != 0 || perf.is_null() {
                PdhCloseQuery(query);
                return None;
            }
            let mut freq = std::ptr::null_mut();
            if PdhAddEnglishCounterW(query, w!(r"\Processor Information(_Total)\Processor Frequency"), 0, &mut freq) != 0 {
                freq = std::ptr::null_mut();
            }
            let _ = PdhCollectQueryData(query);
            Some(Self { query, perf, freq, base_mhz: cpu_base_mhz() })
        }
    }
    fn read(&self) -> u32 {
        unsafe {
            if PdhCollectQueryData(self.query) != 0 {
                return self.base_mhz;
            }
            let mut base = self.base_mhz as f64;
            if !self.freq.is_null() {
                let mut v = PdhFmtValue { status: 0, double_value: 0.0 };
                if PdhGetFormattedCounterValue(self.freq, PDH_FMT_DOUBLE, std::ptr::null_mut(), &mut v) == 0 && v.status <= 1 && v.double_value > 0.0 {
                    base = v.double_value;
                }
            }
            let mut perf = PdhFmtValue { status: 0, double_value: 0.0 };
            if PdhGetFormattedCounterValue(self.perf, PDH_FMT_DOUBLE, std::ptr::null_mut(), &mut perf) == 0 && perf.status <= 1 && perf.double_value > 0.0 {
                (base * perf.double_value / 100.0).round() as u32
            } else {
                base.round() as u32
            }
        }
    }
}

impl Drop for CpuFreq {
    fn drop(&mut self) {
        unsafe {
            let _ = PdhCloseQuery(self.query);
        }
    }
}

fn perf_info() -> (u32, u32, u64, u64) {
    let mut pi = PERFORMANCE_INFORMATION { cb: size_of::<PERFORMANCE_INFORMATION>() as u32, ..Default::default() };
    unsafe {
        if GetPerformanceInfo(&mut pi, pi.cb).is_ok() {
            let page = pi.PageSize as u64;
            (pi.ProcessCount, pi.ThreadCount, (pi.CommitTotal as u64).saturating_mul(page), (pi.CommitLimit as u64).saturating_mul(page))
        } else {
            (0, 0, 0, 0)
        }
    }
}

#[derive(Default)]
pub struct Sampler {
    cpu: (u64, u64),
    net: Option<(u64, u64, Instant)>,
    net_base: Option<(u64, u64)>,
    /// `(idle, clock, bytes_read, bytes_written, at)` of each drive, by its number.
    drives: HashMap<u32, (i64, i64, i64, i64, Instant)>,
    /// `(creation_time, kernel + user)` per PID for `top()`.
    per_process: HashMap<u32, (u64, u64)>,
    process_total: u64,
    top_at: Option<Instant>,
    cpu_freq: Option<Option<CpuFreq>>,
    nvml: Option<Option<Nvml>>,
}

fn ft(t: FILETIME) -> u64 {
    (t.dwHighDateTime as u64) << 32 | t.dwLowDateTime as u64
}
fn cpu_times() -> (u64, u64) {
    let (mut i, mut k, mut u) = Default::default();
    unsafe {
        let _ = GetSystemTimes(Some(&mut i), Some(&mut k), Some(&mut u));
    }
    // Kernel time includes idle time.
    (ft(i), ft(k) + ft(u))
}

impl Sampler {
    pub fn sample(&mut self, disks: bool, disk_activity: bool, gpu: bool) -> Stats {
        let (idle, total) = cpu_times();
        let (di, dt) = (idle.saturating_sub(self.cpu.0), total.saturating_sub(self.cpu.1));
        let first = self.cpu.1 == 0;
        self.cpu = (idle, total);
        let mut m = MEMORYSTATUSEX { dwLength: size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
        unsafe {
            let _ = GlobalMemoryStatusEx(&mut m);
        }
        let (rx, tx, link_bps) = traffic();
        let now = Instant::now();
        let (mut down, mut up) = (0.0, 0.0);
        if let Some((r0, t0, at)) = self.net {
            let s = (now - at).as_secs_f64().max(0.001);
            (down, up) = (rx.saturating_sub(r0) as f64 / s, tx.saturating_sub(t0) as f64 / s);
        }
        self.net = Some((rx, tx, now));
        let base = *self.net_base.get_or_insert((rx, tx));
        let (processes, threads, mem_commit, mem_commit_limit) = perf_info();
        let mut list = if disks { self::disks() } else { vec![] };
        if disk_activity && !list.is_empty() {
            self.activity(&mut list);
        } else {
            self.drives.clear();
        }
        let gpu_now = if gpu {
            self.nvml.get_or_insert_with(Nvml::open).as_ref().map(Nvml::read)
        } else {
            None
        };
        Stats {
            cpu: if first || dt == 0 { 0.0 } else { 1.0 - di as f32 / dt as f32 },
            cpu_mhz: self.cpu_freq.get_or_insert_with(CpuFreq::open).as_ref().map_or_else(cpu_base_mhz, CpuFreq::read),
            processes,
            threads,
            uptime_secs: unsafe { GetTickCount64() } / 1000,
            mem_used: m.ullTotalPhys - m.ullAvailPhys,
            mem_avail: m.ullAvailPhys,
            mem_total: m.ullTotalPhys,
            mem_commit,
            mem_commit_limit,
            disks: list,
            down,
            up,
            net_rx_total: rx.saturating_sub(base.0),
            net_tx_total: tx.saturating_sub(base.1),
            net_link_bps: link_bps,
            gpu: gpu_now,
        }
    }

    /// Partitions of one drive share its activity, as in Task Manager.
    fn activity(&mut self, disks: &mut [Disk]) {
        let mut seen = HashMap::new();
        let at = Instant::now();
        for d in disks {
            let Some(n) = drive(d.letter) else { continue };
            let Some(now) = seen.get(&n).copied().or_else(|| drive_times(n).map(|t| (t.0, t.1, t.2, t.3, at))) else { continue };
            seen.insert(n, now);
            if let Some(was) = self.drives.get(&n) {
                d.busy = busy((was.0, was.1), (now.0, now.1));
                let s = now.4.saturating_duration_since(was.4).as_secs_f64().max(0.001);
                d.read_bps = (now.2 - was.2).max(0) as f64 / s;
                d.write_bps = (now.3 - was.3).max(0) as f64 / s;
            }
        }
        self.drives = seen;
    }

    /// Drop cached per-process timings so reopening the widget starts fresh.
    pub fn clear_top(&mut self) {
        self.per_process.clear();
        self.process_total = 0;
        self.top_at = None;
    }

    /// The hungriest programs, processes of one program added together.
    pub fn top(&mut self, n: usize, by_memory: bool) -> Vec<Process> {
        let now = Instant::now();
        // When the widget was closed (e.g. with no stats island on the bar), old deltas are stale.
        if self.top_at.is_some_and(|t| now.saturating_duration_since(t) > Duration::from_secs(5)) {
            self.clear_top();
        }
        let mut by_exe: HashMap<String, (f32, u64)> = HashMap::new();
        let mut seen = HashMap::with_capacity(self.per_process.len());
        let (_, total) = cpu_times();
        let dt = total.saturating_sub(self.process_total).max(1);
        let mut buf = [0u16; 1024];
        unsafe {
            let Ok(s) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else { return vec![] };
            let mut e = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
            let mut more = Process32FirstW(s, &mut e).is_ok();
            while more {
                let pid = e.th32ProcessID;
                if let Some(p) = (pid > 4).then(|| OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()).flatten() {
                    let mut c = PROCESS_MEMORY_COUNTERS_EX::default();
                    let _ = GetProcessMemoryInfo(p, &mut c as *mut _ as _, size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32);
                    let (mut a, mut b, mut k, mut u) = Default::default();
                    let _ = GetProcessTimes(p, &mut a, &mut b, &mut k, &mut u);
                    let mut len = buf.len() as u32;
                    let exe = QueryFullProcessImageNameW(p, PROCESS_NAME_WIN32, PWSTR(buf.as_mut_ptr()), &mut len).map(|_| String::from_utf16_lossy(&buf[..len as usize])).unwrap_or_default();
                    let _ = CloseHandle(p);
                    let (created, used) = (ft(a), ft(k) + ft(u));
                    let cpu = process_cpu(self.per_process.get(&pid).copied(), created, used, dt);
                    seen.insert(pid, (created, used));
                    if !exe.is_empty() {
                        let entry = by_exe.entry(exe).or_insert((0.0, 0));
                        entry.0 += cpu;
                        entry.1 += c.PrivateUsage as u64;
                    }
                }
                more = Process32NextW(s, &mut e).is_ok();
            }
            let _ = CloseHandle(s);
        }
        self.per_process = seen;
        self.process_total = total;
        self.top_at = Some(now);
        let mut out: Vec<Process> = by_exe.into_iter().map(|(exe, (cpu, memory))| Process { exe, cpu, memory }).collect();
        if by_memory {
            out.sort_by_key(|p| std::cmp::Reverse(p.memory));
        } else {
            out.sort_by(|a, b| b.cpu.total_cmp(&a.cpu).then(b.memory.cmp(&a.memory)));
        }
        out.truncate(n);
        out
    }
}

fn process_cpu(old: Option<(u64, u64)>, created: u64, used: u64, dt: u64) -> f32 {
    match old {
        // Ignore a reused PID so a new process does not inherit an old one's CPU delta.
        Some((old_created, old_used)) if old_created == created && dt > 0 => used.saturating_sub(old_used) as f32 / dt as f32,
        _ => 0.0,
    }
}

fn traffic() -> (u64, u64, u64) {
    unsafe {
        // Only the interface that leads to the internet; virtual ones would count twice.
        let mut i = 0u32;
        if GetBestInterface(u32::from_le_bytes([1, 1, 1, 1]), &mut i) != 0 {
            return (0, 0, 0);
        }
        let mut row = MIB_IF_ROW2 { InterfaceIndex: i, ..Default::default() };
        if GetIfEntry2(&mut row).is_err() {
            return (0, 0, 0);
        }
        (row.InOctets, row.OutOctets, row.ReceiveLinkSpeed)
    }
}

/// The part of the time between two readings of (idle time, clock) that was not idle.
fn busy(was: (i64, i64), now: (i64, i64)) -> f32 {
    let (idle, time) = (now.0 - was.0, now.1 - was.1);
    if time <= 0 {
        return 0.0;
    }
    (1.0 - idle as f64 / time as f64).clamp(0.0, 1.0) as f32
}
/// Ask a drive something that needs no rights and does not wake it up.
fn ask<T: Default>(path: &str, code: u32) -> Option<T> {
    unsafe {
        let h = CreateFileW(&HSTRING::from(path), 0, FILE_SHARE_READ | FILE_SHARE_WRITE, None, OPEN_EXISTING, Default::default(), None).ok()?;
        let (mut out, mut n) = (T::default(), 0u32);
        let done = DeviceIoControl(h, code, None, 0, Some(&mut out as *mut T as _), size_of::<T>() as u32, Some(&mut n), None);
        let _ = CloseHandle(h);
        done.ok().map(|_| out)
    }
}
/// The number of the drive a letter is on. A volume over several drives has none.
fn drive(letter: char) -> Option<u32> {
    ask::<STORAGE_DEVICE_NUMBER>(&format!(r"\\.\{letter}:"), IOCTL_STORAGE_GET_DEVICE_NUMBER).map(|d| d.DeviceNumber)
}
fn drive_times(n: u32) -> Option<(i64, i64, i64, i64)> {
    ask::<DISK_PERFORMANCE>(&format!(r"\\.\PhysicalDrive{n}"), IOCTL_DISK_PERFORMANCE).map(|p| (p.IdleTime, p.QueryTime, p.BytesRead, p.BytesWritten))
}

/// The letters of the disks that are built in, or behave like it.
pub(crate) fn fixed() -> Vec<char> {
    const FIXED: u32 = 3;
    let mask = unsafe { GetLogicalDrives() };
    let letters = (0..26u32).filter(|i| mask & (1 << i) != 0).map(|i| (b'A' + i as u8) as char);
    letters.filter(|l| unsafe { GetDriveTypeW(&HSTRING::from(format!("{l}:\\"))) == FIXED }).collect()
}
pub fn disks() -> Vec<Disk> {
    fixed()
        .into_iter()
        .filter_map(|letter| unsafe {
            let root = HSTRING::from(format!("{letter}:\\"));
            let (mut free, mut total) = (0u64, 0u64);
            GetDiskFreeSpaceExW(&root, Some(&mut free), Some(&mut total), None).ok()?;
            let mut b = [0u16; 64];
            let _ = GetVolumeInformationW(&root, Some(&mut b), None, None, None, None);
            (total > 0).then(|| Disk { letter, label: crate::util::text(&b), free, total, busy: 0.0, read_bps: 0.0, write_bps: 0.0 })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn activity_is_the_time_not_idle() {
        assert_eq!(busy((0, 0), (75, 100)), 0.25);
        assert_eq!(busy((50, 100), (50, 200)), 1.0);
        // The two clocks are not read at the very same moment.
        assert_eq!(busy((0, 0), (101, 100)), 0.0);
        assert_eq!(busy((10, 100), (10, 100)), 0.0);
        // After a drive was taken out and another has its number.
        assert_eq!(busy((500, 900), (1, 2)), 0.0);
    }
    #[test]
    fn process_cpu_ignores_reused_pids_and_clears_state() {
        assert_eq!(process_cpu(None, 10, 50, 100), 0.0);
        assert_eq!(process_cpu(Some((10, 20)), 10, 45, 100), 0.25);
        assert_eq!(process_cpu(Some((10, 20)), 99, 45, 100), 0.0);
        let mut s = Sampler { process_total: 123, top_at: Some(Instant::now()), ..Default::default() };
        s.per_process.insert(42, (10, 20));
        s.clear_top();
        assert!(s.per_process.is_empty());
        assert_eq!(s.process_total, 0);
        assert!(s.top_at.is_none());
    }
    #[test]
    fn sample_skips_disks_and_clears_drive_history_when_unused() {
        let mut s = Sampler::default();
        s.drives.insert(0, (10, 20, 0, 0, Instant::now()));
        let out = s.sample(false, false, false);
        assert!(out.disks.is_empty());
        assert!(s.drives.is_empty());
    }
}
