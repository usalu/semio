//! 📋 Bounded delivery of the fixed path inventory resources.

use super::{path_page, Context, HandlerError, RepoRepository, ResourceContent};
use semio_framework_repo_mcp::{Progress, CODE_PAYLOAD_TOO_LARGE};
use std::time::{Duration, Instant};

impl RepoRepository {
    pub(super) fn path_collection(&self, context: &Context, uri: &str, budget: usize, progress: &Progress<'_>) -> Result<ResourceContent, HandlerError> {
        let repository = self.context();
        let folders = uri == "repo://folders";
        let collection = if folders { "folders" } else { "files" };
        let prefix = format!("{{\"repo\":{{\"{collection}\":[");
        let mut bytes = prefix.len() + 3;
        let mut rows = Vec::new();
        let mut walked = 0u64;
        let mut last = Instant::now();
        let mut check = || {
            walked += 1;
            if context.is_cancelled() { return false; }
            if walked % 128 == 0 && last.elapsed() >= Duration::from_millis(250) {
                last = Instant::now();
                return progress.report(context, walked as f64, None, "Reading repository paths / Repository-Pfade werden gelesen").is_ok();
            }
            true
        };
        let mut collect = |path: &str| {
            let item = path_page::inventory_item(&repository, path, folders);
            let mut row = Vec::new();
            if item.write_json(&mut row).is_err() { return false; }
            bytes = bytes.saturating_add(usize::from(!rows.is_empty()) + row.len() + row.iter().filter(|byte| matches!(byte, b'"' | b'\\')).count());
            if bytes > budget { return false; }
            rows.push((path.to_owned(), row));
            true
        };
        let inventory = repository.codebase();
        let complete = if folders {
            inventory.visit_scope_folders_after("", "", &mut check, &mut collect)
        } else {
            inventory.visit_scope_files_after("", "", &mut check, &mut collect)
        };
        if bytes > budget {
            return Err(HandlerError { code: CODE_PAYLOAD_TOO_LARGE, message: format!("Read {uri}/page for a bounded path listing."), data: None });
        }
        if !complete { return Err(HandlerError::tool("Path inventory interrupted / Pfadliste unterbrochen")); }
        rows.sort_unstable_by(|a, b| a.0.cmp(&b.0));
        let mut text = prefix.into_bytes();
        for (index, (_, row)) in rows.into_iter().enumerate() {
            if index != 0 { text.push(b','); }
            text.extend(row);
        }
        text.extend(b"]}}");
        Ok(ResourceContent { uri: uri.into(), mime_type: "application/json".into(), text: String::from_utf8(text).expect("JSON text"), blob: String::new() })
    }
}
