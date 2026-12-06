//! 🚫️ Ignore rules of the codebase: the compiled gitignore, the repo exclusion and the filtering of considered files. See [`super`].

use super::*;
use std::borrow::Cow;

//#region 🗂️Codebase
//#region 🙈️Ignore
impl Codebase {
    /// 🐙️ The compiled root `.gitignore`, decoded once.
    pub(super) fn compiled_gitignore(&self) -> Option<&semio_framework_repo_workspace::GitIgnore> {
        self.gitignore.get_or_init(|| semio_framework_repo_workspace::GitIgnore::compile_file(&self.root_dir.join(".gitignore")).ok()).as_ref()
    }

    /// 📝️ The non-comment patterns of the root `.gitignore`, in file order.
    pub fn gitignore_patterns(&self) -> Vec<String> {
        let Some(content) = self.read_text(".gitignore") else { return Vec::new() };
        content.split('\n').map(str::trim).filter(|line| !line.is_empty() && !line.starts_with('#')).map(str::to_string).collect()
    }

    /// 🛤️ Normalises any path to a repository-relative slash path.
    pub fn normalize_repo_path(&self, path: &str) -> String {
        self.relative_path(path).into_owned()
    }

    fn relative_path<'a>(&self, path: &'a str) -> Cow<'a, str> {
        fn strip<'a>(path: &'a str, root: &str) -> &'a str {
            let path = path.trim_start_matches("./");
            let path = path.strip_prefix(root).unwrap_or(path);
            path.strip_prefix("./").unwrap_or(path)
        }
        if path.contains('\\') {
            Cow::Owned(strip(&path.replace('\\', "/"), &self.root_prefix).to_owned())
        } else {
            Cow::Borrowed(strip(path, &self.root_prefix))
        }
    }

    /// 🦑️ Reports whether a path is structurally outside every codebase projection.
    pub fn is_repo_excluded_path(&self, path: &str) -> bool {
        let normalized = self.relative_path(path);
        if normalized.is_empty() {
            return false;
        }
        if normalized.split('/').next() == Some(".🧬semio") || semio_framework_repo_workspace::is_opaque_source_path(&normalized) {
            return true;
        }
        if normalized == "assets/repo" || normalized.starts_with("assets/repo/") || normalized.contains("/asset/repo/") {
            return true;
        }
        for segment in ["/dist/", "/build/", "/target/", "/__pycache__/", "/.next/", "/coverage/"] {
            if normalized.contains(segment) {
                return true;
            }
        }
        if base_of(&normalized).ends_with(".Designer.cs") {
            return true;
        }
        normalized.contains("/codegen/")
    }

    /// 🙈️ Reports whether a path is ignored by the repository's own ignore rules.
    pub fn is_gitignored(&self, path: &str) -> bool {
        if base_of(path) == "LICENSE.md" {
            return true;
        }
        let relative = self.relative_path(path);
        if relative.is_empty() {
            return false;
        }
        self.compiled_gitignore().is_some_and(|ignore| ignore.matches_path(&relative))
    }

    /// 🧹️ Drops every structurally excluded and ignored path, preserving order.
    pub fn filter_considered_files(&self, files: &[String]) -> Vec<String> {
        files.iter().filter(|file| !self.is_repo_excluded_path(file) && !self.is_gitignored(file)).cloned().collect()
    }
}
//#endregion 🙈️Ignore
//#endregion 🗂️Codebase
