use semio_framework_test_fixtures::fixture_path;
use std::path::{Path, PathBuf};

/// 🚫 Forbidden evaluate-path gaming tokens (fingerprint / score folds).
const GAMING_TOKENS: &[&str] = &["field_fingerprint", "id_score", "tag_fp", "en1999.en1990.psi"];

/// 🗂️ Walk artifact rust sources under evaluate paths (schema + inferences), skipping tests.
fn walk_evaluate_rs(root: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(root) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if path.is_dir() {
            if name.contains("tests") || name == "target" || name.starts_with('.') {
                continue;
            }
            walk_evaluate_rs(&path, out);
            continue;
        }
        if !name.ends_with(".rs") {
            continue;
        }
        let normalized = path.to_string_lossy().replace('\\', "/");
        let on_evaluate_path = normalized.contains("/🧬️schema/") || normalized.contains("/inferences/") || normalized.contains("evaluate");
        if on_evaluate_path {
            out.push(path);
        }
    }
}

/// 🧪 True when `.len().max(1)` sits on a quantity / assessor line (check quantity gaming).
fn len_max_one_is_check_quantity(line: &str) -> bool {
    if !line.contains(".len().max(1)") {
        return false;
    }
    line.contains("Quantity::")
        || line.contains(".minimum(")
        || line.contains(".maximum(")
        || line.contains("computed")
        || line.contains("limit")
        || line.contains("utilization")
}

/// 🔬 Field folded through `1e-9 *` (divide-guard `.max(1e-9)` alone is allowed).
fn has_field_epsilon_fold(line: &str) -> bool {
    let trimmed = line.trim();
    if trimmed.contains(".max(1e-9)") && !trimmed.contains("1e-9 *") && !trimmed.contains("1e-9*") {
        return false;
    }
    trimmed.contains("1e-9 *") || trimmed.contains("1e-9*")
}

/// 🛡️ Source-scan: reject fingerprint / score / epsilon-fold / len-as-quantity gaming in evaluate paths.
fn scan_evaluate_gaming() -> Vec<String> {
    let artifacts = fixture_path!("../../../../../../../✏️s/🔌️plugins/📕️norm/🗿️artifacts");
    let mut files = Vec::new();
    for family in OWNED_FAMILY_DIRS {
        walk_evaluate_rs(&artifacts.join(family), &mut files);
    }
    let mut hits = Vec::new();
    for path in files {
        let Ok(text) = std::fs::read_to_string(&path) else {
            continue;
        };
        let display = path.to_string_lossy().replace('\\', "/");
        for (line_no, line) in text.lines().enumerate() {
            let line_no = line_no + 1;
            for token in GAMING_TOKENS {
                if line.contains(token) {
                    hits.push(format!("{display}:{line_no}: token `{token}`"));
                }
            }
            if has_field_epsilon_fold(line) {
                hits.push(format!("{display}:{line_no}: field fold `1e-9 *`"));
            }
            if len_max_one_is_check_quantity(line) {
                hits.push(format!("{display}:{line_no}: `.len().max(1)` used as check quantity"));
            }
        }
    }
    hits
}

#[test]
fn evaluate_paths_hold_no_gaming() {
    let hits = scan_evaluate_gaming();
    assert!(hits.is_empty(), "evaluate-path gaming source-scan failed ({} hits):\n{}", hits.len(), hits.join("\n"));
}
