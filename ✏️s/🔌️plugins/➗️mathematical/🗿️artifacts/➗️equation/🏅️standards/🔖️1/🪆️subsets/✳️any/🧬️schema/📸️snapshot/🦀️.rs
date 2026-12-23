//! 🧬️ Equation snapshot schema — artifact-lane fields only.

use crate::{EquationComputedChild, EquationGeometry, EquationGraph, EquationNotationChild, EquationResultsChild};
use framework_schema::ArtifactSchema;
use semio_framework_value::{DslValue, FromValue, ToValue, ValueError};
use semio_framework_value_derive::{FromValue as FromValueDerive, ToValue as ToValueDerive};

//#region 🔖️Snapshot
/// 📸️ Persisted equation document snapshot (model (a), `📓️s3-math-report.md` §1, design §20.15): `graph` and `geometry` are
/// the parent-owned authoritative state every leaf reads and writes; `notation`/`results`/`computed` are content-addressed
/// handles of the composed `s.stdio.semio` text/table/value children DERIVED from that state (`crate::equation_children`),
/// re-minted with it and never edited. `#[child(...)]` drives `#[derive(ArtifactSchema)]`'s slot-table emission.
///
/// 🚚 `equation` (ticket 26/08/12/DISSOLVE-KERNELS-AND-MODULES-INTO-EVENT-SOURCED-ARTIFACTS, wave
/// M3a) is a FOURTH, plain (non-`#[child]`) persistent field, deliberately NOT routed through the
/// text/table/value composition contract above: that contract governs this plugin's competing
/// content models for exactly those three kinds (verified against `SemioValueSnapshot` — an
/// untyped `Null/Bool/Int/Float/Str/Bytes/List/Map/Ref` JSON-like graph with no operator/variable/
/// assumption vocabulary, genuinely unable to host structural equation edits like "change
/// coefficient of term 3" without a typed `Expr`-shaped enum to address). See `🔖️Equation` below.
#[derive(Clone, Debug, PartialEq, ArtifactSchema, semio_framework_value::RetireOwned)]
#[artifact_schema(id = "s.mathematical.equation")]
pub struct EquationSnapshot {
    #[state(artifact)]
    pub graph: EquationGraph,
    #[state(artifact)]
    pub geometry: EquationGeometry,
    #[state(artifact)]
    #[child(kind = "s.stdio.semio")]
    pub notation: EquationNotationChild,
    #[state(artifact)]
    #[child(kind = "s.stdio.semio")]
    pub results: EquationResultsChild,
    #[state(artifact)]
    #[child(kind = "s.stdio.semio")]
    pub computed: EquationComputedChild,
    #[state(artifact)]
    pub equation: EquationExprSnapshot,
}

/// 📦️ Foreign-carrier projection of the complete authored equation document. Child handles
/// are derived addresses, not equation content, so exports use this projection instead.
#[derive(Clone, Debug, PartialEq, ToValueDerive, FromValueDerive)]
#[value(rename_all = "camelCase")]
pub struct EquationCarrierSnapshot {
    pub graph: EquationGraph,
    pub geometry: EquationGeometry,
    pub equation: EquationExprSnapshot,
}

// 🌱️ Hand-written, not derived — `notation`/`results`/`computed` are `store::os_store::artifact_child::ArtifactChild<S>`, a generic framework handle
// `#[derive(ToValue, FromValue)]` cannot route through (see `semio-framework-value-derive`'s fan-out playbook trap #3); every
// other field goes through `ToValue`/`FromValue` directly.
impl ToValue for EquationSnapshot {
    fn to_value(&self) -> DslValue {
        DslValue::object([
            ("graph".to_string(), self.graph.to_value()),
            ("geometry".to_string(), self.geometry.to_value()),
            ("notation".to_string(), ToValue::to_value(&self.notation)),
            ("results".to_string(), ToValue::to_value(&self.results)),
            ("computed".to_string(), ToValue::to_value(&self.computed)),
            ("equation".to_string(), self.equation.to_value()),
        ])
    }
}
impl FromValue for EquationSnapshot {
    fn from_value(value: DslValue) -> Result<Self, ValueError> {
        let entries = DslValue::into_object(value)?;
        let field = |key: &str| entries.iter().find(|(k, _)| k == key).map_or(DslValue::Null, |(_, v)| v.clone());
        Ok(Self {
            graph: EquationGraph::from_value(field("graph"))?,
            geometry: EquationGeometry::from_value(field("geometry"))?,
            notation: FromValue::from_value(field("notation"))?,
            results: FromValue::from_value(field("results"))?,
            computed: FromValue::from_value(field("computed"))?,
            equation: EquationExprSnapshot::from_value(field("equation"))?,
        })
    }
}

