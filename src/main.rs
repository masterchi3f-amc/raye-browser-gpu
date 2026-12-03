use std::env;
use std::fs;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Clone)]
struct BrowserSpec {
    id: &'static str,
    label: &'static str,
    desktop_name: &'static str,
    bin_alt: &'static str,
}

#[derive(Clone, Copy)]
enum GpuMode {
    DisableGpu,
    OpenGlDesktop,
    VulkanAngle,
}

impl GpuMode {
    fn flag(self) -> &'static str {
        match self {
            GpuMode::DisableGpu => "--disable-gpu",
            GpuMode::OpenGlDesktop => "--use-gl=desktop",
            GpuMode::VulkanAngle => "--use-gl=angle --use-angle=vulkan",
        }
    }

    fn status_label(self) -> &'static str {
        match self {
            GpuMode::DisableGpu => "Disabled (--disable-gpu)",
            GpuMode::OpenGlDesktop => "OpenGL (--use-gl=desktop)",
            GpuMode::VulkanAngle => "Vulkan (--use-gl=angle --use-angle=vulkan)",
        }
    }
}

const BROWSERS: [BrowserSpec; 2] = [
    BrowserSpec {
        id: "google-chrome",
        label: "Google Chrome",
        desktop_name: "google-chrome.desktop",
        bin_alt: "google-chrome-stable",
    },
    BrowserSpec {
        id: "opera",
        label: "Opera",
        desktop_name: "opera.desktop",
        bin_alt: "opera",
    },
];

const KNOWN_FLAGS: [&str; 3] = [
    "--disable-gpu",
    "--use-gl=desktop",
    "--use-gl=angle --use-angle=vulkan",
];

fn home_dir() -> Result<PathBuf, String> {
    env::var_os("HOME")
        .map(PathBuf::from)
        .ok_or_else(|| "HOME environment variable is not set.".to_string())
}

fn user_app_dir(home: &Path) -> PathBuf {
    home.join(".local/share/applications")
}

fn user_bin_dir(home: &Path) -> PathBuf {
    home.join(".local/bin")
}

fn detect_desktop_source(desktop_name: &str) -> Option<PathBuf> {
    let candidates = [
        PathBuf::from("/usr/share/applications").join(desktop_name),
        PathBuf::from("/usr/local/share/applications").join(desktop_name),
        PathBuf::from("/var/lib/flatpak/exports/share/applications").join(desktop_name),
    ];
    candidates.into_iter().find(|p| p.is_file())
}

