use std::process::Command;
use tauri::{command, AppHandle, State};
use std::sync::Mutex;
use crate::apps;
use crate::config::AppConfig;
use crate::indexer;

#[derive(serde::Serialize, serde::Deserialize, Clone)]
pub struct SearchResult {
    pub name: String,
    pub path: Option<String>,
    pub icon_data: Option<String>,
    pub is_app: bool,
    pub exec: Option<String>,
    pub subtitle: Option<String>,
    #[serde(default)]
    pub is_websearch: Option<bool>,
    #[serde(default)]
    pub url: Option<String>,
    #[serde(default)]
    pub is_terminal: Option<bool>,
    #[serde(default)]
    pub is_settings: Option<bool>,
}

fn is_acronym_match(query: &str, name: &str) -> bool {
    let name_lower = name.to_lowercase();
    let query_lower = query.to_lowercase();

    let initials: String = name_lower
        .split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .filter_map(|word| word.chars().next())
        .collect();

    if initials.is_empty() {
        return false;
    }

    initials.starts_with(&query_lower) || query_lower.starts_with(&initials)
}

fn percent_encode(input: &str) -> String {
    let mut encoded = String::new();
    for byte in input.as_bytes() {
        match *byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                encoded.push(*byte as char);
            }
            b' ' => {
                encoded.push('+');
            }
            _ => {
                encoded.push_str(&format!("%{:02X}", byte));
            }
        }
    }
    encoded
}

fn open_url(url: &str, browser: &str) -> Result<(), std::io::Error> {
    if browser == "default" || browser.trim().is_empty() {
        #[cfg(target_os = "windows")]
        {
            Command::new("cmd").args(["/C", "start", "", url]).spawn()?;
        }
        #[cfg(not(target_os = "windows"))]
        {
            Command::new("xdg-open").arg(url).spawn()?;
        }
    } else {
        let parts: Vec<&str> = browser.split_whitespace().collect();
        if !parts.is_empty() {
            let mut cmd = Command::new(parts[0]);
            cmd.args(&parts[1..]);
            cmd.arg(url);
            cmd.spawn()?;
        }
    }
    Ok(())
}

fn which_cmd(cmd: &str) -> bool {
    #[cfg(target_os = "windows")]
    {
        Command::new("where")
            .arg(cmd)
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status()
            .map(|s| s.success())
            .unwrap_or(false)
    }
    #[cfg(not(target_os = "windows"))]
    {
        Command::new("which")
            .arg(cmd)
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status()
            .map(|s| s.success())
            .unwrap_or(false)
    }
}

fn detect_terminal_emulator() -> Option<String> {
    #[cfg(target_os = "windows")]
    {
        let common_terminals = vec!["wt.exe", "powershell.exe", "cmd.exe"];
        for term in common_terminals {
            if which_cmd(term) {
                return Some(term.to_string());
            }
        }
        return Some("cmd.exe".to_string());
    }

    #[cfg(not(target_os = "windows"))]
    {
        let common_terminals = vec![
            "alacritty",
            "kitty",
            "wezterm",
            "konsole",
            "gnome-terminal",
            "xfce4-terminal",
            "xterm",
            "foot",
            "urxvt",
            "termite",
        ];

        for term in common_terminals {
            if which_cmd(term) {
                return Some(term.to_string());
            }
        }

        if which_cmd("x-terminal-emulator") {
            return Some("x-terminal-emulator".to_string());
        }

        None
    }
}

fn run_in_terminal(terminal: &str, exec: &str) -> Result<(), std::io::Error> {
    let term_bin = if terminal == "default" || terminal.trim().is_empty() {
        detect_terminal_emulator().unwrap_or_else(|| {
            if cfg!(target_os = "windows") {
                "cmd.exe".to_string()
            } else {
                "x-terminal-emulator".to_string()
            }
        })
    } else {
        terminal.to_string()
    };

    let term_lower = term_bin.to_lowercase();
    let mut cmd = Command::new(&term_bin);

    #[cfg(target_os = "windows")]
    {
        if term_lower.contains("wt") {
            cmd.args(["new-tab", "cmd.exe", "/K", exec]);
        } else if term_lower.contains("powershell") {
            cmd.args(["-NoExit", "-Command", exec]);
        } else {
            cmd.args(["/K", exec]);
        }
    }

    #[cfg(not(target_os = "windows"))]
    {
        if term_lower.contains("gnome-terminal") {
            cmd.args(["--", "sh", "-c", exec]);
        } else if term_lower.contains("wezterm") {
            cmd.args(["start", "--", "sh", "-c", exec]);
        } else if term_lower.contains("kitty") {
            cmd.args(["--", "sh", "-c", exec]);
        } else {
            cmd.args(["-e", "sh", "-c", exec]);
        }
    }

    cmd.spawn()?;
    Ok(())
}

