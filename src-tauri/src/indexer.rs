use crate::SearchResult;
use directories::BaseDirs;
use rusqlite::{params, Connection, Result};
use std::fs;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use walkdir::WalkDir;

#[derive(Clone)]
pub struct Indexer {
    db_path: PathBuf,
    read_conn: Arc<Mutex<Connection>>,
}

/// Split a filename into word-boundary tokens like KRunner does.
/// Handles camelCase, PascalCase, snake_case, kebab-case, dot.separated, and numeric boundaries.
/// Example: "MyDocumentV2-final.txt" -> "my document v 2 final txt"
pub fn tokenize_name_krunner(name: &str) -> String {
    let mut tokens = Vec::new();
    let mut current = String::new();

    let chars: Vec<char> = name.chars().collect();
    let len = chars.len();

    for i in 0..len {
        let c = chars[i];

        // Separators: split on non-alphanumeric
        if !c.is_alphanumeric() {
            if !current.is_empty() {
                tokens.push(current.clone());
                current.clear();
            }
            continue;
        }

        // CamelCase boundary: lowercase followed by uppercase
        if !current.is_empty() {
            let prev = chars[i - 1];
            if prev.is_lowercase() && c.is_uppercase() {
                tokens.push(current.clone());
                current.clear();
            }
            // Numeric boundary: letter->digit or digit->letter
            else if (prev.is_alphabetic() && c.is_ascii_digit())
                || (prev.is_ascii_digit() && c.is_alphabetic())
            {
                tokens.push(current.clone());
                current.clear();
            }
            // Uppercase run followed by uppercase+lowercase (e.g. "HTMLParser" -> "HTML" + "Parser")
            else if prev.is_uppercase() && c.is_uppercase() && i + 1 < len && chars[i + 1].is_lowercase() {
                tokens.push(current.clone());
                current.clear();
            }
        }

        current.push(c.to_ascii_lowercase());
    }

    if !current.is_empty() {
        tokens.push(current);
    }

    tokens.join(" ")
}

impl Indexer {
    pub fn new() -> Result<Self> {
        let config_dir = if let Some(base_dirs) = BaseDirs::new() {
            base_dirs.config_dir().join("launcher")
        } else if let Ok(home) = std::env::var("HOME") {
            PathBuf::from(home).join(".config").join("launcher")
        } else {
            std::env::temp_dir().join("spotsearch")
        };

        if !config_dir.exists() {
            let _ = fs::create_dir_all(&config_dir);
        }

        let db_path = config_dir.join("index.db");
        let conn = Connection::open(&db_path)?;

        // Enable WAL mode so reads and writes can happen concurrently
        conn.pragma_update(None, "journal_mode", "WAL")?;

        // Ensure the FTS5 table exists with KRunner-style tokenization.
        // We use unicode61 tokenizer with separators configured for path delimiters
        // and common programming characters, plus a name_tokens column that stores
        // pre-split camelCase/kebab-case tokens for word-boundary matching.
        conn.execute(
            "CREATE VIRTUAL TABLE IF NOT EXISTS files USING fts5(
                name,
                name_tokens,
                path,
                extension UNINDEXED,
                modified UNINDEXED,
                prefix='2,3,4'
            );",
            [],
        )?;

