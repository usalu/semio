//! 🗂️ File kind resolution: a source path resolves to one physical file kind through its longest registered extension chain; a tie between
//! kinds resolves to nothing. The index is built once per taxonomy and memoizes by lowercase filename.
//! @see 📄️implementation-findings/🟦️.ts
//! @see 🔐️taxonomy-authority/🟦️.ts

use crate::emoji_identity::nfc;
use crate::taxonomy::Taxonomy;
use std::cell::RefCell;
use std::collections::HashMap;

/// 🗂️ The file kinds of one taxonomy with their extension chains.
pub struct FileKinds {
    kinds: Vec<(String, String, Vec<String>)>,
    memo: RefCell<HashMap<String, Option<String>>>,
}

impl FileKinds {
    /// 📥️ Reads `fileKinds` of the taxonomy.
    pub fn new(taxonomy: &Taxonomy) -> Self {
        let kinds = taxonomy.get("fileKinds").as_object().into_iter().flatten().map(|(id, kind)| {
            let chains = kind["extensionChains"].as_array().into_iter().flatten().filter_map(|chain| chain.as_str().map(str::to_owned)).collect();
            (id.clone(), kind["role"].as_str().unwrap_or_default().to_owned(), chains)
        }).collect();
        Self { kinds, memo: RefCell::new(HashMap::new()) }
    }

    /// 🏷️ The declared role of a kind.
    pub fn role(&self, kind_id: &str) -> Option<&str> { self.kinds.iter().find(|(id, _, _)| id == kind_id).map(|(_, role, _)| role.as_str()) }

    /// 🧩️ `fileKindIdForSourcePath`: the unique kind of the longest extension chain the lowercase filename ends with.
    pub fn kind_for_source_path(&self, path: &str) -> Option<String> {
        let slashed = path.replace('\\', "/");
        let normalized = nfc(slashed.strip_prefix("./").unwrap_or(&slashed));
        let filename = normalized[normalized.rfind('/').map_or(0, |index| index + 1)..].to_lowercase();
        if let Some(known) = self.memo.borrow().get(&filename) { return known.clone(); }
        let mut candidates: Vec<(&str, usize)> = Vec::new();
        for (id, _, chains) in &self.kinds { for chain in chains.iter().filter(|chain| filename.ends_with(chain.as_str())) { candidates.push((id.as_str(), chain.encode_utf16().count())); } }
        let longest = candidates.iter().map(|(_, length)| *length).max().unwrap_or(0);
        let mut winners: Vec<&str> = Vec::new();
        for (id, length) in &candidates { if *length == longest && !winners.contains(id) { winners.push(id); } }
        let resolved = if winners.len() == 1 { Some(winners[0].to_owned()) } else { None };
        self.memo.borrow_mut().insert(filename, resolved.clone());
        resolved
    }
}
