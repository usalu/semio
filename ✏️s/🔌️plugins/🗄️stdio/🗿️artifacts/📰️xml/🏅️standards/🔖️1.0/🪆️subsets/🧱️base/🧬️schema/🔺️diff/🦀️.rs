//! 🔺️ XmlDiff — handcrafted recursive tree diff. `declaration`/`doctype` are tri-state top-level
//! scalars (`Some(None)` = cleared); `root` nests the recursive `XmlNodeDiff` tree, itself shaped
//! like the `XmlNode` it targets (`XmlNode::Element` <-> `XmlElementDiff`, `XmlNode::Text` <->
//! `Text{text}`, everything else -- CData/Comment/ProcessingInstruction, plus any node-KIND change
//! -- via the `Replace` fallback). Origin of the xml/svg node-diff pattern (`.🧬semio/🦑️repo/🎫️tickets/
//! 🎆️26/🌙️08/☀️10/ARTIFACT-SYSTEM-OVERHAUL-REAL-CODECS-RUNTIME-REUSE-EVOLUTION/🧬️schema-design.md`):
//! svg's own diff types build on this shape but are declared separately in svg's own facet dir.
//!
//! 🧪️ F6 CONFIRMED (real `cargo check -p semio-s-plugin-stdio --lib`, not guessed): adding
//! `#[derive(dsl::DslDiff)]` to `XmlDiff` fails with `error[E0277]: the trait bound
//! ...::XmlNodeDiff: DslField is not satisfied` (root: Option<XmlNodeDiff> — `XmlNodeDiff` is a
//! genuine data-carrying enum, and `DslField` has no impl for it, only `DslRecord`-derived structs
//! and `DslScalar`-derived UNIT-only enums implement `DslField`). A second, independent blocker is
//! also present even without the enum: `declaration`/`doctype` are tri-state `Option<Option<T>>`
//! fields — same blocker as `GifFrameDiff`/`SvgDiff` (`classify_field` peels exactly one `Option`
//! layer, and no `impl<T: DslField> DslField for Option<T>` exists). `DiffCodec` is hand-rolled
//! below, adapting svg's own hand-rolled `enc_xml_node`/`dec_xml_node` primitives (svg embeds this
//! same `XmlNode` type, so its encoding logic applies verbatim -- svg's copies stay `pub(crate)` to
//! svg, not importable from here across the artifact boundary, so this file declares its own copies
//! for `📰️xml`'s own crate-visibility scope).

use crate::schema::snapshot::{validate_xml_boundary_parts, XmlAttr, XmlDeclaration, XmlDocument, XmlDoctype, XmlNode};
#[cfg(any(test, feature = "testkit"))] use crate::schema::snapshot::{XmlQuote};
use crate::XmlSnapshot;
use framework_schema::ArtifactSchema;
use protocol::command::DiffAlgebra;
use protocol::{MutationApplyError, MutationApplyResult, MutationDiff};
use semio_s_artifact_stdio_contract::deserialize_double_option;
use std::borrow::Cow;

#[path = "🌿️patch-view/🦀️.rs"]
mod patch_view;
pub use patch_view::{XmlPatchNode, XmlPatchView};

#[path = "retained-splice.rs"]
pub mod retained_splice;
#[path = "retained-children-source.rs"]
pub mod retained_children_source;
#[path = "retained-children-clone.rs"]
pub mod retained_children_clone;
pub mod retained_added {
    //! 🪡 Source-bound staging of one authored XML child addition.
    use super::{XmlChildrenDiff,XmlNode};
    use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetainedWorkOutcome,RetirementDemand,ValueError,retained_clone::{RetainedCloneRef,retained_clone_grant_admits}};
    use std::mem::size_of;

    /// 📦 Binds one authored addition to the retained XML diff that owns it.
    pub struct RetainedXmlAddedNodeFrame{identity:(u64,usize,usize,usize),ordinal:usize}
    impl RetainedXmlAddedNodeFrame{
        /// 📏 Quotes the fixed source identity and addition ordinal.
        pub fn birth_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<Self>>(),depth:1,..Default::default()}}
        /// ⛽ Quotes validation and placement of the fixed source witness.
        pub const fn birth_work()->u64{1}
        /// 🎟️ Captures the exact authored diff source and ordinal under one funded frame birth.
        pub fn receive(diff:RetainedCloneRef<'_,XmlChildrenDiff>,ordinal:usize,output:&mut Option<Self>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
            let before=effect.performed_work();let result=(||{
                if output.is_some(){return Err(ValueError::invariant("XML addition frame output occupied"));}
                let demand=Self::birth_demand();let work=Self::birth_work();
                if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<work{return Ok(None);}
                if !effect.performed(work)?{return Ok(None);}
                if diff.get().added.get(ordinal).is_none(){return Err(ValueError::invariant("XML authored addition absent"));}
                *output=Some(Self{identity:diff.reference_identity(),ordinal});
                Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
            })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
        }
        /// 📏 Quotes the typed, source-preserving projection for the authored XML node.
        pub fn projection_demand()->RetirementDemand{RetainedCloneRef::<XmlChildrenDiff>::projection_demand::<XmlNode>()}
        /// ⛽ Quotes the real projection plus one indexed accessor.
        pub fn projection_work()->Result<u64,ValueError>{RetainedCloneRef::<XmlChildrenDiff>::projection_work_demand(1)}
        /// 🔎 Projects the exact original added node without cloning its subtree.
        pub fn project<'a>(&self,diff:RetainedCloneRef<'a,XmlChildrenDiff>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<(RetainedCloneRef<'a,XmlNode>,RetainedCloneProgress)>>{
            let before=effect.performed_work();let result=(||{
                let demand=Self::projection_demand();let work=Self::projection_work()?;
                if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<work{return Ok(None);}
                if !effect.performed(work)?{return Ok(None);}
                if diff.reference_identity()!=self.identity||diff.get().added.get(self.ordinal).is_none(){return Err(ValueError::invariant("XML authored addition source changed"));}
                let turn=diff.project_paid(self.ordinal,1,work,effect.grant(),|source|RetainedWorkOutcome{result:Ok(&source.added[self.ordinal].item),work:1});
                if turn.work!=u128::from(work){return Err(ValueError::invariant("XML authored projection work changed"));}turn.result
            })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
        }
        /// 📏 Quotes the terminal inline frame return.
        pub fn retirement_demand()->RetirementDemand{RetirementDemand{copy_bytes:size_of::<Option<Self>>(),depth:1,..Default::default()}}
        /// ♻️ Releases the fixed source witness under the caller’s original effect.
        pub fn retire(output:&mut Option<Self>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
            let before=effect.performed_work();let result=(||{
                if output.is_none(){return Ok(None);}
                let demand=Self::retirement_demand();if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?==0{return Ok(None);}
                if !effect.performed(1)?{return Ok(None);}*output=None;Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
            })();RetainedWorkOutcome{result,work:effect.performed_work()-before}
        }
    }
}