fn should_run_in_terminal(exec: &str, is_desktop_terminal: bool, terminal_apps: &[String]) -> bool {
    if is_desktop_terminal {
        return true;
    }
    let cmd = exec.split_whitespace().next().unwrap_or("").trim();
    let cmd_name = std::path::Path::new(cmd)
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| cmd.to_string());

    terminal_apps.iter().any(|app| {
        let app_trimmed = app.trim().to_lowercase();
        cmd_name.to_lowercase() == app_trimmed || cmd.to_lowercase() == app_trimmed
    })
}

pub fn strip_ansi_codes(input: &str) -> String {
    let mut result = String::new();
    let mut chars = input.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\x1b' || c == '\u{1b}' {
            if let Some('[') = chars.peek() {
                let _ = chars.next(); // consume '['
                while let Some(&next_c) = chars.peek() {
                    let _ = chars.next();
                    if next_c.is_ascii_alphabetic() {
                        break;
                    }
                }
            }
        } else {
            result.push(c);
        }
    }
    result
}

#[command]
pub fn search(
    query: &str,
    indexer: State<'_, indexer::Indexer>,
    config_state: State<'_, Mutex<AppConfig>>,
) -> Vec<SearchResult> {
    let config = config_state.lock().unwrap().clone();
    let lower_query = query.to_lowercase();
    let terms: Vec<&str> = lower_query.split_whitespace().collect();

    if terms.is_empty() {
        return Vec::new();
    }

    // --- App results ---
    let mut app_results = Vec::new();
    let apps_list = apps::get_apps();
    for app in apps_list {
        let app_name = &app.name_lower;
        let app_exec = &app.exec_lower;
        let app_file = &app.desktop_file_lower;
        let app_keywords = &app.keywords_lower;
        let app_generic = &app.generic_name_lower;

        let matches = terms.iter().all(|term| {
            app_name.contains(term)
                || app_exec.contains(term)
                || app_file.contains(term)
                || app_keywords.contains(term)
                || app_generic.contains(term)
                || is_acronym_match(term, &app.name)
        });

        if matches {
            app_results.push(SearchResult {
                name: app.name,
                path: None,
                icon_data: app.icon_data,
                is_app: true,
                exec: Some(app.exec.clone()),
                subtitle: app.generic_name.clone().or(app.categories.clone()),
                is_websearch: Some(false),
                url: None,
                is_terminal: Some(app.terminal),
                is_settings: Some(false),
            });
        }
    }
    app_results.sort_by_key(|r| r.name.len());
    app_results.truncate(5);

    // --- File results ---
    let mut file_results = indexer.search(query);
    for fr in &mut file_results {
        fr.subtitle = fr.path.clone();
        fr.is_websearch = Some(false);
        fr.is_terminal = Some(false);
        fr.is_settings = Some(false);
    }
    file_results.truncate(30);

    let mut results = app_results;
    results.append(&mut file_results);

    // --- Web Search result ---
    let trimmed = query.trim();
    if !trimmed.is_empty() {
        let encoded = percent_encode(trimmed);
        let web_url = config.web_search_template.replace("{query}", &encoded);
        
        let browser_display = if config.web_browser == "default" || config.web_browser.trim().is_empty() {
            "default browser".to_string()
        } else {
            config.web_browser.clone()
        };

        results.push(SearchResult {
            name: format!("Search the web for '{}'", trimmed),
            path: None,
            icon_data: None,
            is_app: false,
            exec: None,
            subtitle: Some(format!("Opens in {}", browser_display)),
            is_websearch: Some(true),
            url: Some(web_url),
            is_terminal: Some(false),
            is_settings: Some(false),
        });
    }

    // --- AI Query Handling ---
    if lower_query.starts_with('>') {
        let ai_query = query[1..].trim();
        if !ai_query.is_empty() {
            let escaped_query = ai_query.replace("'", "'\\''");
            results.insert(0, SearchResult {
                name: format!("Ask AI: {}", ai_query),
                path: None,
                icon_data: None,
                is_app: true,
                exec: Some(format!("agy -i '{}'", escaped_query)),
                subtitle: Some("Opens a local AI terminal session".to_string()),
                is_websearch: Some(false),
                url: None,
                is_terminal: Some(true),
                is_settings: Some(false),
            });
        }
    }

    // --- Settings shortcut result ---
    if !trimmed.is_empty() {
        let trimmed_lower = trimmed.to_lowercase();
        if "settings".contains(&trimmed_lower)
            || "preferences".contains(&trimmed_lower)
            || "configuration".contains(&trimmed_lower)
            || "spotsearch".contains(&trimmed_lower)
            || "setup".contains(&trimmed_lower)
            || "config".contains(&trimmed_lower)
        {
            results.push(SearchResult {
                name: "SpotSearch Settings".to_string(),
                path: None,
                icon_data: None,
                is_app: false,
                exec: None,
                subtitle: Some("Configure search paths, exclusions, themes, browser, and terminal".to_string()),
                is_websearch: Some(false),
                url: None,
                is_terminal: Some(false),
                is_settings: Some(true),
            });
        }
    }

    results
}