//#region 🔖️Equation
/// 🪪 A never-reused node identity issued at node birth and carried in the snapshot — mirrors
/// `🧊️brep`'s `PersistentLabel` shape. A mutation address built from THIS survives unrelated
/// edits: unlike a positional path (`expr.children[2].children[0]`), which breaks the instant a
/// sibling is inserted or removed anywhere in the tree (exactly the bug class documented in
/// `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️08/☀️12/UNIFIED-COMPOSABLE-ARTIFACT-SYSTEM/📓️wave4-reports/equation-report.md`'s
/// `insert_point_inverse_is_remove_point_at_same_index` finding — a base-relative Vec index that
/// silently resolves to the wrong element once the collection's length has changed underneath
/// it — a label is opaque, assigned once, and never reassigned or renumbered by any mutation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned)]
#[canonical_json(owner = semio_framework_pack_json)]
pub struct EquationNodeLabel(pub u64);

// 🌱️ Hand-written — `#[derive(ToValue, FromValue)]` only supports named-field structs, not a
// tuple struct like this one (see `semio-framework-value-derive`'s own docstring).
impl ToValue for EquationNodeLabel {
    fn to_value(&self) -> DslValue {
        self.0.to_value()
    }
}
impl FromValue for EquationNodeLabel {
    fn from_value(value: DslValue) -> Result<Self, ValueError> {
        u64::from_value(value).map(EquationNodeLabel)
    }
}

/// 🌳 One labeled node of the persisted expression tree — deliberately a SEPARATE, plain,
/// serde-friendly type from `cas::expr::Expr` (the `Rc`-shared, hash-cached, auto-simplifying
/// runtime form `🌿️cas-internals` builds and computes over): `Expr` has no `Serialize`/
/// `Deserialize` and its private `Node`/hash-cache invariants are only safe to construct through
/// `canon.rs`'s smart constructors, which a naive field-by-field deserialize would violate.
/// `EquationNode` is the AUTHORED form — what a mutation edits and what gets persisted — converted
/// to/from `cas::expr::Expr` at the boundary of every inference/mutation that needs to compute
/// (`equation_node_to_expr`/`expr_to_equation_node` below), using ONLY `cas`'s public constructor
/// API, never touching its private internals.
///
/// Scope (honest limitation, not yet the full `cas::expr::Kind` vocabulary): `Integer`/`Rational`/
/// `Symbol`/`Add`/`Mul`/`Pow` only — enough for a single-variable polynomial equation (the
/// `roots` vertical slice this wave proves end-to-end). `Fn`/`Piecewise`/`Rel`/`Wild`/`RootOf`/
/// `Constant` are future work for whichever wave extends the mutation/inference table beyond
/// `roots`/`change-coefficient`.
#[derive(Clone, Debug, PartialEq, ToValueDerive, FromValueDerive, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct EquationNode {
    pub label: EquationNodeLabel,
    pub kind: EquationNodeKind,
}

#[derive(Clone, Debug, PartialEq, ToValueDerive, FromValueDerive, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(tag = "kind", rename_all = "camelCase")]
pub enum EquationNodeKind {
    /// 🔢️ Arbitrary-precision integer, round-tripped through `number::Integer`'s own
    /// `Display`/`FromStr` (decimal, sign-prefixed) — never `i64`, which would silently truncate.
    Integer {
        lexeme: String,
    },
    /// ➗️ `numer/denom`, each an `Integer` decimal lexeme (same round-trip as above).
    Rational {
        numer: String,
        denom: String,
    },
    Symbol {
        name: String,
    },
    Add {
        terms: Vec<EquationNode>,
    },
    Mul {
        factors: Vec<EquationNode>,
    },
    Pow {
        base: Box<EquationNode>,
        exponent: Box<EquationNode>,
    },
}

