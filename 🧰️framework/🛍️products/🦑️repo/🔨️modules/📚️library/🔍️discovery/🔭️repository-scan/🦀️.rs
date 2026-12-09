//! 🔭️ The repository package scan: one walk answering which `📦️packages/<lang>` manifests declare a semio role marker and which package
//! boundary problems the packages, languages and directories carry. A package lives at `<owner>/📦️packages/<lang>/<manifest>`; an owner under
//! `🎯️targets/<target>` contributes the registered target. The problems are the diagnostics half of the TypeScript `scanRepo`.
//! @see 🔭️repository-scan/🟦️.ts

use crate::collation::byte_cmp;
use crate::directory_kinds::{Context, DirectoryKinds};
use crate::file_kinds::FileKinds;
use crate::owner_markers::{fallback_package_id, is_discovery_skip_directory, parse_semio_marker};
use crate::package_admission::{declared_entry_directories, package_contract_tree_patterns, package_directory_admitted, package_implementation_admitted, DirectoryAdmission, ImplementationAdmission};
use crate::package_source::{classify_package_source, classify_package_source_disposition, Decision, Disposition, Grammar, Role};
use crate::path_matching::{fixed_contract_filename, PathMatcher};
use crate::source_access::{list_entries, Entry};
use crate::taxonomy::Taxonomy;
use crate::visibility::Visibility;
use crate::Stop;
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

/// 📦️ One marked package.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiscoveredPackage {
    pub owner_rel: String,
    pub lang: String,
    pub target: Option<String>,
    pub package_rel: String,
    pub manifest_path: String,
    pub role: String,
    pub id: String,
    pub area: String,
}

/// 🚨️ One package boundary diagnostic: its kind, repository-relative path and message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem { pub kind: String, pub path: String, pub message: String }

/// 🗺️ The result of one repository scan.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Scanned { pub packages: Vec<DiscoveredPackage>, pub problems: Vec<Problem> }

struct Rule {
    grammar: Grammar,
    fixed_names: HashMap<String, Vec<String>>,
    entry_names: HashMap<String, Vec<String>>,
    allowed_kinds: HashSet<String>,
    allowed_directories: HashSet<String>,
    admission: Option<ImplementationAdmission>,
    directory_admissions: Vec<DirectoryAdmission>,
    fixed_contract_ids: Vec<String>,
}

struct Scan<'a> {
    root: &'a Path,
    taxonomy: &'a Taxonomy,
    cancelled: &'a dyn Fn() -> bool,
    progress: &'a dyn Fn(usize),
    visited: usize,
    forbidden: Vec<&'a str>,
    visibility: Visibility,
    file_kinds: FileKinds,
    directory_kinds: DirectoryKinds,
    matcher: PathMatcher,
    ignored_patterns: Vec<String>,
    owners: Vec<(String, Vec<DiscoveredPackage>)>,
    problems: Vec<Problem>,
    unit_memo: HashMap<PathBuf, bool>,
}

fn strings(value: &Value) -> Vec<String> { value.as_array().into_iter().flatten().filter_map(|item| item.as_str().map(str::to_owned)).collect() }

fn slashed(path: &Path) -> String { path.to_string_lossy().replace('\\', "/") }

fn relative_to(base: &Path, path: &Path) -> String { slashed(path.strip_prefix(base).unwrap_or(path)) }