        // Launch tracking table for KRunner-style usage statistics and relevance boosting
        conn.execute(
            "CREATE TABLE IF NOT EXISTS launches (
                id TEXT PRIMARY KEY,
                count INTEGER NOT NULL DEFAULT 0,
                last_launched INTEGER NOT NULL DEFAULT 0
            );",
            [],
        )?;

        Ok(Self {
            db_path: db_path.clone(),
            read_conn: Arc::new(Mutex::new(conn)),
        })
    }

    /// Record a match launch (execution/opening) in persistent SQLite database
    pub fn record_launch(&self, match_id: &str) {
        let trimmed_id = match_id.trim();
        if trimmed_id.is_empty() {
            return;
        }
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);

        if let Ok(conn) = Connection::open(&self.db_path) {
            let _ = conn.execute(
                "INSERT INTO launches (id, count, last_launched)
                 VALUES (?1, 1, ?2)
                 ON CONFLICT(id) DO UPDATE SET
                    count = count + 1,
                    last_launched = ?2",
                params![trimmed_id, now],
            );
        }
    }

    /// Fetch map of match_id -> (launch_count) to weight scores
    pub fn get_launch_counts(&self) -> std::collections::HashMap<String, i32> {
        let mut map = std::collections::HashMap::new();
        if let Ok(conn) = self.read_conn.lock() {
            if let Ok(mut stmt) = conn.prepare("SELECT id, count FROM launches") {
                if let Ok(rows) = stmt.query_map([], |row| {
                    let id: String = row.get(0)?;
                    let count: i32 = row.get(1)?;
                    Ok((id, count))
                }) {
                    for r in rows.flatten() {
                        map.insert(r.0, r.1);
                    }
                }
            }
        }
        map
    }

    /// Build the index using a SEPARATE write connection so search queries
    /// are never blocked. SQLite Transaction ensures batched inserts take <200ms.
    #[allow(dead_code)]
    pub fn build_index(&self) {
        let config = crate::config::AppConfig::load();
        self.build_index_with_config(&config);
    }

    /// Skips full disk re-indexing if the database already contains files,
    /// ensuring near-instant startup and zero idle background CPU/disk usage.
    pub fn build_index_if_needed(&self, config: &crate::config::AppConfig) {
        let has_files = match Connection::open(&self.db_path) {
            Ok(conn) => {
                let res: rusqlite::Result<i64> =
                    conn.query_row("SELECT count(*) FROM files LIMIT 1", [], |r| r.get(0));
                match res {
                    Ok(count) => count > 0,
                    Err(_) => false,
                }
            }
            Err(_) => false,
        };

        if !has_files {
            self.build_index_with_config(config);
        } else {
            eprintln!("[SpotSearch] Database already contains indexed files. Skipping startup crawl for 0% idle CPU.");
        }
    }

    pub fn build_index_with_config(&self, config: &crate::config::AppConfig) {
        let mut write_conn = match Connection::open(&self.db_path) {
            Ok(c) => c,
            Err(e) => {
                eprintln!("[SpotSearch] Failed to open write connection: {}", e);
                return;
            }
        };
        let _ = write_conn.pragma_update(None, "journal_mode", "WAL");
        let _ = write_conn.pragma_update(None, "synchronous", "NORMAL");

        let home_dir = BaseDirs::new()
            .map(|b| b.home_dir().to_path_buf())
            .or_else(|| std::env::var("HOME").ok().map(PathBuf::from))
            .unwrap_or_else(std::env::temp_dir);

        let mut scan_dirs = Vec::new();
        for path_str in &config.search_paths {
            let path = PathBuf::from(path_str);
            if path.exists() {
                scan_dirs.push(path);
            }
        }

        // If no valid scan dirs configured, fall back to home dir
        if scan_dirs.is_empty() {
            scan_dirs.push(home_dir);
        }

        // Start transaction for lightning fast batched inserts
        let tx = match write_conn.transaction() {
            Ok(t) => t,
            Err(e) => {
                eprintln!("[SpotSearch] Failed to start transaction: {}", e);
                return;
            }
        };

        let _ = tx.execute("DELETE FROM files", []);

        let mut count: usize = 0;
        {
            // Prepare lowercased sets for O(1) exclusions checks
            let excluded_dirs_set: std::collections::HashSet<String> = config
                .excluded_dirs
                .iter()
                .map(|s| s.to_ascii_lowercase())
                .collect();
            let excluded_exts_set: std::collections::HashSet<String> = config
                .excluded_extensions
                .iter()
                .map(|s| s.to_ascii_lowercase())
                .collect();

            // Insert both the raw name and KRunner-style tokenized name for word-boundary matching
            let mut stmt = match tx.prepare(
                "INSERT INTO files (name, name_tokens, path, extension, modified) VALUES (?1, ?2, ?3, ?4, ?5)",
            ) {
                Ok(s) => s,
                Err(e) => {
                    eprintln!("[SpotSearch] Failed to prepare statement: {}", e);
                    return;
                }
            };

            for dir in scan_dirs {
                for entry in WalkDir::new(&dir)
                    .max_depth(config.max_depth)
                    .follow_links(false)
                    .into_iter()
                    .filter_entry(|e| {
                        let file_name = e.file_name().to_string_lossy();
                        if file_name.starts_with('.') {
                            return false;
                        }
                        let name_lower = file_name.to_ascii_lowercase();
                        !excluded_dirs_set.contains(&name_lower)
                    })
                {
                    if let Ok(entry) = entry {
                        if entry.file_type().is_file() {
                            let path = entry.path();
                            let name = path.file_name().unwrap_or_default().to_string_lossy();
                            let ext = path.extension().unwrap_or_default().to_string_lossy();
                            let ext_lower = ext.to_ascii_lowercase();

                            if excluded_exts_set.contains(&ext_lower) {
                                continue;
                            }

                            let path_str = path.to_string_lossy();
                            // Pre-tokenize filename for KRunner-style word boundary matching
                            let name_tokens = tokenize_name_krunner(&name);
                            let _ = stmt.execute(params![name, name_tokens, path_str, ext, ""]);
                            count += 1;
                        }
                    }
                }
            }
        }

        if let Err(e) = tx.commit() {
            eprintln!("[SpotSearch] Failed to commit transaction: {}", e);
        } else {
            eprintln!("[SpotSearch] Indexed {} files in transaction", count);
        }
    }

    /// Fuzzy search: query matches against FTS5 table (indexing name, name_tokens, and path),
    /// supplement with substring LIKE fallback, and rank using KRunner-style fuzzy scoring.
    #[allow(dead_code)]
    pub fn search(&self, query: &str) -> Vec<SearchResult> {
        self.search_with_scores(query)
            .into_iter()
            .map(|(r, _)| r)
            .collect()
    }

    /// Fuzzy search returning (SearchResult, score) tuples
    pub fn search_with_scores(&self, query: &str) -> Vec<(SearchResult, i32)> {
        let query = query.trim();
        if query.is_empty() {
            return Vec::new();
        }

        let mut results = Vec::new();
        let lower_query = query.to_lowercase();

        // 1. Sanitize the query terms for FTS5
        let terms: Vec<String> = lower_query
            .split_whitespace()
            .map(|s| {
                s.chars()
                    .filter(|c| c.is_alphanumeric())
                    .collect::<String>()
            })
            .filter(|s| !s.is_empty())
            .collect();

        if terms.is_empty() {
            return Vec::new();
        }

        // Keep track of added paths to prevent duplicate candidates
        let mut seen_paths = std::collections::HashSet::new();

        // Also tokenize the query like KRunner for word-boundary matching
        let query_tokens = tokenize_name_krunner(query);
        let query_token_terms: Vec<&str> = query_tokens.split_whitespace().collect();

        if let Ok(conn) = self.read_conn.lock() {
            // Construct safe FTS5 query using prefix matching.
            // Search both raw name/path and the tokenized name_tokens column.
            let fts_query = terms
                .iter()
                .map(|t| format!("{}*", t))
                .collect::<Vec<_>>()
                .join(" AND ");

            // Also build a token-based FTS query for the name_tokens column
            let token_fts_query = if !query_token_terms.is_empty() {
                let token_part = query_token_terms
                    .iter()
                    .map(|t| format!("{}*", t))
                    .collect::<Vec<_>>()
                    .join(" AND ");
                format!("name_tokens : ({})", token_part)
            } else {
                String::new()
            };

            // Combined FTS query: match in name/path OR in tokenized name
            let combined_fts = if token_fts_query.is_empty() {
                fts_query.clone()
            } else {
                format!("({}) OR ({})", fts_query, token_fts_query)
            };

            // Query FTS5 table - matching against name, name_tokens, and path columns
            if let Ok(mut stmt) = conn
                .prepare("SELECT name, path, extension FROM files WHERE files MATCH ?1 LIMIT 300")
            {
                let rows = stmt.query_map(params![combined_fts], |row| {
                    let name: String = row.get(0)?;
                    let path: String = row.get(1)?;
                    let ext: String = row.get(2)?;
                    Ok((name, path, ext))
                });

                if let Ok(rows) = rows {
                    for row in rows.flatten() {
                        let (name, path, ext) = row;
                        let score = fuzzy_score(query, &name, &path, &ext);
                        if score > 0 {
                            seen_paths.insert(path.clone());
                            results.push((
                                SearchResult {
                                    name,
                                    path: Some(path),
                                    icon_data: None,
                                    is_app: false,
                                    exec: None,
                                    subtitle: None,
                                    is_websearch: Some(false),
                                    url: None,
                                    is_terminal: Some(false),
                                    is_settings: Some(false),
                                },
                                score,
                            ));
                        }
                    }
                }
            }

            // 2. Substring LIKE & 3-consecutive-letter trigram fallback if FTS returned few results
            if results.len() < 150 {
                let like_pattern = format!("%{}%", terms.join("%"));
                if let Ok(mut stmt) = conn.prepare(
                    "SELECT name, path, extension FROM files WHERE lower(name) LIKE ?1 OR lower(path) LIKE ?1 LIMIT 200",
                ) {
                    let rows = stmt.query_map(params![like_pattern], |row| {
                        let name: String = row.get(0)?;
                        let path: String = row.get(1)?;
                        let ext: String = row.get(2)?;
                        Ok((name, path, ext))
                    });

                    if let Ok(rows) = rows {
                        for row in rows.flatten() {
                            let (name, path, ext) = row;
                            if seen_paths.contains(&path) {
                                continue;
                            }
                            let score = fuzzy_score(query, &name, &path, &ext);
                            if score > 0 {
                                seen_paths.insert(path.clone());
                                results.push((
                                    SearchResult {
                                        name,
                                        path: Some(path),
                                        icon_data: None,
                                        is_app: false,
                                        exec: None,
                                        subtitle: None,
                                        is_websearch: Some(false),
                                        url: None,
                                        is_terminal: Some(false),
                                        is_settings: Some(false),
                                    },
                                    score,
                                ));
                            }
                        }
                    }
                }

                // 3. Consecutive 3-letter sequence (3-gram) fallback search if results are still sparse
                if results.len() < 50 && lower_query.chars().count() >= 3 {
                    let chars: Vec<char> = lower_query.chars().collect();
                    for window in chars.windows(3) {
                        let tri: String = window.iter().collect();
                        let tri_pattern = format!("%{}%", tri);
                        if let Ok(mut stmt) = conn.prepare(
                            "SELECT name, path, extension FROM files WHERE lower(name) LIKE ?1 LIMIT 50",
                        ) {
                            let rows = stmt.query_map(params![tri_pattern], |row| {
                                let name: String = row.get(0)?;
                                let path: String = row.get(1)?;
                                let ext: String = row.get(2)?;
                                Ok((name, path, ext))
                            });

                            if let Ok(rows) = rows {
                                for row in rows.flatten() {
                                    let (name, path, ext) = row;
                                    if seen_paths.contains(&path) {
                                        continue;
                                    }
                                    let score = fuzzy_score(query, &name, &path, &ext);
                                    if score > 0 {
                                        seen_paths.insert(path.clone());
                                        results.push((
                                            SearchResult {
                                                name,
                                                path: Some(path),
                                                icon_data: None,
                                                is_app: false,
                                                exec: None,
                                                subtitle: None,
                                                is_websearch: Some(false),
                                                url: None,
                                                is_terminal: Some(false),
                                                is_settings: Some(false),
                                            },
                                            score,
                                        ));
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        // Sort by score descending, then alphabetically by name if scores are equal
        results.sort_by(|a, b| {
            b.1.cmp(&a.1)
                .then_with(|| a.0.name.len().cmp(&b.0.name.len()))
                .then_with(|| a.0.name.cmp(&b.0.name))
        });

        results.into_iter().take(40).collect()
    }
}

/// KRunner-style fuzzy scoring with word-boundary analysis.
///
/// Scoring tiers (matching KRunner's QueryMatch relevance model):
///   - Exact name match:           +12000  (relevance ~1.0)
///   - Name starts with query:     +6000   (relevance ~0.8)
///   - Exact word boundary match:  +5000   (relevance ~0.7)
///   - Word boundary prefix match: +3500   (relevance ~0.6)
///   - CamelCase token match:      +2500   (relevance ~0.5)
///   - Substring containment:      +1500   (relevance ~0.3)
///   - Path-only match:            /2      (relevance ~0.1-0.3)
///
/// Coverage ratio boost rewards tight matches (short name matching long query).
fn fuzzy_score(query: &str, name: &str, path: &str, ext: &str) -> i32 {
    use fuzzy_matcher::skim::SkimMatcherV2;
    use fuzzy_matcher::FuzzyMatcher;

    let matcher = SkimMatcherV2::default();
    let name_lower = name.to_lowercase();
    let query_lower = query.to_lowercase();

    let mut score = matcher.fuzzy_match(name, query).unwrap_or(0) as i32;

    // Fallback to path if name doesn't match well
    if score <= 0 {
        if let Some(path_score) = matcher.fuzzy_match(path, query) {
            score = (path_score / 2) as i32; // path matches are worth less (KRunner pattern)
        }
    } else {
        // KRunner term boundary analysis: split on non-alphanumeric separators
        let words: Vec<&str> = name_lower
            .split(|c: char| !c.is_alphanumeric())
            .filter(|w| !w.is_empty())
            .collect();

        let exact_word_match = words.iter().any(|w| *w == query_lower);
        let word_prefix_match = words.iter().any(|w| w.starts_with(&query_lower));

        // Also check camelCase-tokenized word boundaries (KRunner applications runner pattern)
        let camel_tokens = tokenize_name_krunner(name);
        let camel_words: Vec<&str> = camel_tokens.split_whitespace().collect();
        let camel_word_match = camel_words.iter().any(|w| *w == query_lower);
        let camel_prefix_match = camel_words.iter().any(|w| w.starts_with(&query_lower));

        if name_lower == query_lower {
            score += 12000;
        } else if name_lower.starts_with(&query_lower) {
            score += 6000;
        } else if exact_word_match {
            score += 5000;
        } else if word_prefix_match {
            score += 3500;
        } else if camel_word_match {
            score += 3000;
        } else if camel_prefix_match {
            score += 2500;
        }

        // KRunner query coverage ratio boost (rewarding tight matches)
        if !name_lower.is_empty() {
            let coverage_ratio = (query_lower.len() as f32) / (name_lower.len() as f32);
            score += (coverage_ratio * 1500.0) as i32;
        }

        // Slightly penalize package installers/system archives
        let ext_lower = ext.to_lowercase();
        if matches!(
            ext_lower.as_str(),
            "apk" | "deb" | "rpm" | "iso" | "appimage" | "flatpakref"
        ) {
            score -= 3000;
        }
    }

    score
}

/// Parse ~/.config/user-dirs.dirs to get the user's configured XDG directories.
#[allow(dead_code)]
fn parse_xdg_user_dirs(home: &std::path::Path) -> Vec<std::path::PathBuf> {
    let xdg_file = home.join(".config/user-dirs.dirs");
    let mut dirs = Vec::new();

    if let Ok(content) = fs::read_to_string(&xdg_file) {
        for line in content.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if let Some((_key, value)) = line.split_once('=') {
                let value = value.trim().trim_matches('"');
                let resolved = value.replace("$HOME", &home.to_string_lossy());
                let path = std::path::PathBuf::from(&resolved);
                if !dirs.contains(&path) {
                    dirs.push(path);
                }
            }
        }
    }

    if dirs.is_empty() {
        let defaults = [
            "Documents",
            "Downloads",
            "Desktop",
            "Pictures",
            "Videos",
            "Music",
        ];
        for d in &defaults {
            dirs.push(home.join(d));
        }
    }

    dirs
}
