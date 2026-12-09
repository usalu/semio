//! 📂️ Semantic directory kinds: one canonical directory name resolves to its unique global or owner-local registry identifier.
//! The kind table is read once per taxonomy; slug patterns are compiled with the JavaScript-compatible engine.
//! @see 📂️semantic-directory-kinds/🟦️.ts

use crate::emoji_identity::{is_lone_pictograph, leading_emoji_identity, nfc};
use semio_framework_repo_js_regex::Regex;
use crate::taxonomy::Taxonomy;
use std::cell::RefCell;
use std::collections::HashMap;

struct Kind { id: String, emoji: String, slug: Option<Regex>, allow_emoji_only: bool, parent_kind_ids: Option<Vec<String>> }

struct Member { id: String, owner_kind_ids: Vec<String>, member_names: Vec<String>, slug: Option<Regex> }

/// 🧭️ Structural ancestry supplied to owner-local member resolution.
#[derive(Debug, Clone, Default)]
pub struct Context { pub parent_kind_id: Option<String>, pub ancestor_kind_ids: Vec<String> }

/// 📁️ The semantic directory kinds and member kinds of one taxonomy.
pub struct DirectoryKinds {
    kinds: Vec<Kind>,
    members: Vec<Member>,
    memo: RefCell<HashMap<String, Option<String>>>,
}

fn strings(value: &serde_json::Value) -> Vec<String> { value.as_array().into_iter().flatten().filter_map(|item| item.as_str().map(str::to_owned)).collect() }

fn canonical_name(name: &str) -> String {
    let normalized = nfc(name);
    let leading = leading_emoji_identity(&normalized).first;
    if leading.is_empty() { return normalized; }
    if is_lone_pictograph(&leading) { return format!("{leading}\u{FE0F}{}", &normalized[leading.len()..]); }
    normalized
}

impl DirectoryKinds {
    /// 📥️ Reads `semanticDirectoryKinds` and `semanticDirectoryMemberKinds`; an uncompilable slug pattern never matches.
    pub fn new(taxonomy: &Taxonomy) -> Self {
        let kinds = taxonomy.get("semanticDirectoryKinds").as_object().into_iter().flatten().map(|(id, spec)| Kind {
            id: id.clone(), emoji: spec["emoji"].as_str().unwrap_or_default().to_owned(),
            slug: spec["slugPattern"].as_str().and_then(|pattern| Regex::new(pattern, "u").ok()),
            allow_emoji_only: spec["allowEmojiOnly"].as_bool() == Some(true),
            parent_kind_ids: spec.get("parentKindIds").filter(|value| value.is_array()).map(strings),
        }).collect();
        let members = taxonomy.get("semanticDirectoryMemberKinds").as_object().into_iter().flatten().map(|(id, spec)| Member {
            id: id.clone(), owner_kind_ids: strings(&spec["ownerKindIds"]), member_names: strings(&spec["memberNames"]),
            slug: spec["memberSlugPattern"].as_str().and_then(|pattern| Regex::new(pattern, "u").ok()),
        }).collect();
        Self { kinds, members, memo: RefCell::new(HashMap::new()) }
    }

    /// 🔎️ `semanticDirectoryKindId`: the unique kind of a directory name, or `None`.
    pub fn kind_id(&self, name: &str, context: &Context) -> Option<String> {
        let key = format!("{name}\0{}\0{}", context.parent_kind_id.as_deref().unwrap_or(""), context.ancestor_kind_ids.join("\0"));
        if let Some(known) = self.memo.borrow().get(&key) { return known.clone(); }
        let resolved = self.resolve(name, context);
        self.memo.borrow_mut().insert(key, resolved.clone());
        resolved
    }

    fn resolve(&self, name: &str, context: &Context) -> Option<String> {
        let normalized = canonical_name(name);
        let identity = leading_emoji_identity(&normalized);
        let role_name = if identity.emoji.is_empty() { normalized.clone() } else { format!("{}{}", identity.first, identity.rest) };
        let parent = context.parent_kind_id.as_deref();
        let matches: Vec<&Kind> = self.kinds.iter().filter(|spec| {
            if let Some(parents) = &spec.parent_kind_ids { if parent.is_none_or(|parent| !parents.iter().any(|id| id == parent)) { return false; } }
            if !role_name.starts_with(&spec.emoji) { return false; }
            let slug = &role_name[spec.emoji.len()..];
            (slug.is_empty() && spec.allow_emoji_only) || (!slug.is_empty() && spec.slug.as_ref().is_some_and(|pattern| pattern.is_match(slug)))
        }).collect();
        let contextual: Vec<&&Kind> = match parent { Some(parent) => matches.iter().filter(|spec| spec.parent_kind_ids.as_ref().is_some_and(|parents| parents.iter().any(|id| id == parent))).collect(), None => Vec::new() };
        let resolved: Vec<&Kind> = if contextual.is_empty() { matches.iter().copied().filter(|spec| spec.parent_kind_ids.is_none()).collect() } else { contextual.into_iter().copied().collect() };
        if resolved.len() == 1 { return Some(resolved[0].id.clone()); }
        if resolved.len() > 1 { return None; }
        let owners: Vec<&str> = parent.into_iter().chain(context.ancestor_kind_ids.iter().map(String::as_str)).filter(|id| !id.is_empty()).collect();
        for owner in &owners {
            let found: Vec<&Member> = self.members.iter().filter(|spec| spec.owner_kind_ids.iter().any(|id| id == owner) && spec.member_names.contains(&role_name)).collect();
            if !found.is_empty() { return if found.len() == 1 { Some(found[0].id.clone()) } else { None }; }
        }
        if identity.emoji.is_empty() || !member_emoji_admitted(&identity.first) { return None; }
        for owner in &owners {
            let found: Vec<&Member> = self.members.iter().filter(|spec| spec.slug.as_ref().is_some_and(|pattern| pattern.is_match(&identity.rest)) && spec.owner_kind_ids.iter().any(|id| id == owner)).collect();
            if !found.is_empty() { return if found.len() == 1 { Some(found[0].id.clone()) } else { None }; }
        }
        None
    }
}

/// 🚧️ Approximation: any non-empty leading emoji admits a slug member; the TypeScript `semanticMemberPatternEmojiAdmitted` (RGI emoji membership through `canonicalTaxonomyEmoji`) is not ported.
fn member_emoji_admitted(emoji: &str) -> bool { !emoji.is_empty() }