#[path = "retained-clone-removal.rs"]
pub mod retained_clone_removal;

#[path = "🪞️identity/🦀️.rs"]
mod identity;

//#region 🔖️Diff
/// 🔺️ Diff for `stdio.xml`.
#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, ArtifactSchema, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
#[artifact_schema(id = "s.stdio.xml.diff")]
pub struct XmlDiff {
    /// 🧭 Logical document-prolog nodes.
    #[state(artifact)]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub prolog: Option<Vec<XmlNode>>,
    /// 🧹 Logical document-epilog nodes.
    #[state(artifact)]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub epilog: Option<Vec<XmlNode>>,
    /// 🏳️ Tri-state: `None` = unchanged, `Some(None)` = declaration removed, `Some(Some(d))` = set.
    #[state(artifact)]
    #[value(default, skip_serializing_if = "Option::is_none", deserialize_with = "deserialize_double_option")]
    pub declaration: Option<Option<XmlDeclaration>>,
    /// 📜️ Tri-state: `None` = unchanged, `Some(None)` = doctype removed, `Some(Some(s))` = set.
    #[state(artifact)]
    #[value(default, skip_serializing_if = "Option::is_none", deserialize_with = "deserialize_double_option")]
    pub doctype: Option<Option<XmlDoctype>>,
    /// 🌳 `None` = root subtree unchanged; `Some(diff)` = the root changed (recursive, possibly
    /// down to a deeply nested leaf via `diff_at_path`, or a wholesale `Replace` incl. root
    /// presence/absence itself).
    #[state(artifact)]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub root: Option<XmlNodeDiff>,
}
//#endregion 🔖️Diff

//#region 🔖️NodeDiff
/// 🌳 Recursive per-node diff, shaped like the `XmlNode` it targets.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(tag = "kind", rename_all = "camelCase")]
pub enum XmlNodeDiff {
    Element(XmlElementDiff),
    Text {
        #[value(default, skip_serializing_if = "Option::is_none")]
        text: Option<String>,
    },
    /// 🔁 Wholesale node replace -- used when the node's KIND changes (e.g. `Text` -> `Element`,
    /// or either endpoint is `CData`/`Comment`/`ProcessingInstruction`, none of which get their
    /// own structural diff shape since real documents mutate their *content* far more often than
    /// they flip a text node into a comment) and, uniquely at the document ROOT, to express root
    /// presence/absence itself (`node: None` = root removed; deliberately `Option<XmlNode>`
    /// rather than a bare `XmlNode` for exactly this reason -- children never need `None` here
    /// since removing a child goes through the owning `XmlChildrenDiff.removed`, not `Replace`).
    Replace {
        node: Option<XmlNode>,
    },
}

/// 🏷️ Per-element diff.
#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct XmlElementDiff {
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub attributes: Option<XmlAttributesDiff>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub children: Option<XmlChildrenDiff>,
}

/// 🏷️ Name-keyed, ORDER-preserving attribute triple. Deliberately a Vec-based triple (not a
/// `HashMap`) -- XML attribute order is not semantically meaningful per the spec but IS
/// significant for byte-preserving round-trips; `order` is the sole final placement authority.
#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct XmlAttributesDiff {
    /// 🧭 Complete final attribute identity order for every nonempty edit.
    #[value(default, skip_serializing_if = "Vec::is_empty")]
    pub order: Vec<String>,
    #[value(default, skip_serializing_if = "Vec::is_empty")]
    pub removed: Vec<String>,
    #[value(default, skip_serializing_if = "Vec::is_empty")]
    pub modified: Vec<XmlAttrModified>,
    #[value(default, skip_serializing_if = "Vec::is_empty")]
    pub added: Vec<XmlAttrAdded>,
}

#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct XmlAttrModified {
    pub name: String,
    pub value: String,
}

/// ➕ The complete attribute pair authored in the added lane.
pub use crate::schema::snapshot::XmlAttr as XmlAttrAdded;

/// 🌳 Index-keyed, recursive children triple. `removed`/`modified` indices refer to BASE state
/// (descending removal order on apply); `added` indices refer to FINAL state (ascending insert).
#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct XmlChildrenDiff {
    #[value(default, skip_serializing_if = "Vec::is_empty")]
    pub removed: Vec<usize>,
    #[value(default, skip_serializing_if = "Vec::is_empty")]
    pub modified: Vec<XmlChildModified>,
    #[value(default, skip_serializing_if = "Vec::is_empty")]
    pub added: Vec<XmlChildAdded>,
}

