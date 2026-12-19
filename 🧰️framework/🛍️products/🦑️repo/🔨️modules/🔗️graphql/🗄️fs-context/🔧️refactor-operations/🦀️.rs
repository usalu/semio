//! 🔧️ Refactor operations of the production context: the move, integrate, extract and rename refactors, the cached breaches and the autofix. See [`super`].

use super::*;
use semio_framework_filesystem_workspace::{Error, Workspace};
use std::sync::atomic::{AtomicBool, Ordering};

//#region 🗄️FsRepoContext
impl FsRepoContext {
    /// 📑️ Renames a section of one file and reports the plan lines.
    pub fn move_section(&self, file: &str, old_name: &str, new_name: &str) -> Result<Vec<String>, ContextError> {
        let workspace = self.workspace(&[file], &[]);
        self.apply(&workspace, semio_framework_repo_move::plan_section_move(&workspace, file, old_name, new_name))
    }

    /// 🧩️ Integrates a whole file into a named section of another file.
    pub fn integrate_file(&self, source: &str, target_section: &str, target_file: &str, target_parent: &str) -> Result<Vec<String>, ContextError> {
        let workspace = self.workspace(&[source, target_file], &[]);
        self.apply(&workspace, semio_framework_repo_move::plan_integrate(&workspace, source, target_section, target_file, target_parent))
    }

    /// 🧲️ Extracts one section of a file into a file of its own.
    pub fn extract_section(&self, source_file: &str, source_section: &str, target_file: &str) -> Result<Vec<String>, ContextError> {
        let workspace = self.workspace(&[source_file, target_file], &[]);
        self.apply(&workspace, semio_framework_repo_move::plan_extract(&workspace, source_file, source_section, target_file))
    }

    /// 🔤️ Rewrites every casing of one token across the contents and names below a scope.
    pub fn rename_token(&self, old_token: &str, new_token: &str, scope: &str) -> Result<Vec<String>, ContextError> {
        let workspace = self.workspace(&[], &[if scope.is_empty() { "." } else { scope }]);
        self.apply(&workspace, semio_framework_repo_move::plan_rename(&workspace, old_token, new_token, scope))
    }

    /// 📂️ Reads cached breaches in document order, retaining the selected scope.
    pub(super) fn cached_breachs(&self, scope: &AnalyzeScope) -> Result<Vec<Breach>, ContextError> {
        let directory = semio_framework_repo_workspace::repo_meta_path_for_root(&self.root, "⚡️cache/breaches");
        let entries = match std::fs::read_dir(&directory) {
            Ok(entries) => entries,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(error) => return Err(ContextError::new(error.to_string())),
        };
        let mut names = Vec::new();
        for entry in entries {
            let entry = entry.map_err(|error| ContextError::new(error.to_string()))?;
            if entry.path().extension().is_some_and(|extension| extension == "json")
                && entry.file_type().map_err(|error| ContextError::new(error.to_string()))?.is_file() {
                names.push(entry.path());
            }
        }
        names.sort();
        let mut matches = Vec::new();
        for path in names {
            if !self.may_read() { return Err(ContextError::new("request cancelled")); }
            let document = std::fs::read_to_string(&path).map_err(|error| ContextError::new(format!("{}: {error}", path.display())))?;
            let envelope = semio_framework_repo_statutes::parse_breach_cache(&document)
                .map_err(|error| ContextError::new(format!("{}: {error}", path.display())))?;
            matches.extend(envelope.breachs.into_iter().filter(|breach| scope.matches(breach)));
        }
        Ok(matches)
    }

    /// 🩹️ Applies every autofix to the files of one scope and reports how many breaches it cleared.
    pub fn autofix(&self, scope: Option<&str>) -> Result<FixResult, ContextError> {
        let scope = AnalyzeScope::parse(scope.unwrap_or("compose"));
        let files = self.codebase.scope_to_files(&match &scope {
            AnalyzeScope::Repo => CodebaseScope::Repo,
            AnalyzeScope::Technology(name) => CodebaseScope::Technology(name.clone()),
            AnalyzeScope::Folder(path) => CodebaseScope::Folder(path.clone()),
            AnalyzeScope::File(path) | AnalyzeScope::Section(path) | AnalyzeScope::Definition(path) => CodebaseScope::File(path.clone()),
        });
        let failure = |error: Error| match &error.recovery_path {
            Some(path) => ContextError::new(format!("{error} ({path})")),
            None => ContextError::new(error.to_string()),
        };
        let workspace = Workspace::new(&self.root).map_err(failure)?;
        let cancel = AtomicBool::new(!self.may_read());
        let mut observe = |_| cancel.store(!self.may_read(), Ordering::Release);
        let mut before = 0;
        let mut fixed_sources = Vec::with_capacity(files.len());
        let mut changes = Vec::new();
        for path in files {
            let document = workspace.load(&path, &cancel, &mut observe).map_err(failure)?;
            let source = SourceFile { path, content: document.text };
            let fixed = semio_framework_repo_statutes::autofix(&source);
            if fixed.content != source.content {
                changes.push((fixed_sources.len(), document.revision));
            }
            let original = SourceSet::new(vec![source]);
            before += semio_framework_repo_statutes::filter_ignored(semio_framework_repo_statutes::analyze(&original), &original).len();
            fixed_sources.push(SourceFile { path: fixed.path, content: fixed.content });
        }
        for (index, revision) in changes {
            let source = &fixed_sources[index];
            cancel.store(!self.may_read(), Ordering::Release);
            workspace.save(&source.path, &revision, &source.content, &cancel, &mut observe).map_err(failure)?;
        }
        let set = SourceSet::new(fixed_sources);
        let after = semio_framework_repo_statutes::filter_ignored(semio_framework_repo_statutes::analyze(&set), &set);
        Ok(FixResult { fixed: before.saturating_sub(after.len()) as i64, remaining: after.len() as i64, breachs: Some(after) })
    }
}
//#endregion 🗄️FsRepoContext
