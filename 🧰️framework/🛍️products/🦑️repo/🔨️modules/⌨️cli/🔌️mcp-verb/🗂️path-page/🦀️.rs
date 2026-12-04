//! 🗂️ Repository filesystem inventory pages for the MCP resource surface.

use super::{Context, FsRepoContext, HandlerError, RepoRepository, ResourceContent};
use semio_framework_repo_mcp::{path_page::{invalid, PathItem, PathPage}, Progress};
use std::fs;
use std::path::Path;

fn scoped_directory(root: &Path, directory: &str) -> bool {
    let mut scoped = root.to_path_buf();
    for component in directory.split('/').filter(|part| !part.is_empty()) {
        scoped.push(component);
        if !fs::symlink_metadata(&scoped).is_ok_and(|metadata| metadata.is_dir() && !metadata.is_symlink()) { return false; }
    }
    scoped.canonicalize().is_ok_and(|physical| physical.starts_with(root))
}

pub(super) fn inventory_item(repository: &FsRepoContext, path: &str, folders: bool) -> PathItem {
    if folders {
        let folder = repository.listed_folder(path);
        PathItem { id: folder.id, path: folder.path, name: folder.name, kind: folder.kind.as_str().into(), extension: None }
    } else {
        let file = repository.listed_file(path);
        PathItem { id: file.id, path: file.path, name: file.name, kind: file.kind.as_str().into(), extension: Some(file.extension) }
    }
}

impl RepoRepository {
    pub(super) fn page_root(&self) -> Result<(std::path::PathBuf, String), HandlerError> {
        let root = self.root.canonicalize().map_err(|_| invalid("repository root unavailable"))?;
        let root_id = root.to_string_lossy().replace('\\', "/");
        let root_id = root_id.strip_prefix("//?/UNC/").map(|name| format!("//{name}"))
            .unwrap_or_else(|| root_id.strip_prefix("//?/").unwrap_or(&root_id).to_owned());
        Ok((root, root_id))
    }

    pub(super) fn path_page(&self, context: &Context, uri: &str, budget: usize, progress: &Progress<'_>) -> Result<ResourceContent, HandlerError> {
        let (root, root_id) = self.page_root()?;
        let page = PathPage::parse(uri, &root_id)?;
        if !scoped_directory(&root, &page.directory) { return Err(invalid("invalid directory")); }
        let progress_error = |_| HandlerError::tool("path inventory progress failed");
        progress.report(context, 0.0, None, "Scanning repository paths").map_err(progress_error)?;
        let repository = self.context();
        let mut scanned = 0u64;
        let mut progress_failed = false;
        let mut check = || {
            if context.is_cancelled() { return false; }
            scanned += 1;
            if scanned % 256 == 0 && progress.report(context, scanned as f64, None, "Scanning repository paths").is_err() {
                progress_failed = true;
                return false;
            }
            true
        };
        let folders = page.collection == "folders";
        let mut items = Vec::with_capacity(page.limit + 1);
        let mut collect = |path: &str| {
            let item_path = root.join(path);
            if !page.admits_path(path) || !item_path.canonicalize().is_ok_and(|physical| physical.starts_with(&root)) { return true; }
            items.push(inventory_item(&repository, path, folders));
            items.len() <= page.limit
        };
        if folders {
            repository.codebase().visit_scope_folders_after(&page.directory, &page.after, &mut check, &mut collect);
        } else {
            repository.codebase().visit_scope_files_after(&page.directory, &page.after, &mut check, &mut collect);
        }
        if progress_failed || context.is_cancelled() { return Err(HandlerError::tool("path inventory interrupted")); }
        let text = page.render(items, budget)?;
        progress.report(context, scanned as f64 + 1.0, None, "Path page ready").map_err(progress_error)?;
        Ok(ResourceContent { uri: uri.into(), mime_type: "application/json".into(), text, blob: String::new() })
    }
}
