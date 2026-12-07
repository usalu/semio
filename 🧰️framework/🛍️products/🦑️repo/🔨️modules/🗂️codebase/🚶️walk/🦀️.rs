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
        let mut files = Vec::new();
        self.visit_glob_by_extension(pattern_base, extensions, ignore_patterns, respect_gitignore, &mut || true, &mut |path| {
            files.push(path.to_owned());
            true
        });
        files
    }

    fn visit_glob_by_extension(&self, pattern_base: &str, extensions: &[&str], ignore_patterns: &[String], respect_gitignore: bool,
        check: &mut impl FnMut() -> bool, visit: &mut impl FnMut(&str) -> bool) -> bool {
        let base = if pattern_base == "**/*" { String::new() } else { pattern_base.trim_end_matches("/**/*").to_string() };
        let visibility = if respect_gitignore { inventory::Visibility::GitIgnore } else { inventory::Visibility::All };
        let extensions = extensions.iter().map(|value| value.to_lowercase()).collect();
        let walk = inventory::Walk { codebase: self, rules: &inventory::Rules::compile(ignore_patterns), extensions: &extensions, visibility, files: true, folders: false, after: Path::new(""), folder_epoch: None };
        walk.scoped(&base, check, visit)
    }

    /// 📄️ Visits the whole codebase's considered files in the original codebase walk order.
    pub fn visit_considered_source_files(&self, check: &mut impl FnMut() -> bool, visit: &mut impl FnMut(&str) -> bool) -> bool {
        self.visit_scope_files_after("", "", check, visit)
    }

    /// 🔎️ Selects bundle roots by the kinds of physical files under them.
    pub fn bundles_with_file_kinds(&self, bundles: &[Bundle], include: &[String], exclude: &[String]) -> BTreeSet<String> {
        let rules = Self::inventory_rules();
        let extensions = BTreeSet::new();
        let walk = inventory::Walk { codebase: self, rules: &rules, extensions: &extensions, visibility: inventory::Visibility::GitIgnore, files: true, folders: false, after: Path::new(""), folder_epoch: None };
        let mut roots = BTreeSet::new();
        for bundle in bundles {
            let mut included = include.is_empty();
            let mut excluded = false;
            walk.scoped(&bundle.root, &mut || true, &mut |path| {
                let kind = semio_framework_repo_model::derive_file_kind(semio_framework_repo_identity::base_of(path));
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
        let rules = Self::inventory_rules();
        let walk = inventory::Walk { codebase: self, rules: &rules, extensions: &extensions, visibility: inventory::Visibility::Considered, files: !folders, folders, after: Path::new(after), folder_epoch: None };
        directories.iter().enumerate().all(|(index, directory)| walk.scoped(directory, check, &mut |path| visit(index, path)))
    }

    fn inventory_rules() -> inventory::Rules {
        inventory::Rules::compile(&["**/node_modules/**".to_owned(), "**/.venv/**".to_owned()])
    }

    /// 🌳️ Visits considered files and their direct folders in one exact subtree or file scope.
    pub fn visit_tree_paths(&self, scope: &str, include_files: bool, check: &mut impl FnMut() -> bool, visit: &mut impl FnMut(&str, bool) -> bool) -> bool {
        if !check() { return false; }
        let rules = Self::inventory_rules();
        let extensions = SOURCE_EXTENSIONS.iter().map(|value| (*value).to_owned()).collect();
        inventory::Walk { codebase: self, rules: &rules, extensions: &extensions, visibility: inventory::Visibility::Considered, files: include_files, folders: true,
            after: Path::new(""), folder_epoch: Some(self.folder_memo_epoch()) }.tree_scope(scope, check, visit)
    }

    /// 🧺️ Visits the whole tree in unspecified order through bounded physical inventory workers.
    pub fn visit_whole_tree_paths(&self, include_files: bool, check: &mut impl FnMut() -> bool, visit: &mut impl FnMut(&str, bool) -> bool) -> bool {
        if !check() { return false; }
        let rules = Self::inventory_rules();
        let extensions = SOURCE_EXTENSIONS.iter().map(|value| (*value).to_owned()).collect();
        inventory::Walk { codebase: self, rules: &rules, extensions: &extensions, visibility: inventory::Visibility::Considered, files: include_files, folders: true,
            after: Path::new(""), folder_epoch: Some(self.folder_memo_epoch()) }.whole_tree(check, visit)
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