impl XmlChildrenDiff {
    /// 🧩️ Validates all addressed children, then returns the edited copy of an embedded XML fragment; `children` is never touched.
    pub fn apply_children(&self, children: &[XmlNode]) -> MutationApplyResult<Vec<XmlNode>> {
        validate_xml_children(children, self)?;
        Ok(apply_children_diff(children, self))
    }

    /// ↩️ Restores the exact previous fragment after this diff is applied.
    pub fn inverse(&self, base: &[XmlNode]) -> Self {
        inverse_children_diff(base, self)
    }

    /// 🔗️ Composes the next fragment edit into this edit.
    pub fn absorb(&mut self, next: Self) {
        *self = absorb_children_rows(std::mem::take(self), &next);
    }


}

#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct XmlChildModified {
    pub index: usize,
    pub diff: XmlNodeDiff,
}

#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct XmlChildAdded {
    pub index: usize,
    pub item: XmlNode,
}
//#endregion 🔖️NodeDiff

//#region 🔖️DiffAtPath
/// 🧭️ Lowers a `leaf` diff targeting the node addressed by `path` (a chain of child indices from
/// the document root -- mirrors `crate::schema::mutations::XmlNodePath`, kept as a
/// bare `&[usize]` here so this module never needs to depend on the mutations module) into a full
/// `XmlDiff` by nesting it through `XmlChildModified` entries from the root down to that depth.
/// `path == []` addresses the root itself, so `leaf` becomes `XmlDiff.root` directly.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn diff_at_path(path: &[usize], leaf: XmlNodeDiff) -> XmlDiff {
    let mut node_diff = leaf;
    for &index in path.iter().rev() {
        node_diff = XmlNodeDiff::Element(XmlElementDiff { name: None, attributes: None, children: Some(XmlChildrenDiff { removed: Vec::new(), modified: vec![XmlChildModified { index, diff: node_diff }], added: Vec::new() }) });
    }
    XmlDiff { prolog: None, epilog: None, declaration: None, doctype: None, root: Some(node_diff) }
}
//#endregion 🔖️DiffAtPath

//#region 🔖️Apply
impl XmlDiff {
    /// 🏗️ Validates the diff and constructs a document directly from its borrowed predecessor.
    pub fn stage_document(&self, doc: &XmlDocument, _capability: protocol::ApplyCapability) -> MutationApplyResult<XmlDocument> {
        self.validate_document(doc)?;
        Ok(XmlDocument {
            root: match &self.root { Some(diff) => apply_root_diff(doc.root.as_ref(), diff), None => doc.root.clone() },
            prolog: self.prolog.as_ref().unwrap_or(&doc.prolog).clone(),
            epilog: self.epilog.as_ref().unwrap_or(&doc.epilog).clone(),
            declaration: self.declaration.as_ref().unwrap_or(&doc.declaration).clone(),
            doctype: self.doctype.as_ref().unwrap_or(&doc.doctype).clone(),
        })
    }

    /// ↩️ Builds the inverse directly from the affected fields of the borrowed document.
    pub fn inverse_document(&self, base: &XmlDocument) -> Self {
        XmlDiff {
            prolog: self.prolog.as_ref().map(|_| base.prolog.clone()),
            epilog: self.epilog.as_ref().map(|_| base.epilog.clone()),
            declaration: self.declaration.as_ref().map(|_| base.declaration.clone()),
            doctype: self.doctype.as_ref().map(|_| base.doctype.clone()),
            root: self.root.as_ref().map(|d| inverse_node_diff(base.root.as_ref(), d)),
        }
    }

    /// 🛡️ Checks a sparse document edit against its actual predecessor without applying it.
    pub fn validate_document(&self, doc: &XmlDocument) -> MutationApplyResult<()> {
        if let Some(root) = &self.root { validate_xml_node(doc.root.as_ref(), root)?; }
        validate_xml_boundary_parts(
            self.declaration.as_ref().unwrap_or(&doc.declaration).as_ref(),
            self.prolog.as_deref().unwrap_or(&doc.prolog),
            self.doctype.as_ref().unwrap_or(&doc.doctype).as_ref(),
            self.epilog.as_deref().unwrap_or(&doc.epilog),
        ).map_err(|detail| MutationApplyError::new("mutation.apply.invalid-document-boundary", detail))
    }
}

impl MutationDiff<XmlSnapshot> for XmlDiff {}

impl protocol::ColdMutationDiff<XmlSnapshot> for XmlDiff {
    fn absorb(&mut self, other: Self) {
        if other.prolog.is_some() {
            self.prolog = other.prolog;
        }
        if other.epilog.is_some() {
            self.epilog = other.epilog;
        }
        if other.declaration.is_some() {
            self.declaration = other.declaration;
        }
        if other.doctype.is_some() {
            self.doctype = other.doctype;
        }
        self.root = match (self.root.take(), other.root) {
            (None, b) => b,
            (a, None) => a,
            (Some(a), Some(b)) => Some(absorb_node_rows(a, b)),
        };
    }