#[command]
pub fn open_result(
    app: AppHandle,
    result: SearchResult,
    config_state: State<'_, Mutex<AppConfig>>,
) {
    let config = config_state.lock().unwrap().clone();
    if result.is_settings.unwrap_or(false) {
        crate::commands::settings::open_settings(app.clone());
    } else if result.is_websearch.unwrap_or(false) {
        if let Some(url) = result.url {
            let _ = open_url(&url, &config.web_browser);
        }
    } else if result.is_app {
        if let Some(exec) = result.exec {
            let is_term = should_run_in_terminal(
                &exec,
                result.is_terminal.unwrap_or(false),
                &config.terminal_apps,
            );
            if is_term {
                let _ = run_in_terminal(&config.terminal, &exec);
            } else {
                #[cfg(target_os = "windows")]
                {
                    let _ = Command::new("cmd").args(["/C", "start", "", &exec]).spawn();
                }
                #[cfg(not(target_os = "windows"))]
                {
                    let mut cmd = Command::new("sh");
                    cmd.args(["-c", &exec]);
                    let _ = cmd.spawn();
                }
            }
        }
    } else {
        if let Some(path) = result.path {
            #[cfg(target_os = "windows")]
            {
                let _ = Command::new("cmd").args(["/C", "start", "", &path]).spawn();
            }
            #[cfg(not(target_os = "windows"))]
            {
                let _ = Command::new("xdg-open").arg(path).spawn();
            }
        }
    }
    crate::hide_main_window(&app);
}

#[command]
pub fn ask_ai(app: AppHandle, query: String) {
    use std::io::Read;
    use std::process::{Command, Stdio};
    use std::thread;
    use tauri::Emitter;

    let app_clone = app.clone();
    thread::spawn(move || {
        let meta_prompt = "You are a fast, small, and accurate assistant. Please provide concise and direct answers without extra fluff. ";
        let full_query = format!("{}{}", meta_prompt, query);
        let mut child = match Command::new("agy")
            .arg("--model")
            .arg("Gemini 3.5 Flash (Low)")
            .arg("--print")
            .arg(&full_query)
            .stdout(Stdio::piped())
            .spawn()
        {
            Ok(c) => c,
            Err(e) => {
                let _ = app_clone.emit("ai-error", e.to_string());
                return;
            }
        };

        if let Some(mut stdout) = child.stdout.take() {
            let mut buf = [0u8; 128];
            while let Ok(n) = stdout.read(&mut buf) {
                if n == 0 {
                    break;
                }
                let chunk = String::from_utf8_lossy(&buf[..n]).into_owned();
                let clean_chunk = strip_ansi_codes(&chunk);
                let _ = app_clone.emit("ai-chunk", clean_chunk);
            }
        }
        let _ = child.wait();
        let _ = app_clone.emit("ai-done", ());
    });
}

#[command]
pub fn check_agy_status() -> bool {
    match Command::new("agy").arg("--help").output() {
        Ok(output) => output.status.success(),
        Err(_) => false,
    }
}
