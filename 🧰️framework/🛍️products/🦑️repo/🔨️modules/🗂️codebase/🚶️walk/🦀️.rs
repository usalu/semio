//! 🚶️ Walk of the codebase: the lexical subtree walk, the extension glob and the scope to file resolution. See [`super`].

use super::*;

#[path = "📋️inventory/🦀️.rs"]
mod inventory;

const SOURCE_EXTENSIONS: &[&str] = &["ts", "tsx", "py", "cs", "go", "rs"];

//#region 🗂️Codebase
//#region 🚶️Walk
impl Codebase {
    /// 🔌️ Walks a subtree in Go's lexical `WalkDir` order and returns every relative path whose
    /// extension is allowed and which no ignore pattern excludes.
    pub fn glob_by_extension(&self, pattern_base: &str, extensions: &[&str], ignore_patterns: &[String], respect_gitignore: bool) -> Vec<String> {
        let base = if pattern_base == "**/*" { String::new() } else { pattern_base.trim_end_matches("/**/*").to_string() };
        let mut patterns = ignore_patterns.to_vec();
        if respect_gitignore { patterns.extend(self.gitignore_patterns()); }
        let extensions = extensions.iter().map(|value| value.to_lowercase()).collect();
        let walk = inventory::Walk { codebase: self, rules: &inventory::Rules::compile(&patterns), extensions: &extensions, considered: false, folders: false, after: Path::new("") };
        let mut files = Vec::new();
        walk.scoped(&base, &mut || true, &mut |path| { files.push(path.to_owned()); true });
        files
    }

    /// 🔎️ Selects bundle roots by the kinds of physical files under them.
    pub fn bundles_with_file_kinds(&self, bundles: &[Bundle], include: &[String], exclude: &[String]) -> BTreeSet<String> {
        let rules = inventory::Rules::compile(&self.gitignore_patterns());
        let extensions = BTreeSet::new();
        let walk = inventory::Walk { codebase: self, rules: &rules, extensions: &extensions, considered: false, folders: false, after: Path::new("") };
        let mut roots = BTreeSet::new();
        for bundle in bundles {
            let mut included = include.is_empty();
            let mut excluded = false;
            walk.scoped(&bundle.root, &mut || true, &mut |path| {
                let kind = semio_framework_repo_model::derive_file_kind(semio_framework_repo_identity::base_of(path).as_str());
                included |= include.iter().any(|name| name == kind.as_str());
                excluded = exclude.iter().any(|name| name == kind.as_str());
                !excluded && (!included || !exclude.is_empty())
            });
            if included && !excluded { roots.insert(bundle.root.clone()); }
        }
        roots
    }

    fn visit_inventory(&self, directories: &[&str], extensions: &[&str], after: &str, folders: bool, check: &mut impl FnMut() -> bool, visit: &mut impl FnMut(usize, &str) -> bool) -> bool {
        let extensions = extensions.iter().map(|value| value.trim_start_matches('.').to_ascii_lowercase()).collect();
        let mut patterns = self.gitignore_patterns();
        patterns.extend(["**/node_modules/**".to_owned(), "**/.venv/**".to_owned()]);
        let rules = inventory::Rules::compile(&patterns);
        let walk = inventory::Walk { codebase: self, rules: &rules, extensions: &extensions, considered: true, folders, after: Path::new(after) };
        directories.iter().enumerate().all(|(index, directory)| walk.scoped(directory, check, &mut |path| visit(index, path)))
    }

    /// 📚 Visits selected file extensions across bundle roots using one compiled inventory, reporting the owning root index.
    pub fn visit_bundle_files(&self, directories: &[&str], extensions: &[&str], check: &mut impl FnMut() -> bool, visit: &mut impl FnMut(usize, &str) -> bool) -> bool {
        self.visit_inventory(directories, extensions, "", false, check, visit)
    }

    /// 📄 Visits considered files in component order after an exclusive repository-relative cursor.
    pub fn visit_scope_files_after(&self, directory: &str, after: &str, check: &mut impl FnMut() -> bool, visit: &mut impl FnMut(&str) -> bool) -> bool {
        self.visit_inventory(&[directory], SOURCE_EXTENSIONS, after, false, check, &mut |_, path| visit(path))
    }

    /// 📂 Visits directories with direct considered source files in component order.
    pub fn visit_scope_folders_after(&self, directory: &str, after: &str, check: &mut impl FnMut() -> bool, visit: &mut impl FnMut(&str) -> bool) -> bool {
        self.visit_inventory(&[directory], SOURCE_EXTENSIONS, after, true, check, &mut |_, path| visit(path))
    }

    /// 🔎️ Resolves a scope to the source files it covers.
    pub fn scope_to_files(&self, scope: &Scope) -> Vec<String> {

        let ignore_patterns = vec!["**/node_modules/**".to_string(), "**/.venv/**".to_string()];
        let files = match scope {
            Scope::Repo => self.glob_by_extension("**/*", SOURCE_EXTENSIONS, &ignore_patterns, true),
            Scope::Technology(name) => self
                .bundles()
                .into_iter()
                .find(|bundle| &bundle.name == name)
                .map(|bundle| self.glob_by_extension(&format!("{}/**/*", bundle.root), SOURCE_EXTENSIONS, &ignore_patterns, true))
                .unwrap_or_default(),
            Scope::Folder(path) if !path.is_empty() => self.glob_by_extension(&format!("{}/**/*", path.trim_end_matches('/')), SOURCE_EXTENSIONS, &ignore_patterns, true),
            Scope::Folder(_) => Vec::new(),
            Scope::File(path) => {
                if path.is_empty() {
                    Vec::new()
                } else {
                    vec![path.clone()]
                }
            }
        };
        self.filter_considered_files(&files)
    }
}
//#endregion 🚶️Walk
//#endregion 🗂️Codebase
