//! Zephfetch fastfetch but better lmao!?

use std::process::{exit, Command, Stdio};
use sysinfo::System;

#[cfg(windows)]
use winreg::enums::*;
#[cfg(windows)]
use winreg::RegKey;

#[cfg(windows)]
#[repr(C)]
struct MEMORYSTATUSEX {
    dw_length: u32,
    dw_memory_load: u32,
    ull_total_phys: u64,
    ull_avail_phys: u64,
    ull_total_page_file: u64,
    ull_avail_page_file: u64,
    ull_total_virtual: u64,
    ull_avail_virtual: u64,
    ull_avail_extended_virtual: u64,
}
// this whole thing was made for linux/macos/windows btw so you can larp ultra!
#[cfg(windows)]
#[link(name = "kernel32")]
extern "system" {
    fn GlobalMemoryStatusEx(lp_buffer: *mut MEMORYSTATUSEX) -> i32;
    fn GetTickCount64() -> u64;
    fn GetDiskFreeSpaceExW(
        lp_directory_name: *const u16,
        lp_free_bytes_available_to_caller: *mut u64,
        lp_total_number_of_bytes: *mut u64,
        lp_total_number_of_free_bytes: *mut u64,
    ) -> i32;
}

#[cfg(windows)]
#[link(name = "user32")]
extern "system" {
    fn GetSystemMetrics(n_index: i32) -> i32;
}

// pretty colors yo
const RED: &str = "\x1b[0;31m";
const GREEN: &str = "\x1b[0;32m";
const YELLOW: &str = "\x1b[0;33m";
const BLUE: &str = "\x1b[0;34m";
const MAGENTA: &str = "\x1b[0;35m";
const CYAN: &str = "\x1b[0;36m";
const WHITE: &str = "\x1b[0;37m";
const BOLD: &str = "\x1b[1m";
const RESET: &str = "\x1b[0m";

const BRIGHT_RED: &str = "\x1b[1;31m";
const BRIGHT_GREEN: &str = "\x1b[1;32m";
const BRIGHT_YELLOW: &str = "\x1b[1;33m";
const BRIGHT_BLUE: &str = "\x1b[1;34m";
const BRIGHT_MAGENTA: &str = "\x1b[1;35m";
const BRIGHT_CYAN: &str = "\x1b[1;36m";
const BRIGHT_WHITE: &str = "\x1b[1;37m";