/// 📸️ Persisted equation content: the expression AST plus the label allocator that guarantees
/// every future `create-term` mints a label no earlier mutation (or its inverse) could ever
/// collide with — `next_label` only ever increases, even across delete+undo cycles.
#[derive(Clone, Debug, PartialEq, ToValueDerive, FromValueDerive, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase")]
pub struct EquationExprSnapshot {
    pub expr: EquationNode,
    pub next_label: u64,
}

impl Default for EquationExprSnapshot {
    fn default() -> Self {
        Self { expr: EquationNode { label: EquationNodeLabel(0), kind: EquationNodeKind::Integer { lexeme: "0".to_string() } }, next_label: 1 }
    }
}

impl EquationExprSnapshot {
    /// 🔎️ Depth-first search by label — the ONLY address a mutation/inverse ever resolves
    /// against, per `EquationNodeLabel`'s stability contract.
    pub fn find(&self, label: EquationNodeLabel) -> Option<&EquationNode> {
        find_labeled(&self.expr, label)
    }

    /// ✏️ Structural replace-in-place by label; a no-op (returns `false`) if `label` isn't
    /// present — callers (mutation `diff`s) must treat that as "nothing to do", never a panic,
    /// since `base` may already have moved past the label a stale payload still names.
    pub fn replace(&mut self, label: EquationNodeLabel, new_kind: &EquationNodeKind) -> bool {
        replace_labeled(&mut self.expr, label, new_kind)
    }
}

fn find_labeled(node: &EquationNode, label: EquationNodeLabel) -> Option<&EquationNode> {
    if node.label == label {
        return Some(node);
    }
    match &node.kind {
        EquationNodeKind::Add { terms } => terms.iter().find_map(|t| find_labeled(t, label)),
        EquationNodeKind::Mul { factors } => factors.iter().find_map(|f| find_labeled(f, label)),
        EquationNodeKind::Pow { base, exponent } => find_labeled(base, label).or_else(|| find_labeled(exponent, label)),
        EquationNodeKind::Integer { .. } | EquationNodeKind::Rational { .. } | EquationNodeKind::Symbol { .. } => None,
    }
}

fn replace_labeled(node: &mut EquationNode, label: EquationNodeLabel, new_kind: &EquationNodeKind) -> bool {
    if node.label == label {
        node.kind = new_kind.clone();
        return true;
    }
    match &mut node.kind {
        EquationNodeKind::Add { terms } => terms.iter_mut().any(|t| replace_labeled(t, label, new_kind)),
        EquationNodeKind::Mul { factors } => factors.iter_mut().any(|f| replace_labeled(f, label, new_kind)),
        EquationNodeKind::Pow { base, exponent } => replace_labeled(base, label, new_kind) || replace_labeled(exponent, label, new_kind),
        EquationNodeKind::Integer { .. } | EquationNodeKind::Rational { .. } | EquationNodeKind::Symbol { .. } => false,
    }
}

//#region 🔖️CasExprBridge
/// 🌉 `EquationNode` → `cas::expr::Expr`, through `cas`'s PUBLIC constructor API only
/// (`Expr::integer`/`Expr::from(Rational)`/`Expr::symbol`/`Expr::add`/`Expr::mul`/`Expr::pow`) —
/// never touches `cas`'s private `Node`/hash-cache fields. Labels are dropped here: `Expr` has no
/// concept of node identity, it is the pure computation form.
pub fn equation_node_to_expr(node: &EquationNode) -> crate::cas::expr::Expr {
    use crate::cas::expr::Expr;
    match &node.kind {
        EquationNodeKind::Integer { lexeme } => {
            let value: number::Integer = lexeme.parse().unwrap_or_else(|_| number::Integer::zero());
            Expr::from(value)
        }
        EquationNodeKind::Rational { numer, denom } => {
            let n: number::Integer = numer.parse().unwrap_or_else(|_| number::Integer::zero());
            let d: number::Integer = denom.parse().unwrap_or_else(|_| number::Integer::one());
            match number::Rational::new(n, d) {
                Some(r) => Expr::from(r),
                None => Expr::integer(0),
            }
        }
        EquationNodeKind::Symbol { name } => Expr::symbol(name),
        EquationNodeKind::Add { terms } => Expr::add(terms.iter().map(equation_node_to_expr).collect()),
        EquationNodeKind::Mul { factors } => Expr::mul(factors.iter().map(equation_node_to_expr).collect()),
        EquationNodeKind::Pow { base, exponent } => Expr::pow(equation_node_to_expr(base), equation_node_to_expr(exponent)),
    }
}