    fn apply(&self, unpublished: &mut XmlSnapshot, _capability: protocol::ApplyCapability) -> MutationApplyResult<()> {
        let doc = &mut unpublished.doc;
        self.validate_document(doc)?;
        if let Some(prolog) = &self.prolog {
            doc.prolog.clone_from(prolog);
        }
        if let Some(epilog) = &self.epilog {
            doc.epilog.clone_from(epilog);
        }
        if let Some(declaration) = &self.declaration {
            doc.declaration.clone_from(declaration);
        }
        if let Some(doctype) = &self.doctype {
            doc.doctype.clone_from(doctype);
        }
        if let Some(node_diff) = &self.root {
            doc.root = apply_root_diff(doc.root.as_ref(), node_diff);
        }
        Ok(())
    }
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn validate_xml_node(current: Option<&XmlNode>, diff: &XmlNodeDiff) -> MutationApplyResult<()> {
    match diff {
        XmlNodeDiff::Replace { .. } => Ok(()),
        XmlNodeDiff::Text { .. } => match current {
            Some(XmlNode::Text { .. }) => Ok(()),
            Some(_) => Err(MutationApplyError::new("mutation.apply.kind-mismatch", "text diff targets a non-text node")),
            None => Err(MutationApplyError::new("mutation.apply.missing-target", "text diff targets a missing root")),
        },
        XmlNodeDiff::Element(element) => match current {
            Some(XmlNode::Element { attrs, children, .. }) => {
                if let Some(attributes) = &element.attributes {
                    validate_xml_attrs(attrs, attributes)?;
                }
                if let Some(children_diff) = &element.children {
                    validate_xml_children(children, children_diff)?;
                }
                Ok(())
            }
            Some(_) => Err(MutationApplyError::new("mutation.apply.kind-mismatch", "element diff targets a non-element node")),
            None => Err(MutationApplyError::new("mutation.apply.missing-target", "element diff targets a missing root")),
        },
    }
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn validate_xml_attrs(base: &[XmlAttr], diff: &XmlAttributesDiff) -> MutationApplyResult<()> {
    if diff.removed.is_empty() && diff.modified.is_empty() && diff.added.is_empty() && diff.order.is_empty() {
        return Ok(());
    }
    for (position, name) in diff.removed.iter().enumerate() {
        if !base.iter().any(|attr| attr.name == *name) {
            return Err(MutationApplyError::new("mutation.apply.missing-target", "attribute removal target does not exist"));
        }
        if diff.removed[..position].contains(name) {
            return Err(MutationApplyError::new("mutation.apply.duplicate-target", "attribute removal target is repeated"));
        }
    }
    for (position, modified) in diff.modified.iter().enumerate() {
        if !base.iter().any(|attr| attr.name == modified.name) {
            return Err(MutationApplyError::new("mutation.apply.missing-target", "attribute modification target does not exist"));
        }
        if diff.removed.contains(&modified.name) || diff.modified[..position].iter().any(|candidate| candidate.name == modified.name) {
            return Err(MutationApplyError::new("mutation.apply.conflicting-target", "attribute modification target conflicts or repeats"));
        }
    }
    let final_len = base.len() - diff.removed.len() + diff.added.len();
    for (position, added) in diff.added.iter().enumerate() {
        if (base.iter().any(|attr| attr.name == added.name) && !diff.removed.contains(&added.name)) || diff.added[..position].iter().any(|candidate| candidate.name == added.name) || diff.modified.iter().any(|candidate| candidate.name == added.name) {
            return Err(MutationApplyError::new("mutation.apply.duplicate-target", "attribute addition target is invalid or conflicting"));
        }
    }
    let expected: std::collections::HashSet<&str> = base.iter().filter(|attr| !diff.removed.contains(&attr.name)).map(|attr| attr.name.as_str()).chain(diff.added.iter().map(|attr| attr.name.as_str())).collect();
    let ordered: std::collections::HashSet<&str> = diff.order.iter().map(String::as_str).collect();
    if diff.order.len() != final_len || ordered.len() != final_len || ordered != expected {
        return Err(MutationApplyError::new("mutation.apply.invalid-order", "attribute order must name every final identity exactly once"));
    }
    Ok(())
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
//#region 🔖️ChildCoordinateAdmission
/// 🧭 One coordinate action or an authored modification awaiting recursive validation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum XmlChildCoordinateStep {
    Pending,
    Progress,
    Preflight(usize),
    Complete,
}

#[derive(Clone, Copy)]
enum XmlChildCoordinatePhase { Removed, Modified, Added, Complete }

/// 🧮 Resumes authored-order child coordinate checks; its sets do not yet have retained allocation admission.
pub struct XmlChildCoordinateCursor<'a> {
    base_len: usize,
    diff: &'a XmlChildrenDiff,
    phase: XmlChildCoordinatePhase,
    position: usize,
    pending: bool,
    removed: std::collections::HashSet<usize>,
    modified: std::collections::HashSet<usize>,
    added: std::collections::HashSet<usize>,
}

impl<'a> XmlChildCoordinateCursor<'a> {
    /// 🪢 Binds coordinate checks to one immutable diff and base length.
    pub fn new(base_len: usize, diff: &'a XmlChildrenDiff) -> Self {
        Self { base_len, diff, phase: XmlChildCoordinatePhase::Removed, position: 0, pending: false, removed: Default::default(), modified: Default::default(), added: Default::default() }
    }

