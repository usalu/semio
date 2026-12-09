//! 🛤️ Path rules of the commit metrics: which tracked paths count and in which language bucket.

pub const MAX_METRICS_FILE_BYTES: u64 = 8 * 1024 * 1024;

const LOCK_FILES: [&str; 7] = ["package-lock.json", "yarn.lock", "pnpm-lock.yaml", "go.sum", "uv.lock", "cargo.lock", "bun.lockb"];
const LICENSE_BASENAMES: [&str; 9] = ["LICENSE", "LICENSE.md", "LICENSE.txt", "COPYING", "COPYING.md", "NOTICE", "NOTICE.md", "UNLICENSE", "UNLICENSE.md"];
const EXCLUDED_DIRS: [&str; 14] = [".\u{1F9EC}semio", "node_modules", "dist", "build", "target", ".git", ".nx", "coverage", ".cache", ".turbo", ".next", "out", "vendor", "third_party"];

const LANGUAGE_EMOJI: &[(&str, &str)] = &[
    ("TypeScript", "🟦\u{FE0F}"),
    ("JavaScript", "🟨\u{FE0F}"),
    ("Go", "🔵\u{FE0F}"),
    ("C#", "🟣\u{FE0F}"),
    ("Python", "🐍\u{FE0F}"),
    ("Rust", "🦀\u{FE0F}"),
    ("Shell", "🐚\u{FE0F}"),
    ("Dockerfile", "🐳\u{FE0F}"),
    ("Makefile", "🔧\u{FE0F}"),
    ("CSS", "🎨\u{FE0F}"),
    ("SQL", "🛢\u{FE0F}"),
    ("HTML", "🌐\u{FE0F}"),
    ("Markdown", "📝\u{FE0F}"),
    ("TeX", "📐\u{FE0F}"),
    ("JSON", "🧾\u{FE0F}"),
    ("YAML", "📋\u{FE0F}"),
    ("TOML", "⚙\u{FE0F}"),
    ("XML", "📄\u{FE0F}"),
    ("CSV", "📑\u{FE0F}"),
    ("Bourne Shell", "🐚\u{FE0F}"),
    ("Bourne Again Shell", "🐚\u{FE0F}"),
    ("PowerShell", "💠\u{FE0F}"),
    ("Docker", "🐳\u{FE0F}"),
    ("Brainfuck", "📎\u{FE0F}"),
];

/// 🧭️ Normalizes separators and a leading `./`.
pub fn normalize_repo_path(path: &str) -> String {
    let slashed = path.replace('\\', "/");
    slashed.strip_prefix("./").map_or(slashed.clone(), str::to_owned)
}

fn basename(rel: &str) -> &str {
    rel.rsplit('/').next().unwrap_or(rel)
}

/// 🗂️ Whether a path is excluded from uloc and metrics: dot paths, license templates, vendor directories and lockfiles.
pub fn should_skip_path(rel_path: &str) -> bool {
    let rel = normalize_repo_path(rel_path);
    if rel.is_empty() || rel.starts_with(".\u{1F9EC}semio") || rel.split('/').any(|segment| !segment.is_empty() && segment != "." && segment != ".." && segment.starts_with('.')) {
        return true;
    }
    let base = basename(&rel);
    if LICENSE_BASENAMES.contains(&base) || base.starts_with("LICENSE.") || LOCK_FILES.contains(&base) || base.ends_with(".generated.go") || base.ends_with(".pb.go") {
        return true;
    }
    EXCLUDED_DIRS.iter().chain(["Carthage"].iter()).any(|dir| rel == *dir || rel.strip_prefix(dir).is_some_and(|rest| rest.starts_with('/')))
}

fn extension(rel: &str) -> String {
    rel.rfind('.').map_or_else(|| rel.to_lowercase(), |index| rel[index..].to_lowercase())
}

/// 🏷️ Maps a repo path to its metrics language bucket, empty when it has none.
pub fn classify_path(path: &str) -> &'static str {
    let rel = normalize_repo_path(path);
    let base = basename(&rel).to_lowercase();
    if base == "dockerfile" || base.starts_with("dockerfile.") {
        return "Dockerfile";
    }
    if base == "makefile" || base == "justfile" {
        return "Makefile";
    }
    match extension(&rel).as_str() {
        ".ts" | ".tsx" | ".cts" | ".mts" | ".mtsx" => "TypeScript",
        ".js" | ".mjs" | ".cjs" => "JavaScript",
        ".go" => "Go",
        ".cs" => "C#",
        ".py" => "Python",
        ".rs" => "Rust",
        ".sh" | ".bash" | ".zsh" => "Shell",
        ".ps1" => "PowerShell",
        ".css" | ".scss" | ".sass" => "CSS",
        ".sql" => "SQL",
        ".html" | ".htm" | ".xhtml" => "HTML",
        ".md" | ".markdown" | ".mdown" | ".mkd" | ".mdx" | ".mdc" | ".svx" => "Markdown",
        ".tex" | ".sty" | ".cls" | ".ltx" | ".bib" => "TeX",
        ".json" | ".jsonc" => "JSON",
        ".yaml" | ".yml" => "YAML",
        ".toml" => "TOML",
        ".csv" => "CSV",
        ".xml" => "XML",
        _ => "",
    }
}

/// 🎨️ The emoji of a metrics language row.
pub fn language_emoji(lang: &str) -> &'static str {
    LANGUAGE_EMOJI.iter().find(|(name, _)| *name == lang).map_or("📎\u{FE0F}", |(_, emoji)| emoji)
}