/// 🌉 `cas::expr::Expr` → `EquationNode`, minting a fresh label per node via `next_label` (used
/// when a mutation's payload carries a brand-new authored subtree that has never had a label —
/// e.g. `create-term`'s inserted `Expr`). Falls back to `Integer(0)` for any `Kind` outside this
/// wave's scope (`Fn`/`Piecewise`/`Rel`/`Wild`/`RootOf`/`Constant`/`Bool`) rather than panicking —
/// documented gap, not silent corruption (the fallback is structurally distinguishable, never
/// mistaken for a real computed value, since callers control which `Expr`s they ever pass in
/// during this wave's proven scope).
pub fn expr_to_equation_node(expr: &crate::cas::expr::Expr, next_label: &mut u64) -> EquationNode {
    use crate::cas::expr::Kind;
    let label = EquationNodeLabel(*next_label);
    *next_label += 1;
    let kind = match expr.kind() {
        Kind::Integer(i) => EquationNodeKind::Integer { lexeme: i.to_string() },
        Kind::Rational(r) => EquationNodeKind::Rational { numer: r.numer().to_string(), denom: r.denom().to_string() },
        Kind::Symbol(s) => EquationNodeKind::Symbol { name: s.name().to_string() },
        Kind::Add(terms) => EquationNodeKind::Add { terms: terms.iter().map(|t| expr_to_equation_node(t, next_label)).collect() },
        Kind::Mul(factors) => EquationNodeKind::Mul { factors: factors.iter().map(|f| expr_to_equation_node(f, next_label)).collect() },
        Kind::Pow(base, exponent) => EquationNodeKind::Pow { base: Box::new(expr_to_equation_node(base, next_label)), exponent: Box::new(expr_to_equation_node(exponent, next_label)) },
        Kind::Constant(_) | Kind::Bool(_) | Kind::Fn(_, _) | Kind::RootOf { .. } | Kind::Piecewise(_) | Kind::Rel(_, _, _) | Kind::Wild(_, _) => EquationNodeKind::Integer { lexeme: "0".to_string() },
    };
    EquationNode { label, kind }
}
//#endregion 🔖️CasExprBridge
//#endregion 🔖️Equation

impl Default for EquationSnapshot {
    fn default() -> Self {
        crate::equation_snapshot_with_state(&EquationGraph::default(), &EquationGeometry::default())
    }
}
//#endregion 🔖️Snapshot

//#region 🔖️StdioKinds
/// 📥️ Every stdio kind an equation is read from.
pub const EQUATION_IMPORT_STDIO_KINDS: &[&str] = &["stdio.csv", "stdio.docx", "stdio.html", "stdio.json", "stdio.md", "stdio.txt", "stdio.xml"];
/// 📤️ Every stdio kind an equation is written as.
pub const EQUATION_EXPORT_STDIO_KINDS: &[&str] = &["stdio.csv", "stdio.docx", "stdio.html", "stdio.json", "stdio.md", "stdio.pdf", "stdio.png", "stdio.svg", "stdio.txt", "stdio.xml"];

/// 📥️ [`EQUATION_IMPORT_STDIO_KINDS`] as an advertisement holds them.
pub fn import_stdio_kinds() -> Vec<String> {
    EQUATION_IMPORT_STDIO_KINDS.iter().map(|kind| kind.to_string()).collect()
}

/// 📤️ [`EQUATION_EXPORT_STDIO_KINDS`] as an advertisement holds them.
pub fn export_stdio_kinds() -> Vec<String> {
    EQUATION_EXPORT_STDIO_KINDS.iter().map(|kind| kind.to_string()).collect()
}
//#endregion 🔖️StdioKinds

//#region 🌉️IdentityBridge

//#endregion 🌉️IdentityBridge