    /// ⛽ Checks at most one authored coordinate, or repeats a modification preflight until accepted.
    pub fn step(&mut self, work: u64) -> MutationApplyResult<XmlChildCoordinateStep> {
        if work == 0 { return Ok(XmlChildCoordinateStep::Pending); }
        if self.pending { return Ok(XmlChildCoordinateStep::Preflight(self.position)); }
        let base_len = self.base_len;
        let diff = self.diff;
        loop {
            match self.phase {
                XmlChildCoordinatePhase::Removed if self.position == diff.removed.len() => { self.phase = XmlChildCoordinatePhase::Modified; self.position = 0; }
                XmlChildCoordinatePhase::Removed => {
                    let index = diff.removed[self.position];
                    if index >= base_len { return Err(MutationApplyError::new("mutation.apply.missing-target", "child removal target does not exist")); }
                    if !self.removed.insert(index) { return Err(MutationApplyError::new("mutation.apply.duplicate-target", "child removal target is repeated")); }
                    self.position += 1;
                    return Ok(XmlChildCoordinateStep::Progress);
                }
                XmlChildCoordinatePhase::Modified if self.position == diff.modified.len() => { self.phase = XmlChildCoordinatePhase::Added; self.position = 0; }
                XmlChildCoordinatePhase::Modified => {
                    let entry = &diff.modified[self.position];
                    if entry.index >= base_len { return Err(MutationApplyError::new("mutation.apply.missing-target", "child modification target does not exist")); }
                    if self.removed.contains(&entry.index) { return Err(MutationApplyError::new("mutation.apply.conflicting-target", "child modification targets a removed node")); }
                    if self.modified.contains(&entry.index) { return Err(MutationApplyError::new("mutation.apply.duplicate-target", "child modification target is repeated")); }
                    if matches!(&entry.diff, XmlNodeDiff::Replace { node: None }) { return Err(MutationApplyError::new("mutation.apply.invalid-replacement", "child replacement requires a node; removal uses the removed collection")); }
                    self.modified.insert(entry.index);
                    self.pending = true;
                    return Ok(XmlChildCoordinateStep::Preflight(self.position));
                }
                XmlChildCoordinatePhase::Added if self.position == diff.added.len() => { self.phase = XmlChildCoordinatePhase::Complete; }
                XmlChildCoordinatePhase::Added => {
                    let index = diff.added[self.position].index;
                    let final_len = base_len - self.removed.len() + diff.added.len();
                    if index >= final_len || !self.added.insert(index) { return Err(MutationApplyError::new("mutation.apply.invalid-index", "child addition position is invalid or repeated")); }
                    self.position += 1;
                    return Ok(XmlChildCoordinateStep::Progress);
                }
                XmlChildCoordinatePhase::Complete => return Ok(XmlChildCoordinateStep::Complete),
            }
        }
    }