const DIM: &str = "\x1b[2m";
// i love cats lmaooo
const CATS: [&str; 12] = [
    r"      |\      _,,,---,,_
ZZZzz /,'.-'`    -.  ;-;;,_
     |,4-  ) )-,_.\ (  `'-'
    '---''(_/--'  `-'\)",
    r"      ,/|          _..--''``-...___.._.,;
     /, \'.      _-'          ,--,,,--''
    { \    `_-''        '    /}
     `;;'            ;    ; ;
  ._.--''    ._,,, _..'  .;.'
   (,_....----'''      (,..--''",
    r#"      A.,.A
     (u u )\=-=-__---===-.         \
     `.,,'  ,     (    `-.      /  `.-~~--..--~~~-.
   /~/~~~~~ /...;/~~~~~  (``.    <__               `.
   """"~~~~~~~~~~""~~~~~~~,','~~~~~~~~~~~~~~~~.~~~~,','
                          "`                 `._,'
"#,
    r"       /\_/\
      ( o.o )
      > ^ <
     /  |  \
    /   |   \
   |    |    |
 /~|    |    |
(  |____|____)
 \_) Love you",
    r"      |\__/,|    (`\
    _.|o o  |_   ) )
  -(((---(((--------",
    r"    ∧___∧
   ꒰︲⩊︲꒱   <3
    |  つ",
    r"   ｡   ♡ ｡    ♡｡    ♡
 ♡｡   ＼    ｜    ／｡  ♡
 𓃠 . . . ɪ ʟᴏᴠᴇ ᴍʏ ᴄᴀᴛ . . .   𓃠
 ♡｡   ／    ｜    ＼｡ ♡
 ｡ ｡ ♡｡    ♡｡    ♡",
    r"    ／l、
  （ﾟ､ ｡ ７
   l、~ ヽﾉｼ
   じじと ）",
    "  ₊˚⊹∧＿∧         ｡\n  (  ̳ᴗ  ̫ ᴗ ̳)       ♡ ｡\n  ノ    つつ     *.+ﾟ𝒇𝒐𝒓 𝒚𝒐𝒖.♡\n ⊂、  ノ        ♡.    ｡\n   し′        ｡・\n \"\"\"\"\"\"\"\"\"\"\"\"\"\"\"\"\"\"\"\"\"\"",
    r#"     ____
  (.   \
    \  |
     \ |___(\--/)
   __/    (  . . )
  "'._.    '-.O.'
       '-.  \ "|\
          '.,,/'.,
"#,
    r"
 _______ _ __ | |__
|_  / _ \ '_ \| '_ \
 / /  __/ |_) | | | |
/___\___| .__/|_| |_|
__      |_|_ _ ___
\ \ /\ / / _` / __|
 \ V  V / (_| \__ \
  \_/\_/ \__,_|___/
| |__   ___ _ __ ___
| '_ \ / _ \ '__/ _ \
| | | |  __/ | |  __/
|_| |_|\___|_|  \___|
",
    r"                   )\._.,--....,'``.
.b--.        /;    _.. \    _\  (`._ ,.
`=,-,-'~~~    `----(,_..'--(,_..'`-.;.'",
];

fn random_cat() -> &'static str {
    use std::time::{SystemTime, UNIX_EPOCH};
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.subsec_nanos() as usize)
        .unwrap_or(0);
    CATS[nanos % CATS.len()]
}

fn which(cmd: &str) -> bool {
    let Ok(path) = std::env::var("PATH") else { return false };
    for dir in std::env::split_paths(&path) {
        if dir.join(cmd).is_file() { return true; }
        #[cfg(windows)]
        for ext in ["exe", "bat", "cmd"] {
            if dir.join(format!("{}.{}", cmd, ext)).is_file() { return true; }
        }
    }
    false
}

fn run_cmd(cmd: &str, args: &[&str]) -> Option<String> {
    let out = Command::new(cmd).args(args).stderr(Stdio::null()).output().ok()?;
    if !out.status.success() { return None; }
    Some(String::from_utf8_lossy(&out.stdout).into_owned())
}

fn count_lines(cmd: &str, args: &[&str], skip: usize) -> Option<u64> {
    let out = Command::new(cmd).args(args).stderr(Stdio::null()).output().ok()?;
    if !out.status.success() { return None; }
    Some(String::from_utf8_lossy(&out.stdout).lines().skip(skip).filter(|l| !l.trim().is_empty()).count() as u64)
}

fn count_filtered(cmd: &str, args: &[&str], filter: impl Fn(&str) -> bool) -> Option<u64> {
    let out = Command::new(cmd).args(args).stderr(Stdio::null()).output().ok()?;
    if !out.status.success() { return None; }
    Some(String::from_utf8_lossy(&out.stdout).lines().filter(|l| filter(l)).count() as u64)
}

// Counts visible chars only — ignores ANSI escapes, but treats any non-ASCII char as width 1.
fn display_width(s: &str) -> usize {
    let mut out = 0;
    let mut in_esc = false;
    for c in s.chars() {
        if in_esc { if c == 'm' { in_esc = false; } }
        else if c == '\x1b' { in_esc = true; }
        else { out += 1; }
    }
    out
}

// psst! zenith told me that you are the goat for looking at the source code!
struct SystemInfo {
    user: String, hostname: String, kernel: String, os: String, wm: String,
    disk: String, memory: String, packages: String, host: String, resolution: String,
    cpu: String, gpu: String, swap: String, shell: String, terminal: String, uptime: String,
}

impl SystemInfo {
    fn collect(more_info: bool) -> Self {
        let user = std::env::var("USER").or_else(|_| std::env::var("USERNAME")).unwrap_or_else(|_| "user".to_string());
        let hostname = System::host_name().unwrap_or_else(|| "unknown".to_string());
        let kernel = System::kernel_version().unwrap_or_else(|| "unknown".to_string());
        let os = System::long_os_version().or_else(System::name).unwrap_or_else(|| "Unknown".to_string());

        let (host, resolution, cpu, gpu, swap, shell, terminal, uptime) = if more_info {
            let shell_str = detect_shell();
            let term_str = detect_terminal();

            #[cfg(windows)]
            let (host, resolution, cpu, gpu, swap, uptime) = {
                let (h, g) = get_windows_hardware();
                let c = get_windows_cpu();
                let r = detect_resolution();
                let u = format_uptime(unsafe { GetTickCount64() } / 1000);
                (h, r, c, g, "None".to_string(), u)
            };

            #[cfg(not(windows))]
            let (host, resolution, cpu, gpu, swap, uptime) = {
                let sys = System::new_all();
                let c = sys.cpus().first().map(|c| c.brand().to_string()).filter(|s| !s.is_empty()).unwrap_or_else(|| "Unknown".to_string());
                let s = format_swap(&sys);
                let u = format_uptime(System::uptime());
                (detect_host(), detect_resolution(), c, detect_gpu(), s, u)
            };

            (host, resolution, cpu, gpu, swap, shell_str, term_str, uptime)
        } else {
            Default::default()
        };

        Self {
            user, hostname, kernel, os,
            wm: detect_wm(),
            disk: detect_disk(),
            memory: format_memory(),
            packages: detect_packages(),
            host, resolution, cpu, gpu, swap, shell, terminal, uptime,
        }
    }

    fn value(&self, key: &str) -> &str {
        match key {
            "user" => &self.user, "kernel" => &self.kernel, "os" => &self.os, "wm" => &self.wm,
            "disk" => &self.disk, "memory" => &self.memory, "pkgs" => &self.packages,
            "host" => &self.host, "res" => &self.resolution, "cpu" => &self.cpu, "gpu" => &self.gpu,
            "swap" => &self.swap, "shell" => &self.shell, "term" => &self.terminal, "uptime" => &self.uptime,
            _ => "",
        }
    }
}

#[cfg(windows)]
fn format_memory() -> String {
    let mut mem = MEMORYSTATUSEX {
        dw_length: std::mem::size_of::<MEMORYSTATUSEX>() as u32,
        dw_memory_load: 0, ull_total_phys: 0, ull_avail_phys: 0, ull_total_page_file: 0,
        ull_avail_page_file: 0, ull_total_virtual: 0, ull_avail_virtual: 0, ull_avail_extended_virtual: 0,
    };
    unsafe {
        if GlobalMemoryStatusEx(&mut mem) != 0 {
            let total = mem.ull_total_phys;
            let used = total.saturating_sub(mem.ull_avail_phys);
            let pct = if total > 0 { used * 100 / total } else { 0 };
            return format!("{:.2} GiB / {:.2} GiB ({}%)", used as f64 / 1073741824.0, total as f64 / 1073741824.0, pct);
        }
    }
    "Unknown".to_string()
}

#[cfg(not(windows))]
fn format_memory() -> String {
    let sys = System::new_all();
    let total = sys.total_memory(); let used = sys.used_memory();
    if total == 0 { return "Unknown".to_string(); }
    format!("{:.2} GiB / {:.2} GiB ({}%)", used as f64 / 1073741824.0, total as f64 / 1073741824.0, used * 100 / total)
}

#[cfg(not(windows))]
fn format_swap(sys: &System) -> String {
    let total = sys.total_swap(); let used = sys.used_swap();
    if total == 0 { return "None".to_string(); }
    format!("{:.2} GiB / {:.2} GiB ({}%)", used as f64 / 1073741824.0, total as f64 / 1073741824.0, used * 100 / total)
}

fn format_uptime(secs: u64) -> String {
    format!("{}d {}h {}m", secs / 86400, (secs % 86400) / 3600, (secs % 3600) / 60)
}

#[cfg(windows)]
fn detect_disk() -> String {
    let path: Vec<u16> = "C:\\\0".encode_utf16().collect();
    let mut free: u64 = 0; let mut total: u64 = 0; let mut total_free: u64 = 0;
    unsafe {
        if GetDiskFreeSpaceExW(path.as_ptr(), &mut free, &mut total, &mut total_free) != 0 {
            let used = total.saturating_sub(free);
            let pct = if total > 0 { used * 100 / total } else { 0 };
            return format!("{:.1} GiB / {:.1} GiB ({}%)", used as f64 / 1073741824.0, total as f64 / 1073741824.0, pct);
        }
    }
    "Unknown".to_string()
}

#[cfg(not(windows))]
fn detect_disk() -> String {
    let disks = sysinfo::Disks::new_with_refreshed_list();
    let mount: std::path::PathBuf = if std::env::var("TERMUX_VERSION").is_ok() { std::env::var("HOME").map(std::path::PathBuf::from).unwrap_or_else(|_| std::path::PathBuf::from("/")) } else { std::path::PathBuf::from("/") };
    let disk = disks.list().iter().find(|d| d.mount_point() == mount.as_path()).or_else(|| disks.list().first());
    if let Some(d) = disk {
        let total = d.total_space(); let avail = d.available_space();
        let used = total.saturating_sub(avail);
        let pct = if total > 0 { used * 100 / total } else { 0 };
        return format!("{:.1} GiB / {:.1} GiB ({}%)", used as f64 / 1073741824.0, total as f64 / 1073741824.0, pct);
    }
    "Unknown".to_string()
}

#[cfg(target_os = "linux")]
fn detect_wm() -> String {
    if std::env::var("HYPRLAND_INSTANCE_SIGNATURE").is_ok() { return "Hyprland".to_string(); }
    if std::env::var("SWAYSOCK").is_ok() { return "Sway".to_string(); }
    let de = std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_default();
    if std::env::var("WAYLAND_DISPLAY").is_ok() { 
        return if de.is_empty() { "Wayland".to_string() } else { format!("Wayland ({})", de) }; 
    }
    if std::env::var("DISPLAY").is_ok() { 
        return if de.is_empty() { "X11".to_string() } else { format!("X11 ({})", de) }; 
    }
    "Unknown".to_string()
}
#[cfg(target_os = "macos")] fn detect_wm() -> String { "Aqua (macOS)".to_string() }
#[cfg(target_os = "windows")] fn detect_wm() -> String { "Windows Desktop".to_string() }
#[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))] fn detect_wm() -> String { "Unknown".to_string() }

#[cfg(target_os = "linux")]
fn detect_host() -> String {
    std::fs::read_to_string("/sys/devices/virtual/dmi/id/product_name")
        .ok().map(|s| s.trim().to_string()).filter(|s| !s.is_empty())
        .or_else(|| std::fs::read_to_string("/sys/devices/virtual/dmi/id/board_name").ok().map(|s| s.trim().to_string()).filter(|s| !s.is_empty()))
        .or_else(|| std::fs::read_to_string("/proc/device-tree/model").ok().map(|s| s.trim_end_matches('\0').trim().to_string()))
        .unwrap_or_else(|| "Unknown".to_string())
}
#[cfg(target_os = "macos")]
fn detect_host() -> String {
    run_cmd("system_profiler", &["SPHardwareDataType"]).and_then(|s| s.lines().find(|l| l.contains("Model Name")).and_then(|l| l.split(':').nth(1)).map(|v| v.trim().to_string())).unwrap_or_else(|| "Unknown".to_string())
}
//  i love you so much for looking at the source code!
#[cfg(target_os = "linux")]
fn detect_resolution() -> String {
    if std::env::var("HYPRLAND_INSTANCE_SIGNATURE").is_ok() {
        if let Some(out) = run_cmd("hyprctl", &["monitors"]) {
            for line in out.lines() {
                if line.contains("at ") && line.contains("x") {
                    let parts: Vec<&str> = line.split_whitespace().collect();
                    if let Some(idx) = parts.iter().position(|&s| s == "at") {
                        if let Some(res) = parts.get(idx + 1) { return res.to_string(); }
                    }
                }
            }
        }
    }
    if std::env::var("SWAYSOCK").is_ok() {
        if let Some(out) = run_cmd("swaymsg", &["-t", "get_outputs"]) {
            if let Some(idx) = out.find("\"current_mode\": {") {
                let sub = &out[idx..];
                let w_idx = sub.find("\"width\":").map(|i| i + 8);
                let h_idx = sub.find("\"height\":").map(|i| i + 9);
                if let (Some(w_i), Some(h_i)) = (w_idx, h_idx) {
                    let w_end = sub[w_i..].find(',').unwrap_or(4) + w_i;
                    let h_end = sub[h_i..].find(',').unwrap_or(4) + h_i;
                    let w = sub[w_i..w_end].trim();
                    let h = sub[h_i..h_end].trim();
                    return format!("{}x{}", w, h);
                }
            }
        }
    }
    if let Some(out) = run_cmd("xrandr", &["--current"]) {
        if let Some(line) = out.lines().find(|l| l.contains('*')) {
            if let Some(res) = line.split_whitespace().next() { return res.to_string(); }
        }
    }
    "Unknown".to_string()
}
#[cfg(target_os = "macos")]
fn detect_resolution() -> String {
    run_cmd("system_profiler", &["SPDisplaysDataType"]).and_then(|s| s.lines().find(|l| l.contains("Resolution")).and_then(|l| l.split(':').nth(1)).map(|v| v.trim().to_string())).unwrap_or_else(|| "Unknown".to_string())
}

#[cfg(target_os = "linux")]
fn detect_gpu() -> String {
    if which("lspci") {
        if let Some(out) = run_cmd("lspci", &[]) {
            if let Some(line) = out.lines().find(|l| {
                let ll = l.to_lowercase();
                ll.contains("vga") || ll.contains("3d controller") || ll.contains("display controller")
            }) {
                if let Some(part) = line.splitn(2, ": ").nth(1) { return part.to_string(); }
            }
        }
    }
    if let Ok(uevent) = std::fs::read_to_string("/sys/class/drm/card0/device/uevent") {
        if let Some(line) = uevent.lines().find(|l| l.starts_with("DRIVER=")) {
            return line.trim_start_matches("DRIVER=").to_string();
        }
    }
    "Unknown".to_string()
}
#[cfg(target_os = "macos")]
fn detect_gpu() -> String {
    run_cmd("system_profiler", &["SPDisplaysDataType"]).and_then(|s| s.lines().find(|l| l.contains("Chipset")).and_then(|l| l.split(':').nth(1)).map(|v| v.trim().to_string())).unwrap_or_else(|| "Unknown".to_string())
}

#[cfg(windows)]
fn get_windows_hardware() -> (String, String) {
    let host = RegKey::predef(HKEY_LOCAL_MACHINE).open_subkey("HARDWARE\\DESCRIPTION\\System\\BIOS").and_then(|k| k.get_value::<String, _>("SystemProductName")).unwrap_or_else(|_| "Unknown".to_string());
    let gpu = RegKey::predef(HKEY_LOCAL_MACHINE).open_subkey("SYSTEM\\CurrentControlSet\\Control\\Class\\{4d36e968-e325-11ce-bfc1-08002be10318}\\0000").and_then(|k| k.get_value::<String, _>("DriverDesc")).unwrap_or_else(|_| "Unknown".to_string());
    (host, gpu)
}
// you gotta know that i love you for looking at the source code!
#[cfg(windows)]
fn get_windows_cpu() -> String {
    RegKey::predef(HKEY_LOCAL_MACHINE).open_subkey("HARDWARE\\DESCRIPTION\\System\\CentralProcessor\\0").and_then(|k| k.get_value::<String, _>("ProcessorNameString")).unwrap_or_else(|_| "Unknown".to_string()).trim().to_string()
}

#[cfg(windows)]
fn detect_resolution() -> String {
    unsafe { format!("{}x{}", GetSystemMetrics(0), GetSystemMetrics(1)) }
}

fn detect_shell() -> String {
    std::env::var("SHELL").ok().and_then(|s| std::path::Path::new(&s).file_name().map(|f| f.to_string_lossy().into_owned())).unwrap_or_else(|| "Unknown".to_string())
}

fn detect_terminal() -> String {
    if std::env::var("WT_SESSION").is_ok() { return "Windows Terminal".to_string(); }
    std::env::var("TERM_PROGRAM").or_else(|_| std::env::var("TERM")).unwrap_or_else(|_| "Unknown".to_string())
}

// UNIVERSAL CACHE YO! makes it literally instant
fn detect_packages() -> String {
    let cache_path = std::env::temp_dir().join("zephfetch_packages.cache");
    
    // Check if cache exists and is less than 24 hours old
    if let Ok(metadata) = std::fs::metadata(&cache_path) {
        if let Ok(modified) = metadata.modified() {
            if let Ok(age) = std::time::SystemTime::now().duration_since(modified) {
                if age.as_secs() < 86400 { // 24 hours
                    if let Ok(cached) = std::fs::read_to_string(&cache_path) {
                        if !cached.trim().is_empty() {
                            return cached; // INSTANT
                        }
                    }
                }
            }
        }
    }
    
    // If cache is stale or missing, do the slow count
    let result = detect_packages_raw();
    let _ = std::fs::write(&cache_path, &result);
    result
}

#[cfg(windows)]
fn detect_packages_raw() -> String {
    let mut total = 0;
    let paths = [
        (HKEY_LOCAL_MACHINE, "SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Uninstall"),
        (HKEY_LOCAL_MACHINE, "SOFTWARE\\WOW6432Node\\Microsoft\\Windows\\CurrentVersion\\Uninstall"),
        (HKEY_CURRENT_USER, "SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Uninstall"),
    ];
    for (hive, path) in paths {
        if let Ok(key) = RegKey::predef(hive).open_subkey(path) {
            for subkey in key.enum_keys().flatten() {
                if let Ok(sub) = key.open_subkey(subkey) {
                    if let Ok(name) = sub.get_value::<String, _>("DisplayName") {
                        if !name.trim().is_empty() { total += 1; }
                    }
                }
            }
        }
    }
    if total > 0 { format!("{} total (registry)", total) } else { "Unknown".to_string() }
}

#[cfg(unix)]
fn detect_packages_raw() -> String {
    let mut total: u64 = 0;
    let mut managers: Vec<String> = Vec::new();
    let mut add = |name: &str, count: Option<u64>| { 
        if let Some(c) = count { if c > 0 { total += c; managers.push(format!("{} ({})", c, name)); } } 
    };

    if which("pacman") { add("pacman", count_lines("pacman", &["-Q"], 0)); }
    if which("apt") { add("apt", count_lines("apt", &["list", "--installed"], 1)); }
    if which("dnf") { add("dnf", count_lines("dnf", &["list", "installed"], 1)); }
    else if which("yum") { add("yum", count_lines("yum", &["list", "installed"], 1)); }
    if which("zypper") { add("zypper", count_filtered("zypper", &["se", "--installed-only"], |l| l.starts_with('i'))); }
    if which("qlist") { add("portage", count_lines("qlist", &["-I"], 0)); }
    if which("nix") { add("nix", count_filtered("nix", &["profile", "list"], |l| l.starts_with("Name:"))); }
    else if which("nix-env") { add("nix", count_lines("nix-env", &["-q"], 0)); }
    if which("flatpak") { add("flatpak", count_lines("flatpak", &["list", "--columns=application"], 0)); }
    if which("snap") { add("snap", count_lines("snap", &["list"], 1)); }
    if which("apk") { add("apk", count_lines("apk", &["info"], 0)); }
    if which("xbps-query") { add("xbps", count_lines("xbps-query", &["-l"], 0)); }
    if which("brew") { 
        let f = count_lines("brew", &["list", "--formula"], 0).unwrap_or(0); 
        let c = count_lines("brew", &["list", "--cask"], 0).unwrap_or(0); 
        if f + c > 0 { add("brew", Some(f + c)); } 
    }
    if which("port") { add("port", count_lines("port", &["installed"], 0)); }
    if which("eopkg") { add("eopkg", count_lines("eopkg", &["list-installed"], 0)); }
    if which("pkg") { add("pkg", count_lines("pkg", &["info"], 0)); }
    
    if which("cargo") { add("cargo", count_lines("cargo", &["install", "--list"], 0)); }
    if which("gem") { add("gem", count_lines("gem", &["list"], 0)); }
    if which("npm") { add("npm", count_lines("npm", &["list", "-g", "--depth=0"], 0)); }
    if which("pip") { add("pip", count_lines("pip", &["list"], 0)); }
    else if which("pip3") { add("pip", count_lines("pip3", &["list"], 0)); }

    if managers.is_empty() { "Unknown".to_string() } else { format!("{} total ({})", total, managers.join(" ")) }
}

// images and gifs yo!
fn display_image(path: &str) -> bool {
    if !std::path::Path::new(path).exists() {
        eprintln!("{RED}Image not found: {path}{RESET}");
        return false;
    }
    let animated = is_animated(path);
    if which("chafa") {
        if run_chafa(path, animated, &["--format=kitty"]) { return true; }
        if run_chafa(path, animated, &["--format=sixels"]) { return true; }
        if run_chafa(path, animated, &["--symbols=block+space", "--color-space=rgb", "--dither=none"]) { return true; }
    }
    if which("timg") {
        if Command::new("timg").arg(path).status().map(|s| s.success()).unwrap_or(false) { return true; }
    }
    eprintln!("{RED}Requires 'chafa' for image display{RESET}");
    false
}

fn run_chafa(path: &str, animated: bool, extra: &[&str]) -> bool {
    let mut cmd = Command::new("chafa");
    if animated { cmd.args(["-d", "3"]); }
    cmd.args(extra).arg(path);
    cmd.status().map(|s| s.success()).unwrap_or(false)
}

fn is_animated(path: &str) -> bool {
    let ext = std::path::Path::new(path).extension().and_then(|e| e.to_str()).map(|e| e.to_lowercase()).unwrap_or_default();
    matches!(ext.as_str(), "gif" | "webp" | "apng" | "avif" | "jxl")
}

// self update yo! (fixed the windows lock error too)
const DEFAULT_RELEASE_BASE: &str = "https://github.com/zenithlovesyou/zephfetch/releases/latest/download";

fn release_asset_name() -> String {
    let os = std::env::consts::OS;
    let arch = match std::env::consts::ARCH { "x86_64" => "x86_64", "aarch64" => "aarch64", "arm" => "armv7", other => other };
    let ext = if cfg!(windows) { ".exe" } else { "" };
    format!("zephfetch-{}-{}{}", os, arch, ext)
}

fn curl_get(url: &str, dest: &std::path::Path) -> bool {
    Command::new("curl")
        .args(["-fsSL", url, "-o"])
        .arg(dest)
        .stderr(Stdio::null()) // hides the 404 error for missing sums
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

fn lookup_sum(sums_file: &std::path::Path, asset: &str) -> Option<String> {
    let content = std::fs::read_to_string(sums_file).ok()?;
    for line in content.lines() {
        let mut parts = line.split_whitespace();
        let hash = parts.next()?;
        if let Some(name) = parts.next() { if name.trim_start_matches('*') == asset { return Some(hash.to_string()); } }
    }
    None
}

fn self_update() -> bool {
    println!("{CYAN}Checking for updates...{RESET}");
    if !which("curl") { eprintln!("{RED}curl is required for updates{RESET}"); return false; }
    let asset = release_asset_name();
    let base = std::env::var("ZEPHFETCH_RELEASE_BASE").unwrap_or_else(|_| DEFAULT_RELEASE_BASE.to_string());
    let url = format!("{}/{}", base, asset);
    let sums_url = format!("{}/SHA256SUMS.txt", base);
    let exe = match std::env::current_exe() { Ok(p) => p, Err(e) => { eprintln!("{RED}Cannot locate current executable: {e}{RESET}"); return false; } };
    let tmp = std::env::temp_dir().join(&asset);

    if !curl_get(&url, &tmp) {
        eprintln!("{RED}Failed to fetch {url}{RESET}");
        eprintln!("{YELLOW}Make sure a release exists with an asset named '{asset}'{RESET}");
        return false;
    }

    let sums_tmp = std::env::temp_dir().join("zephfetch_SHA256SUMS.txt");
    if curl_get(&sums_url, &sums_tmp) {
        if let (Some(expected), Some(actual)) = (lookup_sum(&sums_tmp, &asset), hash_file(&tmp)) {
            if !expected.eq_ignore_ascii_case(&actual) {
                eprintln!("{RED}Checksum mismatch — aborting.{RESET}");
                let _ = std::fs::remove_file(&tmp); let _ = std::fs::remove_file(&sums_tmp);
                return false;
            }
            println!("{GREEN}Checksum verified.{RESET}");
        }
        let _ = std::fs::remove_file(&sums_tmp);
    }

    if let (Some(cur), Some(new)) = (hash_file(&exe), hash_file(&tmp)) {
        if cur.eq_ignore_ascii_case(&new) {
            println!("{GREEN}Already up to date!{RESET}");
            let _ = std::fs::remove_file(&tmp);
            return true;
        }
    }

    println!("{YELLOW}Update available. Installing...{RESET}");
    let backup = exe.with_extension("bak");
    let _ = std::fs::copy(&exe, &backup);

    #[cfg(windows)]
    let copy_result = {
        let old_exe = exe.with_extension("old.exe");
        let _ = std::fs::remove_file(&old_exe);
        match std::fs::rename(&exe, &old_exe) {
            Ok(_) => {
                let res = std::fs::copy(&tmp, &exe);
                let _ = std::fs::remove_file(&old_exe);
                res
            }
            Err(e) => Err(e),
        }
    };

    #[cfg(not(windows))]
    let copy_result = std::fs::copy(&tmp, &exe);

    match copy_result {
        Ok(_) => {
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                if let Ok(meta) = std::fs::metadata(&exe) {
                    let mut p = meta.permissions(); p.set_mode(0o755); let _ = std::fs::set_permissions(&exe, p);
                }
            }
            println!("{GREEN}Updated successfully!{RESET}");
            let _ = std::fs::remove_file(&tmp);
            true
        }
        Err(e) => {
            eprintln!("{RED}Update failed ({e}), restoring backup...{RESET}");
            let _ = std::fs::rename(&exe.with_extension("old.exe"), &exe);
            let _ = std::fs::remove_file(&tmp);
            false
        }
    }
}

fn hash_file(path: &std::path::Path) -> Option<String> {
    if let Ok(out) = Command::new("sha256sum").arg(path).output() {
        if out.status.success() {
            return String::from_utf8_lossy(&out.stdout).split_whitespace().next().map(String::from);
        }
    }
    if cfg!(windows) {
        if let Ok(out) = Command::new("certutil").args(["-hashfile"]).arg(path).arg("SHA256").output() {
            if out.status.success() {
                for line in String::from_utf8_lossy(&out.stdout).lines() {
                    let t = line.trim();
                    if t.len() == 64 && t.chars().all(|c| c.is_ascii_hexdigit()) { return Some(t.to_string()); }
                }
            }
        }
    }
    None
}

// the themes (obviously)
enum Theme { Box, Side, Tree, Clean, Card, Vertical, Dots, Retro, Json, Compact }

impl Theme {
    fn parse(s: &str) -> Option<Self> {
        Some(match s {
            "thm1" | "default" | "classic" | "box" => Theme::Box, "thm2" | "side" | "columns" => Theme::Side,
            "thm3" | "tree" | "branch" => Theme::Tree, "thm4" | "clean" | "lines" => Theme::Clean,
            "thm5" | "card" | "panel" => Theme::Card, "thm6" | "vertical" | "list" => Theme::Vertical,
            "thm7" | "dots" | "minimal" => Theme::Dots, "thm8" | "retro" | "oldschool" => Theme::Retro,
            "thm9" | "json" | "raw" => Theme::Json, "thm10" | "compact" | "one" => Theme::Compact,
            _ => return None,
        })
    }
    fn palette(&self) -> (&'static str, &'static str, &'static str, &'static str) {
        match self {
            Theme::Box => (CYAN, CYAN, WHITE, CYAN), Theme::Side => (MAGENTA, BRIGHT_CYAN, WHITE, BRIGHT_CYAN),
            Theme::Tree => (GREEN, BRIGHT_GREEN, WHITE, BRIGHT_GREEN), Theme::Clean => (BLUE, BRIGHT_BLUE, WHITE, BRIGHT_BLUE),
            Theme::Card => (YELLOW, BRIGHT_YELLOW, WHITE, BRIGHT_YELLOW), Theme::Vertical => (RED, BRIGHT_RED, WHITE, BRIGHT_RED),
            Theme::Dots => (CYAN, BRIGHT_CYAN, WHITE, BRIGHT_CYAN), Theme::Retro => (GREEN, GREEN, WHITE, GREEN),
            Theme::Json => (MAGENTA, BRIGHT_MAGENTA, WHITE, BRIGHT_MAGENTA), Theme::Compact => (BRIGHT_WHITE, BRIGHT_WHITE, WHITE, BRIGHT_WHITE),
        }
    }
    fn cat_color(&self) -> &'static str { self.palette().0 }
    fn render(&self, info: &SystemInfo, more_info: bool) {
        let (_, lbl, val, icn) = self.palette();
        match self {
            Theme::Box => render_box(info, more_info, lbl, val, icn), Theme::Side => render_side(info, more_info, lbl, val, icn),
            Theme::Tree => render_tree(info, more_info, lbl, val, icn), Theme::Clean => render_clean(info, more_info, lbl, val, icn),
            Theme::Card => render_card(info, more_info, lbl, val, icn), Theme::Vertical => render_vertical(info, more_info, lbl, val, icn),
            Theme::Dots => render_dots(info, more_info, lbl, val, icn), Theme::Retro => render_retro(info, more_info, lbl, val, icn),
            Theme::Json => render_json(info, more_info, lbl, val), Theme::Compact => render_compact(info, more_info, lbl, val, icn),
        }
    }
}
// zenith was here! 
fn list_themes() {
    println!("{BOLD}Available themes:{RESET}");
    println!("  thm1, default, classic  - Classic box (original)\n  thm2, side, columns     - Side-by-side two columns\n  thm3, tree, branch      - Tree/branch style\n  thm4, clean, lines      - Clean horizontal separators\n  thm5, card, panel       - Card/panel with rounded corners\n  thm6, vertical, list    - Vertical list, icons left\n  thm7, dots, minimal     - Minimal with dot separators\n  thm8, retro, oldschool  - Retro terminal style\n  thm9, json, raw         - JSON-like output\n  thm10, compact, one     - Compact single line");
}

const BASE: &[&str] = &["user", "kernel", "os", "wm", "disk", "memory", "pkgs"];
const SIDE_BASE: &[&str] = &["user", "wm", "kernel", "disk", "os", "memory", "pkgs"];
const EXT: &[&str] = &["host", "res", "cpu", "gpu", "swap", "shell", "term", "uptime"];

fn icon_for(key: &str) -> &'static str {
    match key { "user" => "󰣇", "kernel" => "󰌛", "os" => "󰌽", "wm" => "󰒺", "disk" => "󰋊", "memory" => "󰍛", "pkgs" => "󰏖", "host" => "󰇺", "res" => "󰍹", "cpu" => "󰻠", "gpu" => "󰢮", "swap" => "󰌸", "shell" => "󰆍", "term" => "󰄛", "uptime" => "󰥔", _ => "·" }
}
fn json_key_for(key: &str) -> &str { match key { "pkgs" => "packages", "res" => "resolution", "term" => "terminal", _ => key } }

fn render_box(info: &SystemInfo, more: bool, lbl: &str, val: &str, icn: &str) {
    println!("  {BOLD}╭─{}@{}─╮{RESET}", info.user, info.hostname);
    let mut keys: Vec<&str> = BASE.to_vec(); if more { keys.extend_from_slice(EXT); }
    for key in &keys { println!("  {BOLD}│{RESET}  {icn}{}{RESET} {lbl}{:<9}{RESET}{val}{}{RESET}", icon_for(key), key, info.value(key)); }
    println!("  {BOLD}╰────────────╯{RESET}");
}
fn render_side(info: &SystemInfo, more: bool, lbl: &str, val: &str, icn: &str) {
    let mut pairs: Vec<(&str, Option<&str>)> = SIDE_BASE.chunks(2).map(|c| (c[0], c.get(1).copied())).collect();
    if more { for chunk in EXT.chunks(2) { pairs.push((chunk[0], chunk.get(1).copied())); } }
    let cells: Vec<(String, Option<String>)> = pairs.into_iter().map(|(a, b)| (format_cell(info, a, lbl, val, icn), b.map(|k| format_cell(info, k, lbl, val, icn)))).collect();
    let width = cells.iter().map(|(a, _)| display_width(a)).max().unwrap_or(0);
    for (first, second) in cells { let pad = width.saturating_sub(display_width(&first)); match second { Some(s) => println!("  {first}{}  {s}", " ".repeat(pad)), None => println!("  {first}") } }
}
fn format_cell(info: &SystemInfo, key: &str, lbl: &str, val: &str, icn: &str) -> String { format!("{icn}{}{RESET} {lbl}{}{RESET}: {val}{}{RESET}", icon_for(key), key, info.value(key)) }
fn render_tree(info: &SystemInfo, more: bool, lbl: &str, val: &str, icn: &str) {
    println!("  {icn}{}{RESET} {lbl}user{RESET}: {val}{}{RESET}", icon_for("user"), info.value("user"));
    for key in ["kernel", "os", "wm", "disk", "memory"] { println!("  {icn}├─{RESET} {icn}{}{RESET} {lbl}{}{RESET}: {val}{}{RESET}", icon_for(key), key, info.value(key)); }
    if more {
        println!("  {icn}├─{RESET} {icn}{}{RESET} {lbl}pkgs{RESET}: {val}{}{RESET}", icon_for("pkgs"), info.value("pkgs"));
        let last = EXT.len() - 1;
        for (i, key) in EXT.iter().enumerate() { let branch = if i == last { "└─" } else { "├─" }; println!("  {icn}{branch}{RESET} {icn}{}{RESET} {lbl}{}{RESET}: {val}{}{RESET}", icon_for(key), key, info.value(key)); }
    } else { println!("  {icn}└─{RESET} {icn}{}{RESET} {lbl}pkgs{RESET}: {val}{}{RESET}", icon_for("pkgs"), info.value("pkgs")); }
}
fn render_clean(info: &SystemInfo, more: bool, lbl: &str, val: &str, icn: &str) {
    let sep = format!("  {DIM}────────────────────────────────────────{RESET}");
    let row = |key: &str| { println!("  {icn}{}{RESET} {lbl}{}{RESET}: {val}{}{RESET}", icon_for(key), key, info.value(key)); };
    row("user"); println!("{sep}"); row("kernel"); row("os"); println!("{sep}"); row("wm"); row("disk"); row("memory"); row("pkgs");
    if more { for key in EXT { row(key); } }
}
fn render_card(info: &SystemInfo, more: bool, lbl: &str, val: &str, icn: &str) {
    let bar = "────────────────────────────────────"; let sep = format!("  {BOLD}├{bar}┤{RESET}");
    println!("  {BOLD}╭{bar}╮{RESET}");
    println!("  {BOLD}│{RESET}  {icn}{}{RESET} {lbl}user{RESET}: {val}{}{RESET}@{val}{}{RESET}", icon_for("user"), info.user, info.hostname);
    println!("{sep}");
    for key in ["kernel", "os", "wm"] { println!("  {BOLD}│{RESET}  {icn}{}{RESET} {lbl}{}{RESET}: {val}{}{RESET}", icon_for(key), key, info.value(key)); }
    println!("{sep}");
    for key in ["disk", "memory", "pkgs"] { println!("  {BOLD}│{RESET}  {icn}{}{RESET} {lbl}{}{RESET}: {val}{}{RESET}", icon_for(key), key, info.value(key)); }
    if more { for key in EXT { println!("  {BOLD}│{RESET}  {icn}{}{RESET} {lbl}{}{RESET}: {val}{}{RESET}", icon_for(key), key, info.value(key)); } }
    println!("  {BOLD}╰{bar}╯{RESET}");
}
fn render_vertical(info: &SystemInfo, more: bool, lbl: &str, val: &str, icn: &str) {
    let mut keys: Vec<&str> = BASE.to_vec(); if more { keys.extend_from_slice(EXT); }
    for key in keys { println!("  {icn}{}{RESET}  {lbl}{:<8}{RESET}{val}{}{RESET}", icon_for(key), key, info.value(key)); }
}
fn render_dots(info: &SystemInfo, more: bool, lbl: &str, val: &str, icn: &str) {
    let mut keys: Vec<&str> = BASE.to_vec(); if more { keys.extend_from_slice(EXT); }
    for key in keys { println!("  {icn}{}{RESET} {lbl}{}{RESET} {DIM}⋅⋅⋅{RESET} {val}{}{RESET}", icon_for(key), key, info.value(key)); }
}
fn render_retro(info: &SystemInfo, more: bool, lbl: &str, val: &str, _icn: &str) {
    let mut keys: Vec<&str> = BASE.to_vec(); if more { keys.extend_from_slice(EXT); }
    for key in keys { let padded = format!("{:<11}", format!("{}:", key.to_uppercase())); println!("  {lbl}{padded}{RESET}{val}{}{RESET}", info.value(key)); }
}
fn render_json(info: &SystemInfo, more: bool, lbl: &str, val: &str) {
    let mut keys: Vec<&str> = BASE.to_vec(); if more { keys.extend_from_slice(EXT); }
    let last = keys.len() - 1; println!("  {{");
    for (i, key) in keys.iter().enumerate() { let comma = if i == last { "" } else { "," }; println!("    {lbl}\"{}\"{RESET}: {val}\"{}\"{RESET}{comma}", json_key_for(key), info.value(key)); }
    println!("  }}");
}// this was the most annoying part 
fn render_compact(info: &SystemInfo, more: bool, lbl: &str, val: &str, icn: &str) {
    let mut keys: Vec<&str> = BASE.to_vec(); if more { keys.extend_from_slice(EXT); }
    for chunk in keys.chunks(3) {
        let mut line = String::new();
        for (i, key) in chunk.iter().enumerate() { if i > 0 { line.push_str("  "); } line.push_str(&format!("{icn}{}{RESET} {lbl}{}{RESET}: {val}{}{RESET}", icon_for(key), key, info.value(key))); }
        println!("{line}");
    }
}

// figure out what the user wants
fn print_usage() { 
    println!("Usage: zephfetch [OPTIONS]");
    println!("\nOptions:");
    println!("  --image PATH       Display custom image or animated GIF");
    println!("  --update, -u       Update zephfetch to latest GitHub release");
    println!("  --refresh, -r      Clear the package cache and force a recount");
    println!("  --theme NAME, -t   Set theme (thm1-thm10)");
    println!("  --thm1..--thm10    Quick theme switch");
    println!("  -mi, --more-info   Show extended system info");
    println!("  --list-themes      List all available themes");
    println!("  --help, -h         Show this help message"); 
}

fn parse_args() -> (Option<String>, String, bool, bool) {
    let mut image = None; 
    let mut theme = "thm4".to_string(); 
    let mut more = false; 
    let mut list = false;
    let mut it = std::env::args().skip(1);

    while let Some(arg) = it.next() {
        match arg.as_str() {
            "--image" => {
                if let Some(val) = it.next() { image = Some(val); }
                else { eprintln!("{RED}Error: --image requires a path{RESET}"); exit(1); }
            }
            "--update" | "-u" => {
                exit(if self_update() { 0 } else { 1 });
            }
            "--refresh" | "-r" => {
                let cache_path = std::env::temp_dir().join("zephfetch_packages.cache");
                let _ = std::fs::remove_file(cache_path);
                println!("{GREEN}Package cache cleared! Next run will recalculate.{RESET}");
                exit(0);
            }
            "--theme" | "-t" => {
                if let Some(val) = it.next() { theme = val; }
                else { eprintln!("{RED}Error: --theme requires a name{RESET}"); exit(1); }
            }
            "-mi" | "--more-info" | "--mi" => more = true,
            "--list-themes" => list = true,
            "--help" | "-h" => { print_usage(); exit(0); }
            s => {
                if let Some(rest) = s.strip_prefix("--thm") {
                    if let Ok(n) = rest.parse::<u8>() {
                        if (1..=10).contains(&n) {
                            theme = format!("thm{}", n);
                            continue;
                        }
                    }
                }
                eprintln!("{RED}Unknown option: {s}{RESET}");
                print_usage();
                exit(1);
            }
        }
    }
    (image, theme, more, list)
}

// let's gooooo
fn main() {
    let (image_path, theme_name, more_info, list) = parse_args();
    if list { list_themes(); return; }
    let theme = Theme::parse(&theme_name).unwrap_or_else(|| { eprintln!("{RED}Unknown theme: {theme_name}{RESET}"); exit(1); });

    if let Some(img) = &image_path {
        if !display_image(img) { exit(1); }
        println!();
    } else {
        println!("{}{}{}\n", theme.cat_color(), random_cat(), RESET);
    }

    let info = SystemInfo::collect(more_info);
    theme.render(&info, more_info);
}
// i made this with love yo!
// change it however you want i mean it is open source lmao
// god damn did this take a while to make