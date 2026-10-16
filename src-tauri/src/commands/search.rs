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

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum CategoryRelevance {
    Lowest = 0,
    Low = 30,
    Moderate = 50,
    High = 70,
    Highest = 100,
}

pub fn get_match_id(result: &SearchResult) -> String {
    if result.is_settings.unwrap_or(false) {
        "settings:spotsearch".to_string()
    } else if result.is_websearch.unwrap_or(false) {
        format!("web:{}", result.url.as_deref().unwrap_or(&result.name))
    } else if result.is_app {
        format!("app:{}", result.exec.as_deref().unwrap_or(&result.name))
    } else if let Some(path) = &result.path {
        format!("file:{}", path)
    } else {
        format!("other:{}", result.name)
    }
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

/// Checks if query contains any 3 consecutive character slice (3-gram) that matches inside text.
fn has_consecutive_3gram_match(query: &str, text: &str) -> bool {
    let query_chars: Vec<char> = query.to_lowercase().chars().collect();
    let text_lower = text.to_lowercase();

    if query_chars.len() < 3 {
        return text_lower.contains(&query.to_lowercase());
    }

    for window in query_chars.windows(3) {
        let trigram: String = window.iter().collect();
        if text_lower.contains(&trigram) {
            return true;
        }
    }
    false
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
            use std::os::windows::process::CommandExt;
            Command::new("cmd")
                .args(["/C", "start", "", url])
                .creation_flags(crate::commands::CREATE_NO_WINDOW)
                .spawn()?;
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

use crate::commands::which_cmd;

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

    let launch_counts = indexer.get_launch_counts();
    let get_launch_boost = |id: &str| -> i32 {
        launch_counts.get(id).map(|&cnt| std::cmp::min(cnt * 1500, 15000)).unwrap_or(0)
    };

    // Category groups inspired by KRunner:
    // 0: Applications
    // 1: Files
    // 2: AI / Special Commands
    // 3: Settings
    // 4: Web Search
    let mut categorized_matches: std::collections::HashMap<usize, Vec<(SearchResult, i32, CategoryRelevance)>> =
        std::collections::HashMap::new();

    // --- App results ---
    let apps_list = apps::get_apps();
    for app in apps_list.iter() {
        let app_name = &app.name_lower;
        let app_exec = &app.exec_lower;
        let app_file = &app.desktop_file_lower;
        let app_keywords = &app.keywords_lower;
        let app_generic = &app.generic_name_lower;

        // KRunner-style camelCase tokenization of app name for word-boundary matching
        let camel_tokens = indexer::tokenize_name_krunner(&app.name);

        let matches = terms.iter().all(|term| {
            app_name.contains(term)
                || app_exec.contains(term)
                || app_file.contains(term)
                || app_keywords.contains(term)
                || app_generic.contains(term)
                || is_acronym_match(term, &app.name)
                || has_consecutive_3gram_match(term, app_name)
                || has_consecutive_3gram_match(term, app_exec)
                || camel_tokens.contains(term)
        });

        if matches {
            let full_query = lower_query.trim();

            // KRunner-style term boundary analysis (non-alphanumeric separators)
            let words: Vec<&str> = app_name
                .split(|c: char| !c.is_alphanumeric())
                .filter(|w| !w.is_empty())
                .collect();
            let exact_word_match = words.iter().any(|w| *w == full_query);
            let word_prefix_match = words.iter().any(|w| w.starts_with(full_query));
            let trigram_match = has_consecutive_3gram_match(full_query, app_name);

            // Also check camelCase-tokenized word boundaries (KRunner applications runner pattern)
            let camel_words: Vec<&str> = camel_tokens.split_whitespace().collect();
            let camel_word_match = camel_words.iter().any(|w| *w == full_query);
            let camel_prefix_match = camel_words.iter().any(|w| w.starts_with(full_query));

            let mut match_score: i32 = 15000;
            let cat_relevance: CategoryRelevance;

            if app_name == full_query {
                cat_relevance = CategoryRelevance::Highest;
                match_score += 30000;
            } else if app_name.starts_with(full_query) {
                cat_relevance = CategoryRelevance::High;
                match_score += 25000;
            } else if exact_word_match {
                cat_relevance = CategoryRelevance::High;
                match_score += 22000;
            } else if word_prefix_match {
                cat_relevance = CategoryRelevance::High;
                match_score += 18000;
            } else if camel_word_match {
                cat_relevance = CategoryRelevance::High;
                match_score += 17000;
            } else if camel_prefix_match {
                cat_relevance = CategoryRelevance::High;
                match_score += 16000;
            } else if is_acronym_match(full_query, &app.name) {
                cat_relevance = CategoryRelevance::High;
                match_score += 15000;
            } else if app_name.contains(full_query) {
                cat_relevance = CategoryRelevance::Moderate;
                match_score += 12000;
            } else if trigram_match {
                cat_relevance = CategoryRelevance::Moderate;
                match_score += 10000;
            } else if app_exec.starts_with(full_query) || app_file.starts_with(full_query) {
                cat_relevance = CategoryRelevance::High;
                match_score += 8000;
            } else if app_keywords.contains(full_query) || app_generic.contains(full_query) {
                cat_relevance = CategoryRelevance::Moderate;
                match_score += 6000;
            } else {
                cat_relevance = CategoryRelevance::Moderate;
                match_score += 3000;
            }

            let coverage_ratio = (full_query.len() as f32) / (app.name.len() as f32);
            match_score += (coverage_ratio * 2000.0) as i32;

            let sr = SearchResult {
                name: app.name.clone(),
                path: None,
                icon_data: app.icon_data.clone(),
                is_app: true,
                exec: Some(app.exec.clone()),
                subtitle: app.generic_name.clone().or(app.categories.clone()),
                is_websearch: Some(false),
                url: None,
                is_terminal: Some(app.terminal),
                is_settings: Some(false),
            };

            let match_id = get_match_id(&sr);
            let launch_boost = get_launch_boost(&match_id);
            let total_score = (cat_relevance as i32 * 1_000_000) + match_score + launch_boost;

            categorized_matches.entry(0).or_default().push((sr, total_score, cat_relevance));
        }

    }

    // --- File results ---
    let scored_files = indexer.search_with_scores(query);
    for (mut fr, raw_score) in scored_files {
        fr.subtitle = fr.path.clone();
        fr.is_websearch = Some(false);
        fr.is_terminal = Some(false);
        fr.is_settings = Some(false);

        let name_lower = fr.name.to_lowercase();
        let full_query = lower_query.trim();

        let cat_relevance = if name_lower == full_query {
            CategoryRelevance::High
        } else if name_lower.starts_with(full_query) {
            CategoryRelevance::Moderate
        } else if name_lower.contains(full_query) {
            CategoryRelevance::Low
        } else {
            CategoryRelevance::Low
        };

        let match_id = get_match_id(&fr);
        let launch_boost = get_launch_boost(&match_id);
        let total_score = (cat_relevance as i32 * 1_000_000) + raw_score + launch_boost;

        categorized_matches.entry(1).or_default().push((fr, total_score, cat_relevance));
    }

    // --- AI Query Handling ---
    if lower_query.starts_with('>') {
        let ai_query = query[1..].trim();
        if !ai_query.is_empty() {
            let escaped_query = ai_query.replace("'", "'\\''");
            let sr = SearchResult {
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
            };
            let match_id = get_match_id(&sr);
            let launch_boost = get_launch_boost(&match_id);
            let cat_relevance = CategoryRelevance::Highest;
            let total_score = (cat_relevance as i32 * 1_000_000) + 100_000 + launch_boost;
            categorized_matches.entry(2).or_default().push((sr, total_score, cat_relevance));
        }
    }

    // --- Settings shortcut result ---
    let trimmed = query.trim();
    if !trimmed.is_empty() {
        let trimmed_lower = trimmed.to_lowercase();
        if "settings".contains(&trimmed_lower)
            || "preferences".contains(&trimmed_lower)
            || "configuration".contains(&trimmed_lower)
            || "spotsearch".contains(&trimmed_lower)
            || "setup".contains(&trimmed_lower)
            || "config".contains(&trimmed_lower)
        {
            let sr = SearchResult {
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
            };
            let match_id = get_match_id(&sr);
            let launch_boost = get_launch_boost(&match_id);
            let cat_relevance = CategoryRelevance::Moderate;
            let total_score = (cat_relevance as i32 * 1_000_000) + 20_000 + launch_boost;
            categorized_matches.entry(3).or_default().push((sr, total_score, cat_relevance));
        }
    }

    // --- Web Search result ---
    if !trimmed.is_empty() {
        let encoded = percent_encode(trimmed);
        let web_url = config.web_search_template.replace("{query}", &encoded);
        let browser_display = if config.web_browser == "default" || config.web_browser.trim().is_empty() {
            "default browser".to_string()
        } else {
            config.web_browser.clone()
        };

        let sr = SearchResult {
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
        };
        let match_id = get_match_id(&sr);
        let launch_boost = get_launch_boost(&match_id);
        let cat_relevance = CategoryRelevance::Lowest;
        let total_score = (cat_relevance as i32 * 1_000_000) + 1_000 + launch_boost;
        categorized_matches.entry(4).or_default().push((sr, total_score, cat_relevance));
    }

    // --- KRunner Fair Category Distribution Algorithm ---
    // Ported from CategoryDistributionProxyModel::filterAcceptsRow in resultsmodel.cpp.
    // Each category may occupy a maximum of 1/(i+2) of the total limit,
    // with at least 1 match shown per category. Items allocated to earlier
    // categories reduce the available space for later ones.
    // Sort items within each category descending by total_score
    for items in categorized_matches.values_mut() {
        items.sort_by(|a, b| b.1.cmp(&a.1));
    }

    // Order active categories by highest CategoryRelevance (then by key for stability)
    let mut category_keys: Vec<usize> = categorized_matches.keys().cloned().collect();
    category_keys.sort_by(|&cat_a, &cat_b| {
        let max_a = categorized_matches[&cat_a].first().map(|x| x.2).unwrap_or(CategoryRelevance::Lowest);
        let max_b = categorized_matches[&cat_b].first().map(|x| x.2).unwrap_or(CategoryRelevance::Lowest);
        max_b.cmp(&max_a).then_with(|| cat_a.cmp(&cat_b))
    });

    let total_limit: usize = 36;
    let num_categories = category_keys.len();
    let mut final_results = Vec::new();

    if num_categories > 0 {
        // KRunner CategoryDistributionProxyModel: track items_before for proper budget accounting
        let mut items_before: usize = 0;

        for (i, &cat_key) in category_keys.iter().enumerate() {
            if let Some(items) = categorized_matches.get(&cat_key) {
                let max_cat_items = if num_categories > 1 {
                    // KRunner formula: available_space = limit - items_before - ceil(limit / category_count)
                    let reserved_for_remaining = ((total_limit as f64) / (num_categories as f64)).ceil() as usize;
                    let available_space = total_limit.saturating_sub(items_before).saturating_sub(reserved_for_remaining);

                    // The further down the category, the less space: ceil(limit / (i + 2))
                    let position_cap = ((total_limit as f64) / ((i + 2) as f64)).ceil() as usize;

                    // At least 1 item per category
                    std::cmp::max(1, std::cmp::min(available_space, position_cap))
                } else {
                    total_limit
                };

                let take_count = std::cmp::min(items.len(), max_cat_items);
                for item in items.iter().take(take_count) {
                    final_results.push(item.0.clone());
                }
                items_before += take_count;
            }
        }
    }

    final_results.truncate(total_limit);

    #[cfg(target_os = "windows")]
    for result in &mut final_results {
        if result.icon_data.is_none() {
            if let Some(ref path_str) = result.path {
                let lower = path_str.to_lowercase();
                if lower.ends_with(".exe") || lower.ends_with(".lnk") || lower.ends_with(".url") || lower.ends_with(".ico") {
                    result.icon_data = crate::windows_icons::extract_icon_as_data_uri(std::path::Path::new(path_str));
                }
            }
        }
    }

    final_results

}

#[command]
pub fn open_result(
    app: AppHandle,
    result: SearchResult,
    config_state: State<'_, Mutex<AppConfig>>,
    indexer: State<'_, indexer::Indexer>,
) {
    let match_id = get_match_id(&result);
    indexer.record_launch(&match_id);

    let config = config_state.lock().unwrap().clone();
    if result.is_settings.unwrap_or(false) {
        let app_clone = app.clone();
        tauri::async_runtime::spawn(async move {
            crate::commands::settings::open_settings(app_clone).await;
        });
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
                    use std::os::windows::process::CommandExt;
                    let _ = Command::new("cmd")
                        .args(["/C", "start", "", &exec])
                        .creation_flags(crate::commands::CREATE_NO_WINDOW)
                        .spawn();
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
                use std::os::windows::process::CommandExt;
                let _ = Command::new("cmd")
                    .args(["/C", "start", "", &path])
                    .creation_flags(crate::commands::CREATE_NO_WINDOW)
                    .spawn();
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
        let mut cmd = Command::new("agy");
        cmd.arg("--print").arg(&full_query).stdout(Stdio::piped());
        #[cfg(target_os = "windows")]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(crate::commands::CREATE_NO_WINDOW);
        }
        let mut child = match cmd.spawn() {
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
pub async fn check_agy_status() -> bool {
    tauri::async_runtime::spawn_blocking(|| {
        let mut cmd = Command::new("agy");
        cmd.arg("--help");
        #[cfg(target_os = "windows")]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(crate::commands::CREATE_NO_WINDOW);
        }
        match cmd.output() {
            Ok(output) => output.status.success(),
            Err(_) => false,
        }
    })
    .await
    .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_category_relevance_ordering() {
        assert!(CategoryRelevance::Highest > CategoryRelevance::High);
        assert!(CategoryRelevance::High > CategoryRelevance::Moderate);
        assert!(CategoryRelevance::Moderate > CategoryRelevance::Low);
        assert!(CategoryRelevance::Low > CategoryRelevance::Lowest);
    }

    #[test]
    fn test_match_id_generation() {
        let app_result = SearchResult {
            name: "Firefox Web Browser".to_string(),
            path: None,
            icon_data: None,
            is_app: true,
            exec: Some("firefox %u".to_string()),
            subtitle: None,
            is_websearch: Some(false),
            url: None,
            is_terminal: Some(false),
            is_settings: Some(false),
        };
        assert_eq!(get_match_id(&app_result), "app:firefox %u");

        let settings_result = SearchResult {
            name: "Settings".to_string(),
            path: None,
            icon_data: None,
            is_app: false,
            exec: None,
            subtitle: None,
            is_websearch: Some(false),
            url: None,
            is_terminal: Some(false),
            is_settings: Some(true),
        };
        assert_eq!(get_match_id(&settings_result), "settings:spotsearch");

        let file_result = SearchResult {
            name: "document.pdf".to_string(),
            path: Some("/home/user/document.pdf".to_string()),
            icon_data: None,
            is_app: false,
            exec: None,
            subtitle: None,
            is_websearch: Some(false),
            url: None,
            is_terminal: Some(false),
            is_settings: Some(false),
        };
        assert_eq!(get_match_id(&file_result), "file:/home/user/document.pdf");
    }

    #[test]
    fn test_acronym_match() {
        assert!(is_acronym_match("vsc", "Visual Studio Code"));
        assert!(is_acronym_match("gc", "Google Chrome"));
        assert!(!is_acronym_match("xyz", "Google Chrome"));
    }

    #[test]
    fn test_trigram_match() {
        assert!(has_consecutive_3gram_match("chr", "Google Chrome"));
        assert!(has_consecutive_3gram_match("fire", "Firefox"));
        assert!(!has_consecutive_3gram_match("zzz", "Firefox"));
    }
}

