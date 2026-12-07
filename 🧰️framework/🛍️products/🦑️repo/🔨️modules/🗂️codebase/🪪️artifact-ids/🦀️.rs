//! 🪪️ Artifact ids of the codebase: the folder kind derivation and the folder, file and section id and uri builders. See [`super`].

use super::*;
use std::borrow::Cow;

const REQUIRED_MARKERS: [&str; 4] = ["package.json", "pyproject.toml", "go.mod", "Cargo.toml"];

#[derive(Default)]
pub(super) struct FolderMemo {
    epoch: u64,
    kinds: HashMap<String, FolderKind>,
    ids: HashMap<String, String>,
    parent_ids: HashMap<String, String>,
}

impl FolderMemo {
    pub(super) fn invalidate(&mut self) {
        *self = Self { epoch: self.epoch.wrapping_add(1), ..Self::default() };
    }
}

pub(super) fn id_path(path: &str) -> Cow<'_, str> {
    if path.starts_with("./") || path.contains('\\') { Cow::Owned(normalize_path(path)) }
    else { Cow::Borrowed(path) }
}

fn solution_file(directory: &Path, name: &str, directory_entry: Option<bool>) -> bool {
    let solution = name.ends_with(".csproj") || name.ends_with(".sln")
        || name.contains('\\') && matches!(ext_of(name), ".csproj" | ".sln");
    solution && (directory_entry == Some(false) || !directory.join(name).is_dir())
}

#[derive(Default)]
pub(super) struct FolderMarkers {
    candidates: u8,
    solution: bool,
}

impl FolderMarkers {
    pub(super) fn observe(&mut self, directory: &Path, name: &str, directory_entry: Option<bool>) {
        if self.solution { return; }
        if solution_file(directory, name, directory_entry) {
            self.solution = true;
            return;
        }
        let length = (!name.is_ascii()).then(|| name.chars().count());
        for (index, marker) in REQUIRED_MARKERS.iter().enumerate() {
            if length == Some(marker.len()) || name.eq_ignore_ascii_case(marker) {
                self.candidates |= 1 << index;
            }
        }
    }

    pub(super) fn required(&self, directory: &Path) -> bool {
        self.solution || REQUIRED_MARKERS.iter().enumerate()
            .any(|(index, marker)| self.candidates & (1 << index) != 0 && directory.join(marker).exists())
    }
}

//#region 🗂️Codebase
//#region 🪪️Artifact Ids
impl Codebase {
    /// 📁️ Infers whether a folder is required by a toolchain or purely organisational.
    pub fn derive_folder_kind(&self, path: &str) -> FolderKind {
        if base_of(path).starts_with('.') {
            return FolderKind::Required;
        }
        let epoch = {
            let memo = self.folder_memo.lock().expect("folder memo");
            if let Some(kind) = memo.kinds.get(path) { return *kind; }
            memo.epoch
        };
        let directory = self.root_dir.join(path);
        let required = REQUIRED_MARKERS.iter().any(|marker| directory.join(marker).exists())
            || std::fs::read_dir(&directory).into_iter().flatten().flatten()
                .any(|entry| entry.file_name().to_str().is_some_and(|name| solution_file(&directory, name, None)));
        let kind = if required { FolderKind::Required } else { FolderKind::Organization };
        self.remember_folder_kind(path, kind, epoch);
        kind
    }

    pub(super) fn folder_memo_epoch(&self) -> u64 {
        self.folder_memo.lock().expect("folder memo").epoch
    }

    pub(super) fn remember_folder_kind(&self, path: &str, kind: FolderKind, epoch: u64) {
        let mut memo = self.folder_memo.lock().expect("folder memo");
        if memo.epoch == epoch { memo.kinds.entry(path.to_owned()).or_insert(kind); }
    }

    /// 🛤️ Builds the id of the folder chain leading to a directory.
    fn resolve_parent_id_from_path(&self, dir_path: &str) -> String {
        self.memoized_id(dir_path, |memo| &mut memo.parent_ids, |path, epoch| self.compute_parent_id(path, epoch))
    }