impl Scan<'_> {
    fn rel(&self, path: &Path) -> String { relative_to(self.root, path) }

    fn excluded(&self, path: &Path) -> bool { self.taxonomy.is_excluded(self.root, path) }

    fn check(&self) -> Result<(), Stop> { if (self.cancelled)() { Err(Stop::Cancelled) } else { Ok(()) } }

    fn add_problem(&mut self, path: &Path, kind: &str, detail: &str) {
        let repo_path = self.rel(path);
        self.problems.push(Problem { kind: kind.to_owned(), message: format!("\"{repo_path}\" {detail}"), path: repo_path });
    }

    fn ignored_output(&mut self, path: &Path) -> Result<bool, Stop> {
        let rel = self.rel(path);
        for index in 0..self.ignored_patterns.len() {
            if self.matcher.matches(&rel, &self.ignored_patterns[index]).map_err(Stop::Failed)? { return Ok(true); }
        }
        Ok(false)
    }

    fn owner_target(&self, owner_rel: &str) -> Option<String> {
        let mut parts = owner_rel.rsplit('/');
        let (target, directory) = (parts.next()?, parts.next()?);
        (directory == self.taxonomy.text("targetsDirName") && self.taxonomy.get("targets").get(target).is_some()).then(|| target.to_owned())
    }

    fn rule(&self, lang: &str, entry_contract_ids: &[String]) -> Option<Rule> {
        let rule = self.taxonomy.get("packageBoundaryRules").get(lang).filter(|row| row.is_object())?;
        let grammar = Grammar::from_value(self.taxonomy.get("packageGlueGrammar").get(rule["glueGrammarId"].as_str()?)?)?;
        let (mut fixed_names, mut entry_names): (HashMap<String, Vec<String>>, HashMap<String, Vec<String>>) = (HashMap::new(), HashMap::new());
        let fixed_contract_ids = strings(&rule["allowedFixedContractIds"]);
        for id in &fixed_contract_ids {
            let Some(pattern) = self.taxonomy.get("fixedFilenameContracts").get(id.as_str()).and_then(|contract| contract["pathPattern"].as_str()) else { continue };
            fixed_names.entry(fixed_contract_filename(pattern)).or_default().push(id.clone());
        }
        for id in entry_contract_ids {
            let Some(filename) = self.taxonomy.get("configurableEntryContracts").get(id.as_str()).and_then(|contract| contract["filename"].as_str()) else { continue };
            entry_names.entry(filename.to_owned()).or_default().push(id.clone());
        }
        Some(Rule {
            grammar, fixed_names, entry_names, fixed_contract_ids,
            allowed_kinds: strings(&rule["allowedFileKindIds"]).into_iter().collect(),
            allowed_directories: strings(&rule["allowedDirectoryKindIds"]).into_iter().collect(),
            admission: rule.get("implementationAdmission").and_then(ImplementationAdmission::from_value),
            directory_admissions: rule["directoryAdmissions"].as_array().into_iter().flatten().filter_map(DirectoryAdmission::from_value).collect(),
        })
    }

    fn manifest_document(&self, package_root: &Path, contract_id: &str) -> Value {
        let Some(filename) = self.taxonomy.contract_filename(Some(contract_id)) else { return Value::Null };
        std::fs::read_to_string(package_root.join(filename)).ok().and_then(|text| serde_json::from_str(&text).ok()).unwrap_or(Value::Null)
    }

    fn unit_below(&mut self, rule: &Rule, directory: &Path) -> Result<bool, Stop> {
        let Some(admission) = &rule.admission else { return Ok(false) };
        if let Some(known) = self.unit_memo.get(directory) { return Ok(*known); }
        self.check()?;
        let manifest = match admission { ImplementationAdmission::NestedManifestUnit { unit_manifest_contract_id } => self.taxonomy.contract_filename(Some(unit_manifest_contract_id)), ImplementationAdmission::NestedSourceUnit { .. } => None };
        let mut found = false;
        for child in list_entries(directory) {
            if is_discovery_skip_directory(&child.name) || (child.name.starts_with('.') && child.is_directory) { continue; }
            let path = directory.join(&child.name);
            if self.ignored_output(&path)? || self.excluded(&path) { continue; }
            let hit = if child.is_directory { self.unit_below(rule, &path)? } else if child.is_file {
                match admission {
                    ImplementationAdmission::NestedSourceUnit { unit_source_file_kind_id } => self.file_kinds.kind_for_source_path(&child.name).as_deref() == Some(unit_source_file_kind_id.as_str()),
                    ImplementationAdmission::NestedManifestUnit { .. } => manifest.as_deref() == Some(child.name.as_str()),
                }
            } else { false };
            if hit { found = true; break; }
        }
        self.unit_memo.insert(directory.to_path_buf(), found);
        Ok(found)
    }

    fn contract_tree_below(&mut self, package_root: &Path, tree_patterns: &[String], directory: &Path) -> Result<bool, Stop> {
        if tree_patterns.is_empty() { return Ok(false); }
        self.check()?;
        for child in list_entries(directory) {
            if is_discovery_skip_directory(&child.name) || (child.name.starts_with('.') && child.is_directory) { continue; }
            let path = directory.join(&child.name);
            if self.ignored_output(&path)? || self.excluded(&path) { continue; }
            if child.is_directory { if self.contract_tree_below(package_root, tree_patterns, &path)? { return Ok(true); } } else if child.is_file {
                let relative = relative_to(package_root, &path);
                for pattern in tree_patterns { if self.matcher.matches(&relative, pattern).map_err(Stop::Failed)? { return Ok(true); } }
            }
        }
        Ok(false)
    }

    fn collect_package_roles(&mut self, package_root: &Path, lang: &str, entry_contract_ids: &[String]) -> Result<(), Stop> {
        let Some(rule) = self.rule(lang, entry_contract_ids) else {
            self.add_problem(package_root, "package-role-unresolved", &format!("has no package boundary rule or glue grammar for {lang}."));
            return Ok(());
        };
        let manifest_entries = rule.directory_admissions.iter().find_map(|row| match row { DirectoryAdmission::ManifestDeclaredEntries { manifest_contract_id, entry_fields } => Some((manifest_contract_id, entry_fields)), DirectoryAdmission::FixedContractTrees => None });
        let declared = manifest_entries.map_or_else(HashSet::new, |(contract_id, fields)| declared_entry_directories(&self.manifest_document(package_root, contract_id), fields));
        let prefix = relative_to(package_root.parent().and_then(Path::parent).unwrap_or(package_root), package_root);
        let tree_patterns = if rule.directory_admissions.contains(&DirectoryAdmission::FixedContractTrees) {
            let patterns: Vec<String> = rule.fixed_contract_ids.iter().filter_map(|id| self.taxonomy.get("fixedFilenameContracts").get(id.as_str()).and_then(|contract| contract["pathPattern"].as_str()).map(str::to_owned)).collect();
            package_contract_tree_patterns(&patterns, &prefix)
        } else { Vec::new() };
        self.visit(&rule, package_root, package_root, &declared, &tree_patterns)
    }

    fn visit(&mut self, rule: &Rule, package_root: &Path, dir: &Path, declared: &HashSet<String>, tree_patterns: &[String]) -> Result<(), Stop> {
        self.check()?;
        if self.excluded(dir) { return Ok(()); }
        for entry in list_entries(dir) {
            let path = dir.join(&entry.name);
            if self.excluded(&path) || self.ignored_output(&path)? || !self.visibility.visible(&self.rel(&path), entry.is_directory) { continue; }
            if is_discovery_skip_directory(&entry.name) || (entry.is_directory && entry.name.starts_with('.')) { continue; }
            if entry.is_directory {
                if let Ok(tag) = std::fs::read_to_string(path.join("CACHEDIR.TAG")) {
                    if semio_framework_repo_js_regex::Regex::new("cache directory tag created by cargo", "iu").is_ok_and(|pattern| pattern.is_match(&tag)) { continue; }
                }
                let kind = self.directory_kinds.kind_id(&entry.name, &Context::default());
                let relative_path = relative_to(package_root, &path);
                if kind.as_ref().is_none_or(|id| !rule.allowed_directories.contains(id)) {
                    let unit_below = rule.admission.is_some() && self.unit_below(rule, &path)?;
                    let tree_below = self.contract_tree_below(package_root, tree_patterns, &path)?;
                    if !package_directory_admitted(rule.admission.as_ref(), &rule.directory_admissions, &relative_path, unit_below, declared, tree_below) { self.add_problem(&path, "packaging-violation", "is not an allowed semantic package directory."); }
                }
                self.visit(rule, package_root, &path, declared, tree_patterns)?;
                continue;
            }
            if !entry.is_file { self.add_problem(&path, "package-role-unresolved", "is neither a regular file nor a declared package directory."); continue; }
            self.inspect_file(rule, package_root, &path, &entry)?;
        }
        Ok(())
    }

    fn inspect_file(&mut self, rule: &Rule, package_root: &Path, path: &Path, entry: &Entry) -> Result<(), Stop> {
        let fixed_ids: &[String] = rule.fixed_names.get(&entry.name).map_or(&[], Vec::as_slice);
        let configurable_ids: &[String] = rule.entry_names.get(&entry.name).map_or(&[], Vec::as_slice);
        let kind_id = self.file_kinds.kind_for_source_path(&entry.name);
        if fixed_ids.is_empty() && configurable_ids.is_empty() && kind_id.as_ref().is_none_or(|id| !rule.allowed_kinds.contains(id)) {
            self.add_problem(path, "packaging-violation", "has no exact fixed/configurable contract or allowed file-kind identity.");
            return Ok(());
        }
        let Some(kind_id) = kind_id else { return Ok(()) };
        let dispositions = self.taxonomy.get("packageSourceDispositions");
        let contract_ids: Vec<&String> = fixed_ids.iter().chain(configurable_ids).collect();
        let declares_body = contract_ids.iter().any(|id| dispositions.get(id.as_str()).is_some_and(|row| !row["grammarId"].is_null()));
        if self.file_kinds.role(&kind_id) != Some("source") && !declares_body { return Ok(()); }
        let Ok(bytes) = std::fs::read(path) else { self.add_problem(path, "package-role-unresolved", "could not be decoded as source."); return Ok(()); };
        let content = String::from_utf8_lossy(&bytes).into_owned();
        let disposition = contract_ids.iter().find_map(|id| dispositions.get(id.as_str()));
        if !contract_ids.is_empty() && disposition.is_none() { self.add_problem(path, "package-role-unresolved", "has a source-format fixed/configurable contract without a package source disposition."); return Ok(()); }
        let disposition_row = disposition.and_then(Disposition::from_value);
        let source_grammar = match disposition_row.as_ref().and_then(|row| row.grammar_id.as_deref()).filter(|id| !id.is_empty()) {
            Some(id) => self.taxonomy.get("packageGlueGrammar").get(id).and_then(Grammar::from_value),
            None => Some(rule.grammar.clone()),
        };
        let Some(source_grammar) = source_grammar else { self.add_problem(path, "package-role-unresolved", "references a missing package source grammar."); return Ok(()); };
        let disposition_role = disposition_row.as_ref().filter(|row| row.validator != "package-glue").map(|row| classify_package_source_disposition(&content, row, &source_grammar, self.cancelled));
        self.check()?;
        let general = classify_package_source(&content, &source_grammar);
        let validator = disposition_row.as_ref().map_or("", |row| row.validator.as_str());
        let decision = match disposition_role {
            Some(Role::ToolMetadata) => Decision { role: Role::ToolMetadata, evidence: format!("fixed/configurable {validator} validator") },
            Some(Role::Unresolved) if general.role != Role::Implementation => Decision { role: Role::Unresolved, evidence: format!("fixed/configurable {validator} validator rejected the source body") },
            _ => general,
        };
        let relative_path = relative_to(package_root, path);
        let directory = path.parent().unwrap_or(package_root).to_path_buf();
        let taxonomy = self.taxonomy;
        let admitted = decision.role == Role::Implementation && package_implementation_admitted(
            rule.admission.as_ref(), &relative_path, Some(&kind_id), &|name| directory.join(name).exists(),
            &|contract_id| taxonomy.get("fixedFilenameContracts").get(contract_id).and_then(|contract| contract["pathPattern"].as_str()).map(fixed_contract_filename),
        );
        if admitted { return Ok(()); }
        if decision.role == Role::Implementation {
            self.add_problem(path, "package-implementation", &format!("contains authored implementation inside a package boundary: {}.", decision.evidence));
        } else if decision.role != Role::ToolMetadata && (decision.role == Role::Unresolved || !source_grammar.allowed_roles.iter().any(|allowed| allowed == decision.role.as_str())) {
            self.add_problem(path, "package-role-unresolved", &format!("has uncertain or disallowed package role {}: {}.", serde_json::json!(decision.role.as_str()), decision.evidence));
        }
        Ok(())
    }

    fn resolve_one(&mut self, manifest: &Path, lang: &str, owner_rel: &str, target: Option<String>) {
        let manifest_path = self.rel(manifest);
        let content = std::fs::read_to_string(manifest).ok();
        let Some(marker) = content.as_deref().and_then(|text| parse_semio_marker(text, lang, self.taxonomy)) else {
            self.problems.push(Problem { kind: "manifest-without-marker".to_owned(), message: format!("\"{manifest_path}\" has no resolvable semio role marker; all non-opaque areas require one."), path: manifest_path });
            return;
        };
        if !self.taxonomy.list("roles").contains(&marker.role.as_str()) {
            self.problems.push(Problem { kind: "unknown-role".to_owned(), message: format!("\"{manifest_path}\" declares unknown role \"{}\".", marker.role), path: manifest_path });
            return;
        }
        let text = content.unwrap_or_default();
        let package_dir = manifest.parent().unwrap_or(manifest);
        let found = DiscoveredPackage {
            owner_rel: owner_rel.to_owned(), target, package_rel: self.rel(package_dir),
            id: marker.id.unwrap_or_else(|| fallback_package_id(&text, lang, owner_rel)), area: self.taxonomy.area_of(owner_rel).unwrap_or_default().to_owned(),
            role: marker.role, lang: lang.to_owned(), manifest_path,
        };
        if let Some(owner) = self.owners.iter_mut().rev().find(|(rel, _)| rel == owner_rel) { owner.1.push(found); }
    }

    fn scan_packages_dir(&mut self, packages_dir: &Path, owner_rel: &str) -> Result<(), Stop> {
        if self.excluded(packages_dir) { return Ok(()); }
        for entry in list_entries(packages_dir) {
            if !entry.is_directory || entry.name.starts_with('.') || is_discovery_skip_directory(&entry.name) { continue; }
            let lang = entry.name.clone();
            let lang_abs = packages_dir.join(&lang);
            let Some(ecosystem) = self.taxonomy.get("ecosystems").get(lang.as_str()).filter(|value| !value.is_null()) else {
                let path = self.rel(&lang_abs);
                self.problems.push(Problem { kind: "unknown-lang".to_owned(), message: format!("\"{path}\" is not a declared language directory."), path });
                continue;
            };
            let manifest_filename = self.taxonomy.contract_filename(ecosystem["manifestContractId"].as_str());
            let entry_ids = strings(&ecosystem["entryContractIds"]);
            let Some(manifest_filename) = manifest_filename else { self.collect_package_roles(&lang_abs, &lang, &entry_ids)?; continue; };
            let direct = lang_abs.join(&manifest_filename);
            let targets = lang_abs.join(self.taxonomy.text("targetsDirName"));
            let target = self.owner_target(owner_rel);
            if targets.exists() { self.add_problem(&targets, "target-inside-package-boundary", "places a target subtree inside a package boundary."); }
            let ids = match &target { Some(name) => strings(&self.taxonomy.get("targets")[name.as_str()]["entryContractIds"]), None => entry_ids };
            self.collect_package_roles(&lang_abs, &lang, &ids)?;
            if direct.exists() { self.resolve_one(&direct, &lang, owner_rel, target); continue; }
            if target.is_some() {
                let path = self.rel(&lang_abs);
                self.problems.push(Problem { kind: "target-without-manifest".to_owned(), message: format!("\"{path}\" has no exact manifest contract {}.", serde_json::json!(manifest_filename)), path });
            }
        }
        Ok(())
    }

    fn walk(&mut self, dir: &Path) -> Result<(), Stop> {
        self.check()?;
        if self.excluded(dir) { return Ok(()); }
        self.visited += 1;
        if self.visited % 2000 == 0 { (self.progress)(self.visited); }
        let entries = list_entries(dir);
        let packages_name = self.taxonomy.text("packagesDirName").to_owned();
        if entries.iter().any(|entry| entry.is_directory && entry.name == packages_name) {
            let owner_rel = self.rel(dir);
            self.owners.push((owner_rel.clone(), Vec::new()));
            self.scan_packages_dir(&dir.join(&packages_name), &owner_rel)?;
        }
        for entry in entries {
            if !entry.is_directory || entry.name.starts_with('.') || is_discovery_skip_directory(&entry.name) || entry.name == packages_name { continue; }
            let path = dir.join(&entry.name);
            if self.excluded(&path) { continue; }
            if self.forbidden.contains(&entry.name.as_str()) {
                let repo_path = self.rel(&path);
                self.problems.push(Problem { kind: "package-implementation".to_owned(), message: format!("\"{repo_path}\" is a forbidden implementation boundary in a clean-enforced area."), path: repo_path });
                continue;
            }
            self.walk(&path)?;
        }
        Ok(())
    }
}