    /// ✅ Advances only after the caller has successfully validated the pending nested modification.
    pub fn accept_preflight(&mut self) {
        assert!(self.pending, "child coordinate preflight is not pending");
        self.pending = false;
        self.position += 1;
    }
}
//#endregion 🔖️ChildCoordinateAdmission

fn validate_xml_children(base: &[XmlNode], diff: &XmlChildrenDiff) -> MutationApplyResult<()> {
    let mut cursor = XmlChildCoordinateCursor::new(base.len(), diff);
    loop {
        match cursor.step(1)? {
            XmlChildCoordinateStep::Preflight(ordinal) => {
                let entry = &diff.modified[ordinal];
                validate_xml_node(Some(&base[entry.index]), &entry.diff).map_err(|error| error.under(vec!["modified".to_string(), entry.index.to_string()]))?;
                cursor.accept_preflight();
            }
            XmlChildCoordinateStep::Complete => return Ok(()),
            XmlChildCoordinateStep::Progress | XmlChildCoordinateStep::Pending => {}
        }
    }
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn apply_root_diff(current: Option<&XmlNode>, diff: &XmlNodeDiff) -> Option<XmlNode> {
    match diff {
        XmlNodeDiff::Replace { node } => node.clone(),
        _ => current.map(|n| apply_node_diff(n, diff)),
    }
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn apply_node_diff(node: &XmlNode, diff: &XmlNodeDiff) -> XmlNode {
    match diff {
        XmlNodeDiff::Replace { node: replacement } => replacement.clone().unwrap_or_else(|| node.clone()),
        XmlNodeDiff::Text { text } => match node {
            XmlNode::Text { text: current } => XmlNode::Text { text: text.clone().unwrap_or_else(|| current.clone()) },
            other => other.clone(),
        },
        XmlNodeDiff::Element(element_diff) => match node {
            XmlNode::Element { name, attrs, children } => XmlNode::Element {
                name: element_diff.name.clone().unwrap_or_else(|| name.clone()),
                attrs: match &element_diff.attributes {
                    Some(attrs_diff) => apply_attrs_diff(attrs, attrs_diff),
                    None => attrs.clone(),
                },
                children: match &element_diff.children {
                    Some(children_diff) => apply_children_diff(children, children_diff),
                    None => children.clone(),
                },
            },
            other => other.clone(),
        },
    }
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn apply_attrs_diff(attrs: &[XmlAttr], diff: &XmlAttributesDiff) -> Vec<XmlAttr> {
    if diff.removed.is_empty() && diff.modified.is_empty() && diff.added.is_empty() && diff.order.is_empty() {
        return attrs.to_vec();
    }
    let mut values: std::collections::HashMap<String, String> = attrs.iter().filter(|attr| !diff.removed.contains(&attr.name)).map(|attr| (attr.name.clone(), attr.value.clone())).collect();
    for entry in &diff.modified {
        values.insert(entry.name.clone(), entry.value.clone());
    }
    for entry in &diff.added {
        values.insert(entry.name.clone(), entry.value.clone());
    }
    diff.order.iter().map(|name| XmlAttr { name: name.clone(), value: values.remove(name).expect("validated attribute identity order") }).collect()
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn apply_children_diff(children: &[XmlNode], diff: &XmlChildrenDiff) -> Vec<XmlNode> {
    let mut out: Vec<_> = children.iter().map(Cow::Borrowed).collect();
    for edit in &diff.modified {
        if let Some(node) = out.get_mut(edit.index) {
            *node = Cow::Owned(apply_node_diff(node.as_ref(), &edit.diff));
        }
    }
    for index in semio_s_artifact_stdio_contract::ordered_unique_descending(&diff.removed) {
        if index < out.len() {
            out.remove(index);
        }
    }
    let mut additions: Vec<_> = diff.added.iter().collect();
    additions.sort_by_key(|added| added.index);
    for added in additions {
        out.insert(added.index.min(out.len()), Cow::Borrowed(&added.item));
    }
    out.into_iter().map(Cow::into_owned).collect()
}
//#endregion 🔖️Apply

//#region 🔖️DiffAlgebra
impl DiffAlgebra<XmlSnapshot> for XmlDiff {
    fn is_empty(&self) -> bool {
        self.prolog.is_none() && self.epilog.is_none() && self.declaration.is_none() && self.doctype.is_none() && self.root.is_none()
    }
}

impl protocol::ColdDiffAlgebra<XmlSnapshot> for XmlDiff {
    fn inverse(&self, base: &XmlSnapshot) -> Self {
        self.inverse_document(&base.doc)
    }
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn inverse_node_diff(current: Option<&XmlNode>, diff: &XmlNodeDiff) -> XmlNodeDiff {
    match diff {
        XmlNodeDiff::Replace { .. } => XmlNodeDiff::Replace { node: current.cloned() },
        XmlNodeDiff::Text { .. } => match current {
            Some(XmlNode::Text { text }) => XmlNodeDiff::Text { text: Some(text.clone()) },
            Some(other) => XmlNodeDiff::Replace { node: Some(other.clone()) },
            None => XmlNodeDiff::Replace { node: None },
        },
        XmlNodeDiff::Element(element_diff) => match current {
            Some(XmlNode::Element { name, attrs, children }) => XmlNodeDiff::Element(XmlElementDiff {
                name: element_diff.name.as_ref().map(|_| name.clone()),
                attributes: element_diff.attributes.as_ref().map(|ad| inverse_attrs_diff(attrs, ad)),
                children: element_diff.children.as_ref().map(|cd| inverse_children_diff(children, cd)),
            }),
            Some(other) => XmlNodeDiff::Replace { node: Some(other.clone()) },
            None => XmlNodeDiff::Replace { node: None },
        },
    }
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn inverse_attrs_diff(base_attrs: &[XmlAttr], diff: &XmlAttributesDiff) -> XmlAttributesDiff {
    let removed: Vec<String> = diff.added.iter().map(|a| a.name.clone()).collect();
    let mut modified = Vec::new();
    for m in &diff.modified {
        if let Some(original) = base_attrs.iter().find(|a| a.name == m.name) {
            modified.push(XmlAttrModified { name: original.name.clone(), value: original.value.clone() });
        }
    }
    let mut added = Vec::new();
    for name in &diff.removed {
        if let Some(idx) = base_attrs.iter().position(|a| &a.name == name) {
            let original = &base_attrs[idx];
            added.push(XmlAttrAdded { name: original.name.clone(), value: original.value.clone() });
        }
    }
    XmlAttributesDiff { removed, modified, added, order: base_attrs.iter().map(|attr| attr.name.clone()).collect() }
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn inverse_children_diff(base_children: &[XmlNode], diff: &XmlChildrenDiff) -> XmlChildrenDiff {
    let removed: Vec<usize> = diff.added.iter().map(|a| a.index).collect();
    let mut modified = Vec::new();
    for m in &diff.modified {
        if let Some(original) = base_children.get(m.index) {
            let next_index = transform_index(m.index, &diff.removed, &diff.added);
            modified.push(XmlChildModified { index: next_index, diff: inverse_node_diff(Some(original), &m.diff) });
        }
    }
    let mut added = Vec::new();
    for &idx in &diff.removed {
        if let Some(original) = base_children.get(idx) {
            added.push(XmlChildAdded { index: idx, item: original.clone() });
        }
    }
    added.sort_by_key(|a| a.index);
    XmlChildrenDiff { removed, modified, added }
}

//#endregion 🔖️DiffAlgebra

//#region 🔖️Absorb
/// 🧮️ Sequential-coalesce absorb per the recipe's normative algorithm (base-free index-transport
/// over `d1`'s removed/added): `transform_index` maps a base-side index through `d1`'s own
/// removed/added to the position it ends up at once `d1` has been applied -- used both to
/// translate `d2`'s references into `d1`'s vocabulary and, in `inverse_children_diff` above, to
/// translate a `modified` entry's base index into its position in the post-apply state.
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn transform_index(idx: usize, removed: &[usize], added: &[XmlChildAdded]) -> usize {
    let removed_before = removed.iter().filter(|&&r| r < idx).count();
    let pos = idx - removed_before;
    let mut order: Vec<usize> = added.iter().map(|a| a.index).collect();
    order.sort_unstable();
    let mut shift = 0usize;
    for target in order {
        if target <= pos + shift {
            shift += 1;
        } else {
            break;
        }
    }
    pos + shift
}

/// 🏷️ The origin of an intermediate child used by the second diff.
enum ChildOrigin {
    Base(usize),
    Added(usize),
}

struct SparseChildOrigins<'a> { base_len: usize, removed: &'a [usize], added: &'a [(usize, usize)] }

impl SparseChildOrigins<'_> {
    fn origin(&self, index: usize) -> Option<ChildOrigin> {
        let len = self.base_len.checked_sub(self.removed.len())?.checked_add(self.added.len())?;
        if index >= len { return None; }
        match self.added.binary_search_by_key(&index, |entry| entry.0) {
            Ok(position) => Some(ChildOrigin::Added(self.added[position].1)),
            Err(before) => {
                let rank = index - before;
                let mut low = 0;
                let mut high = self.removed.len();
                while low < high {
                    let middle = low + (high - low) / 2;
                    if self.removed[middle] - middle <= rank { low = middle + 1; } else { high = middle; }
                }
                Some(ChildOrigin::Base(rank + low))
            },
        }
    }
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn absorb_node_rows(a: XmlNodeDiff, b: XmlNodeDiff) -> XmlNodeDiff {
    match (a, b) {
        (_, XmlNodeDiff::Replace { node: Some(n) }) => XmlNodeDiff::Replace { node: Some(n) },
        (XmlNodeDiff::Replace { node: Some(n) }, b) => XmlNodeDiff::Replace { node: Some(apply_node_diff(&n, &b)) },
        (_, XmlNodeDiff::Replace { node: None }) => XmlNodeDiff::Replace { node: None },
        (XmlNodeDiff::Replace { node: None }, _) => XmlNodeDiff::Replace { node: None },
        (XmlNodeDiff::Text { text: ta }, XmlNodeDiff::Text { text: tb }) => XmlNodeDiff::Text { text: tb.or(ta) },
        (XmlNodeDiff::Element(ea), XmlNodeDiff::Element(eb)) => XmlNodeDiff::Element(absorb_element_rows(ea, eb)),
        (_, b) => b,
    }
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn absorb_element_rows(mut a: XmlElementDiff, b: XmlElementDiff) -> XmlElementDiff {
    if b.name.is_some() {
        a.name = b.name;
    }
    a.attributes = match (a.attributes.take(), b.attributes) {
        (None, x) => x,
        (x, None) => x,
        (Some(ad), Some(bd)) => Some(absorb_attrs_rows(ad, &bd)),
    };
    a.children = match (a.children.take(), b.children) {
        (None, x) => x,
        (x, None) => x,
        (Some(ad), Some(bd)) => Some(absorb_children_rows(ad, &bd)),
    };
    a
}

/// 🔗️ Composes attribute identity changes and retains the last complete final order.
fn absorb_attrs_rows(mut a: XmlAttributesDiff, b: &XmlAttributesDiff) -> XmlAttributesDiff {
    if b.removed.is_empty() && b.modified.is_empty() && b.added.is_empty() && b.order.is_empty() {
        return a;
    }
    let a_added_names: std::collections::HashSet<String> = a.added.iter().map(|x| x.name.clone()).collect();
    let mut removed = a.removed.clone();
    let mut annihilated: Vec<String> = Vec::new();
    for name in &b.removed {
        if a_added_names.contains(name) {
            annihilated.push(name.clone());
        } else if !removed.contains(name) {
            removed.push(name.clone());
        }
    }
    a.added.retain(|x| !annihilated.contains(&x.name));
    let mut modified: Vec<XmlAttrModified> = a.modified.into_iter().filter(|m| !removed.contains(&m.name)).collect();
    for bm in &b.modified {
        if let Some(added) = a.added.iter_mut().find(|x| x.name == bm.name) {
            added.value = bm.value.clone();
            continue;
        }
        if removed.contains(&bm.name) {
            continue;
        }
        match modified.iter_mut().find(|m| m.name == bm.name) {
            Some(existing) => existing.value = bm.value.clone(),
            None => modified.push(bm.clone()),
        }
    }
    let mut added = a.added;
    for ba in &b.added {
        match added.iter_mut().find(|x| x.name == ba.name) {
            Some(existing) => {
                existing.value = ba.value.clone();
            }
            None => added.push(ba.clone()),
        }
    }
    XmlAttributesDiff { removed, modified, added, order: b.order.clone() }
}

// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
fn absorb_children_rows(d1: XmlChildrenDiff, d2: &XmlChildrenDiff) -> XmlChildrenDiff {
    let mut sorted_removed = d1.removed.clone();
    sorted_removed.sort_unstable();
    sorted_removed.dedup();
    let mut sorted_added: Vec<_> = d1.added.iter().enumerate().map(|(ordinal, added)| (added.index, ordinal)).collect();
    sorted_added.sort_unstable();
    let d1_ref_max = d1.removed.iter().copied().chain(d1.modified.iter().map(|m| m.index)).max();
    let required = d1.added.iter().map(|a| a.index).chain(d2.removed.iter().copied()).chain(d2.modified.iter().map(|m| m.index)).max();
    let referenced = d1_ref_max.map_or(0, |index| index.checked_add(1).expect("index exceeds representable child length"));
    let needed = required.map_or(0, |index| index.checked_add(1).expect("index exceeds representable child length"));
    let synthetic_base = if needed > sorted_added.len() {
        (needed - sorted_added.len()).checked_add(d1.removed.len()).expect("child length overflow").max(referenced)
    } else {
        referenced
    };
    if sorted_added.windows(2).any(|entries| entries[0].0 == entries[1].0) {
        let surviving = synthetic_base - sorted_removed.len();
        let mut final_added = Vec::with_capacity(sorted_added.len());
        for (index, ordinal) in sorted_added {
            let at = index.min(surviving + final_added.len());
            let before = final_added.partition_point(|entry: &(usize, usize)| entry.0 < at);
            for (position, _) in &mut final_added[before..] { *position += 1; }
            final_added.insert(before, (at, ordinal));
        }
        sorted_added = final_added;
    }
    let mid = SparseChildOrigins { base_len: synthetic_base, removed: &sorted_removed, added: &sorted_added };

    let mut removed = d1.removed.clone();
    let mut modified = d1.modified.clone();
    let mut working_added = d1.added;
    let mut annihilated: std::collections::HashSet<usize> = std::collections::HashSet::new();

    for &r2 in &d2.removed {
        match mid.origin(r2).as_ref() {
            Some(ChildOrigin::Base(bi)) => {
                if !removed.contains(bi) {
                    removed.push(*bi);
                }
                modified.retain(|m| &m.index != bi);
            }
            Some(ChildOrigin::Added(k)) => {
                annihilated.insert(*k);
            }
            None => {}
        }
    }
    for m2 in &d2.modified {
        match mid.origin(m2.index).as_ref() {
            Some(ChildOrigin::Base(bi)) => {
                if removed.contains(bi) {
                    continue;
                }
                match modified.iter_mut().find(|m| &m.index == bi) {
                    Some(existing) => existing.diff = absorb_node_rows(existing.diff.clone(), m2.diff.clone()),
                    None => modified.push(XmlChildModified { index: *bi, diff: m2.diff.clone() }),
                }
            }
            Some(ChildOrigin::Added(k)) => {
                if annihilated.contains(k) {
                    continue;
                }
                if let Some(add) = working_added.get_mut(*k) {
                    add.item = apply_node_diff(&add.item, &m2.diff);
                }
            }
            None => {}
        }
    }

    let mut added = Vec::new();
    for (k, add) in working_added.into_iter().enumerate() {
        if annihilated.contains(&k) {
            continue;
        }
        let final_index = transform_index(add.index, &d2.removed, &d2.added);
        added.push(XmlChildAdded { index: final_index, item: add.item });
    }
    for a2 in &d2.added {
        added.push(a2.clone());
    }
    added.sort_by_key(|a| a.index);

    XmlChildrenDiff { removed, modified, added }
}
//#endregion 🔖️Absorb



//#region 🔖️HandcraftedDiffCodec
/// 🧪️ F6: hand-rolled `protocol::DiffCodec` for `XmlDiff` — adapted from `🎨️svg`'s own hand-rolled
/// `SvgDiff` codec (F6-PILOT), which itself builds on this file's `XmlNodeDiff` shape. Same grammar
/// style `GifDiff`/`SvgDiff` use (bracket-depth-aware split, hex for strings/bytes, `[0]`/`[1,x]`
/// for `Option<T>`). Primitives duplicated here (not imported from svg — different artifact, svg's
/// copies are `pub(crate)` to svg's own crate-visibility scope, not reachable from `📰️xml`) but
/// marked `pub(crate)` in THIS file so `📰️xml`'s own `🧬️mutations/component.rs` can reuse them for
/// its hand-rolled `OpText`/`OpBinary` (same intra-artifact reuse pattern svg uses).
//#region 🔖️Primitives















//#region 🔖️BinaryPrimitives




//#endregion 🔖️BinaryPrimitives
//#endregion 🔖️Primitives

//#region 🔖️XmlValueCodecs















//#region 🔖️XmlValueBinaryCodecs






//#endregion 🔖️XmlValueBinaryCodecs
//#endregion 🔖️XmlValueCodecs

//#region 🔖️DiffValueCodecs








//#region 🔖️DiffValueBinaryCodecs








//#endregion 🔖️DiffValueBinaryCodecs
//#endregion 🔖️DiffValueCodecs

//#region 🔖️TopLevel




//#endregion 🔖️TopLevel
//#endregion 🔖️HandcraftedDiffCodec

//#region 🔖️DemoCases
/// 🧪️ P2-FG1: representative `XmlDiff` values built declaratively (both top-level tri-states, the recursive `Element`/`Text`/`Replace`
/// `XmlNodeDiff` tree, attribute add/remove/modify, nested child add/remove/modify) — the single source of truth reused by
/// `diff_codec_text_binary_roundtrip_law` below AND by `⚙️engine/🦀️.rs`'s `diff_grammar_conformance_law`/`protocol_walk_law`
/// conformance tests.
#[cfg(any(test, feature = "testkit"))]
// 🚫️async: E1 pure codec/computation helper (file verified I/O-free, consumed via Fn-bound combinator/Display) — see R9
pub fn demo_diff_cases() -> Vec<XmlDiff> {
    let element = XmlElementDiff {
        name: Some("root2".into()),
        attributes: Some(XmlAttributesDiff {
            order: vec!["height".into(), "x".into()],
            removed: vec!["width".into()],
            modified: vec![XmlAttrModified { name: "x".into(), value: "1".into() }],
            added: vec![XmlAttrAdded { name: "height".into(), value: "30".into() }],
        }),
        children: Some(XmlChildrenDiff {
            removed: vec![0],
            modified: vec![XmlChildModified { index: 1, diff: XmlNodeDiff::Text { text: Some("hi".into()) } }],
            added: vec![XmlChildAdded { index: 0, item: XmlNode::CData { text: "raw".into() } }],
        }),
    };
    vec![
        XmlDiff::default(),
        XmlDiff {
            prolog: Some(vec![XmlNode::Comment { text: " c ".into() }]),
            epilog: Some(Vec::new()),
            declaration: Some(Some(XmlDeclaration { version: "1.0".into(), encoding: Some("UTF-8".into()), standalone: Some(true), quote: XmlQuote::Single })),
            doctype: Some(Some(XmlDoctype { name: "root".into(), ..Default::default() })),
            root: Some(XmlNodeDiff::Element(element)),
        },
        XmlDiff { doctype: Some(None), root: Some(XmlNodeDiff::Replace { node: None }), ..Default::default() },
    ]
}
//#endregion 🔖️DemoCases

//#region 🧪️Tests

//#endregion 🧪️Tests