    fn compute_parent_id(&self, normalized: &str, epoch: u64) -> String {
        if normalized == "." || normalized.is_empty() {
            return self.bundle_id_by_path(".").unwrap_or_default();
        }
        let inventory = self.technology_inventory();
        let bundle = inventory.owner_identity(normalized);
        if let Some((_, id)) = bundle.filter(|(root, _)| *root == normalized) {
            return id.to_owned();
        }
        let parent = normalized.rsplit_once('/').filter(|(prefix, _)| {
            !normalized.starts_with('/') && !prefix.is_empty() && *prefix != "."
                && bundle.is_none_or(|(root, _)| prefix.len() >= root.len())
        });
        if let Some((prefix, name)) = parent {
            let cached = {
                let memo = self.folder_memo.lock().expect("folder memo");
                (memo.epoch == epoch).then(|| memo.parent_ids.get(prefix)).flatten().cloned()
            };
            if let Some(mut id) = cached {
                id.push_str(&folder_kind_emoji(self.derive_folder_kind(normalized)));
                id.push_str(&flat(name));
                return id;
            }
        }
        if let Some((bundle_root, id)) = bundle {
            if let Some(relative) = normalized.strip_prefix(&format!("{bundle_root}/")) {
                let mut parent_id = id.to_owned();
                let mut current = bundle_root.to_owned();
                for part in relative.split('/') {
                    current = format!("{current}/{part}");
                    parent_id.push_str(&folder_kind_emoji(self.derive_folder_kind(&current)));
                    parent_id.push_str(&flat(part));
                }
                return parent_id;
            }
        }
        let mut parent_id = String::new();
        let mut current = String::new();
        for part in normalized.split('/') {
            current = if current.is_empty() { part.to_string() } else { format!("{current}/{part}") };
            parent_id.push_str(&folder_kind_emoji(self.derive_folder_kind(&current)));
            parent_id.push_str(&flat(part));
        }
        parent_id
    }

    /// 🔨️ Builds the emoji id of a folder.
    pub fn build_folder_id(&self, path: &str) -> String {
        self.memoized_id(path, |memo| &mut memo.ids, |path, _| self.compute_folder_id(path))
    }

    fn memoized_id(&self, path: &str, ids: fn(&mut FolderMemo) -> &mut HashMap<String, String>, compute: impl FnOnce(&str, u64) -> String) -> String {
        let path = id_path(path);
        let epoch = {
            let mut memo = self.folder_memo.lock().expect("folder memo");
            if let Some(id) = ids(&mut memo).get(path.as_ref()) { return id.clone(); }
            memo.epoch
        };
        let id = compute(&path, epoch);
        let mut memo = self.folder_memo.lock().expect("folder memo");
        if memo.epoch == epoch { ids(&mut memo).entry(path.into_owned()).or_insert_with(|| id.clone()); }
        id
    }

    fn compute_folder_id(&self, normalized: &str) -> String {
        if normalized == "." || normalized.is_empty() {
            return self.bundle_id_by_path(".").unwrap_or_default();
        }
        let dir = dir_of(normalized);
        let name = base_of(normalized);
        let inventory = self.technology_inventory();
        let bundle = inventory.owner_identity(normalized);
        let parent_id = match bundle {
            Some((root, id)) if normalized == root => return id.to_owned(),
            Some((root, id)) if dir == root => id.to_owned(),
            Some(_) => self.resolve_parent_id_from_path(&dir),
            None if dir != "." && !dir.is_empty() => self.resolve_parent_id_from_path(&dir),
            None => self.bundle_id_by_path(".").unwrap_or_default(),
        };
        let kind = self.derive_folder_kind(normalized);
        if kind == FolderKind::Root {
            if let Some((_, id)) = bundle { return id.to_owned(); }
        }
        format!("{parent_id}{}{}", folder_kind_emoji(kind), flat(&name))
    }

    /// 📄️ Builds the emoji id of a file.
    pub fn build_file_id(&self, path: &str) -> String {
        let normalized = id_path(path);
        let name = base_of(&normalized);
        let kind = derive_file_kind(&name);
        let dir = dir_of(&normalized);
        let inventory = self.technology_inventory();
        let bundle = inventory.owner_identity(&normalized);
        let parent_id = if dir != "." && !dir.is_empty() {
            match bundle {
                Some((root, id)) if root == id_path(&dir) => id.to_owned(),
                _ => self.resolve_parent_id_from_path(&dir),
            }
        } else {
            bundle.map(|(_, id)| id.to_owned()).unwrap_or_default()
        };
        let extension = ext_of(name);
        let stem = name.strip_suffix(extension).unwrap_or(name);
        format!("{parent_id}{}{}", file_kind_emoji(kind), flat(stem))
    }

    /// 🔗️ The `repo://file/…` uri of a path.
    pub fn file_uri(&self, path: &str) -> String {
        Self::file_uri_from_id(&self.build_file_id(path))
    }

    /// 🔗️ Formats the URI of an already projected file identity.
    pub fn file_uri_from_id(id: &str) -> String {
        if id.is_empty() {
            return String::new();
        }
        format!("repo://file/{id}")
    }

    /// 🦑️ The uri a folder is addressed by. The Go twin routes folders through the same builder.
    pub fn folder_uri(&self, path: &str) -> String {
        self.file_uri(&normalize_path(path))
    }
}
//#endregion 🪪️Artifact Ids
//#endregion 🗂️Codebase