/// 🗺️ Scans the repository once: every marked package (owners sorted by path, packages by owner then target, like the TypeScript scan) and
/// every package boundary problem. `progress` receives the visited directory count every 2000 directories; `cancelled` is probed per directory.
pub fn scan_repository(root: &Path, taxonomy: &Taxonomy, cancelled: &dyn Fn() -> bool, progress: &dyn Fn(usize)) -> Result<Scanned, Stop> {
    let mut scan = Scan {
        root, taxonomy, cancelled, progress, visited: 0, forbidden: taxonomy.list("forbiddenPathSegments"), visibility: Visibility::load(root),
        file_kinds: FileKinds::new(taxonomy), directory_kinds: DirectoryKinds::new(taxonomy), matcher: PathMatcher::default(),
        ignored_patterns: strings(&taxonomy.get("implementationLeafPolicy")["ignoredPathPatterns"]), owners: Vec::new(), problems: Vec::new(), unit_memo: HashMap::new(),
    };
    scan.walk(root)?;
    let mut owners = scan.owners;
    owners.sort_by(|a, b| byte_cmp(&a.0, &b.0));
    let mut packages: Vec<DiscoveredPackage> = owners.into_iter().flat_map(|(_, packages)| packages).collect();
    packages.sort_by(|a, b| byte_cmp(&a.owner_rel, &b.owner_rel).then_with(|| byte_cmp(a.target.as_deref().unwrap_or(""), b.target.as_deref().unwrap_or(""))));
    Ok(Scanned { packages, problems: scan.problems })
}

/// 🗺️ Every marked package of the repository; see [`scan_repository`].
pub fn discover_packages(root: &Path, taxonomy: &Taxonomy, cancelled: &dyn Fn() -> bool, progress: &dyn Fn(usize)) -> Result<Vec<DiscoveredPackage>, Stop> { Ok(scan_repository(root, taxonomy, cancelled, progress)?.packages) }