fn find_in_path(bin_name: &str, exclude_dir: Option<&Path>) -> Option<PathBuf> {
    let path_var = env::var_os("PATH")?;
    for dir in env::split_paths(&path_var) {
        if let Some(excl) = exclude_dir {
            if dir == excl {
                continue;
            }
        }
        let candidate = dir.join(bin_name);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

fn detect_binary(spec: &BrowserSpec, bin_dir: &Path) -> Option<PathBuf> {
    find_in_path(spec.id, Some(bin_dir))
        .or_else(|| find_in_path(spec.bin_alt, Some(bin_dir)))
}

fn get_applied_mode(spec: &BrowserSpec, app_dir: &Path, bin_dir: &Path) -> String {
    let desktop_file = app_dir.join(spec.desktop_name);
    let wrapper_file = bin_dir.join(spec.id);

    let target = if desktop_file.is_file() {
        Some(desktop_file)
    } else if wrapper_file.is_file() {
        Some(wrapper_file)
    } else {
        None
    };

    let Some(path) = target else {
        return "Default (No Override)".to_string();
    };

    let content = match fs::read_to_string(&path) {
        Ok(c) => c,
        Err(_) => return "Default (No Override)".to_string(),
    };

    if content.contains("--disable-gpu") {
        GpuMode::DisableGpu.status_label().to_string()
    } else if content.contains("--use-angle=vulkan") {
        GpuMode::VulkanAngle.status_label().to_string()
    } else if content.contains("--use-gl=desktop") {
        GpuMode::OpenGlDesktop.status_label().to_string()
    } else {
        "Default (No Override)".to_string()
    }
}

fn strip_flags_from_line(line: &str) -> String {
    let mut cleaned = line.to_string();
    for flag in KNOWN_FLAGS {
        let with_space = format!(" {flag}");
        cleaned = cleaned.replace(&with_space, "");
    }
    cleaned
}

fn inject_flag_into_exec(line: &str, flag: &str) -> String {
    let cleaned = strip_flags_from_line(line);
    let tokens = [" %U", " %u", " %F", " %f"];
    for token in tokens {
        if let Some(pos) = cleaned.rfind(token) {
            let (before, after) = cleaned.split_at(pos);
            return format!("{before} {flag}{after}");
        }
    }
    format!("{cleaned} {flag}")
}

fn make_executable(path: &Path) -> Result<(), String> {
    #[cfg(unix)]
    {
        let mut perms = fs::metadata(path)
            .map_err(|e| format!("Failed to read metadata for {}: {e}", path.display()))?
            .permissions();
        perms.set_mode(0o755);
        fs::set_permissions(path, perms)
            .map_err(|e| format!("Failed to set permissions on {}: {e}", path.display()))?;
    }
    Ok(())
}

fn apply_override(spec: &BrowserSpec, mode: GpuMode, app_dir: &Path, bin_dir: &Path) -> Result<(), String> {
    fs::create_dir_all(app_dir).map_err(|e| format!("Failed to create {}: {e}", app_dir.display()))?;
    fs::create_dir_all(bin_dir).map_err(|e| format!("Failed to create {}: {e}", bin_dir.display()))?;

    let mut applied_any = false;

    if let Some(src_desktop) = detect_desktop_source(spec.desktop_name) {
        let raw = fs::read_to_string(&src_desktop)
            .map_err(|e| format!("Failed to read {}: {e}", src_desktop.display()))?;
        let mut out_lines = Vec::new();
        for line in raw.lines() {
            if line.starts_with("Exec=") {
                out_lines.push(inject_flag_into_exec(line, mode.flag()));
            } else {
                out_lines.push(line.to_string());
            }
        }
        let mut rendered = out_lines.join("\n");
        if raw.ends_with('\n') {
            rendered.push('\n');
        }
        let dest_desktop = app_dir.join(spec.desktop_name);
        fs::write(&dest_desktop, rendered)
            .map_err(|e| format!("Failed to write {}: {e}", dest_desktop.display()))?;
        applied_any = true;
    }

    if let Some(real_bin) = detect_binary(spec, bin_dir) {
        let wrapper_path = bin_dir.join(spec.id);
        let script = format!(
            "#!/usr/bin/env bash\n# Managed by raye-browser-gpu-fix\nexec \"{}\" {} \"$@\"\n",
            real_bin.display(),
            mode.flag()
        );
        fs::write(&wrapper_path, script)
            .map_err(|e| format!("Failed to write {}: {e}", wrapper_path.display()))?;
        make_executable(&wrapper_path)?;
        applied_any = true;
    }

    if applied_any {
        println!("[OK] Applied '{}' to {}.", mode.flag(), spec.label);
    } else {
        println!("[SKIP] {} was not found on this system.", spec.label);
    }
    Ok(())
}

fn reset_override(spec: &BrowserSpec, app_dir: &Path, bin_dir: &Path) -> Result<(), String> {
    let mut removed = false;
    let desktop_file = app_dir.join(spec.desktop_name);
    let wrapper_file = bin_dir.join(spec.id);

    if desktop_file.is_file() {
        fs::remove_file(&desktop_file)
            .map_err(|e| format!("Failed to remove {}: {e}", desktop_file.display()))?;
        removed = true;
    }
    if wrapper_file.is_file() {
        fs::remove_file(&wrapper_file)
            .map_err(|e| format!("Failed to remove {}: {e}", wrapper_file.display()))?;
        removed = true;
    }

    if removed {
        println!("[OK] Reset {} back to default settings.", spec.label);
    } else {
        println!("[INFO] {} had no active overrides to reset.", spec.label);
    }
    Ok(())
}

fn prompt_line(prompt: &str) -> Result<String, String> {
    use std::io::{self, Write};
    print!("{prompt}");
    io::stdout().flush().map_err(|e| e.to_string())?;
    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .map_err(|e| format!("Failed to read input: {e}"))?;
    Ok(input.trim().to_string())
}

fn print_status(app_dir: &Path, bin_dir: &Path) {
    println!("========================================================");
    println!(" Raye Linux - Chrome & Opera GPU Override Manager (Rust)");
    println!("========================================================");
    for spec in &BROWSERS {
        let installed = detect_desktop_source(spec.desktop_name).is_some()
            || detect_binary(spec, bin_dir).is_some();
        let installed_str = if installed { "Yes" } else { "No" };
        let state = get_applied_mode(spec, app_dir, bin_dir);
        println!(
            " {:<15} | Installed: {:<3} | Status: {}",
            spec.label, installed_str, state
        );
    }
    println!("========================================================");
}

fn select_target_browsers() -> Result<Vec<BrowserSpec>, String> {
    println!("\nWhich browser(s) do you want to modify?");
    println!("  1) Both Google Chrome and Opera (if installed)");
    println!("  2) Google Chrome only");
    println!("  3) Opera only");
    let choice = prompt_line("Select [1-3]: ")?;
    match choice.as_str() {
        "1" => Ok(BROWSERS.to_vec()),
        "2" => Ok(vec![BROWSERS[0].clone()]),
        "3" => Ok(vec![BROWSERS[1].clone()]),
        _ => Err("Invalid browser selection.".to_string()),
    }
}

fn run() -> Result<(), String> {
    let home = home_dir()?;
    let app_dir = user_app_dir(&home);
    let bin_dir = user_bin_dir(&home);

    print_status(&app_dir, &bin_dir);
    println!("\nChoose an action:");
    println!("  1) Turn OFF Hardware Acceleration (--disable-gpu)");
    println!("  2) Force Legacy OpenGL backend (--use-gl=desktop)");
    println!("  3) Force Vulkan backend (--use-gl=angle --use-angle=vulkan)");
    println!("  4) Reset / Remove all overrides (Restore default behavior)");
    println!("  5) Exit\n");

    let action = prompt_line("Enter option [1-5]: ")?;
    match action.as_str() {
        "1" => {
            let targets = select_target_browsers()?;
            for spec in &targets {
                apply_override(spec, GpuMode::DisableGpu, &app_dir, &bin_dir)?;
            }
        }
        "2" => {
            let targets = select_target_browsers()?;
            for spec in &targets {
                apply_override(spec, GpuMode::OpenGlDesktop, &app_dir, &bin_dir)?;
            }
        }
        "3" => {
            let targets = select_target_browsers()?;
            for spec in &targets {
                apply_override(spec, GpuMode::VulkanAngle, &app_dir, &bin_dir)?;
            }
        }
        "4" => {
            let targets = select_target_browsers()?;
            for spec in &targets {
                reset_override(spec, &app_dir, &bin_dir)?;
            }
        }
        "5" => return Ok(()),
        _ => return Err("Invalid action selection.".to_string()),
    }

    let _ = Command::new("update-desktop-database")
        .arg(&app_dir)
        .output();

    println!("\nDone. Close all open browser windows completely and reopen to apply.");
    let path_env = env::var("PATH").unwrap_or_default();
    let bin_str = bin_dir.to_string_lossy();
    if !path_env.split(':').any(|p| p == bin_str.as_ref()) {
        println!(
            "Note: Add 'export PATH=\"{}:$PATH\"' to ~/.bashrc if launching from terminal.",
            bin_dir.display()
        );
    }

    Ok(())
}

fn main() {
    if let Err(err) = run() {
        eprintln!("Error: {err}");
        std::process::exit(1);
    }
}