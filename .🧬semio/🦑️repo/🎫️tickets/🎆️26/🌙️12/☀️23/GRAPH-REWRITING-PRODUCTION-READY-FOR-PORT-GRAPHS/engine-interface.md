# 🕸️ Engine interface

Crate `semio-s-trinity-port-graph-rewriting` in `✏️s/🔌️plugins/🔱️trinity/🗿️artifacts/♻️rewriting/🔨️modules/🕸️port-graph-rewriting`. Names may gain fields, but these shapes are what the other packages build against. Record a change here before making it.

```rust
pub type Value = semio_framework_graph_manifest::PropertyValue;
pub type Properties = semio_framework_graph_manifest::PropertyBag;

pub enum PortDirection { In, Out, Undirected }
pub struct Port { pub id: String, pub kind: String, pub direction: PortDirection, pub properties: Properties }
pub struct Node { pub id: String, pub kind: String, pub name: String, pub x: f64, pub y: f64, pub width: f64, pub height: f64, pub ports: Vec<Port>, pub properties: Properties }
pub struct Endpoint { pub node: String, pub port: Option<String> }
pub struct Edge { pub id: String, pub kind: String, pub source: Endpoint, pub target: Endpoint, pub properties: Properties }
pub struct PortGraph { /* nodes, edges, kind index, incidence index */ }

pub struct PatternPort { pub id: String, pub kind: Option<String>, pub direction: Option<PortDirection>, pub any: bool, pub free: bool }   // any: id is a name bound to a port; free: no edge uses it
pub struct ForbiddenPattern { pub group: String, pub pattern: PatternGraph, pub condition: Option<Expression> }
pub struct PatternNode { pub var: String, pub kind: Option<String>, pub ports: Vec<PatternPort>, pub ensure: bool }
pub struct PatternEdge { pub var: String, pub kind: Option<String>, pub source: Endpoint, pub target: Endpoint, pub directed: bool, pub ensure: bool }
pub struct PatternGraph { pub nodes: Vec<PatternNode>, pub edges: Vec<PatternEdge> }

pub enum Expression { Literal(Value), Parameter(String), Property { var, property }, PortProperty { var, port, property }, Degree { var }, Unary { operator, operand }, Binary { operator, left, right }, In { value, options: Vec<Expression> }, Call { function: Function, arguments: Vec<Expression> } }
pub enum Function { Min, Max, Abs, Floor, Ceil, Round, Sin, Cos, Length, Contains, StartsWith, EndsWith, Coalesce }
pub const MAXIMUM_DEPTH: usize = 512;                     // Expression::depth()
pub struct Assignment { pub var: String, pub property: String, pub value: Expression }
pub struct Rule { pub left: PatternGraph, pub forbidden: Vec<ForbiddenPattern>, pub condition: Option<Expression>, pub right: PatternGraph, pub assignments: Vec<Assignment>, pub strategy: Strategy }

pub enum Mode { Once, All, Exhaustive }
pub enum Dangling { Delete, Refuse }
pub struct Limits { pub steps: u32, pub elements: u32, pub matches: u32 }
pub struct Strategy { pub mode: Mode, pub dangling: Dangling, pub injective: bool, pub limits: Limits, pub times: Option<u32> }

pub struct Match { pub nodes: BTreeMap<String, String>, pub edges: BTreeMap<String, String>, pub ports: BTreeMap<(String, String), String> }   // ports: (node var, port name) to port id, one per `any` port; a `selected` match must carry them
pub struct NodeTemplate { pub ports: Vec<Port>, pub properties: Properties, pub width: f64, pub height: f64 }
pub struct PortLink { pub source: String, pub target: String }
pub struct Domain { pub nodes: BTreeMap<String, NodeTemplate>, pub links: Option<Vec<PortLink>>, pub exclusive_ports: bool }   // wire: exclusivePorts
pub enum Target { Node(String), Edge(String) }
pub enum Effect {
    CreateNode(Node), DeleteNode(String), CreateEdge(Edge), DeleteEdge(String),      // a node is edgeless when deleted; a re-routed edge is deleted and recreated under its id
    SetProperty { target: Target, property: String, value: Option<Value> },          // None removes the property
    Rename { node: String, name: String }, Move { node: String, x: f64, y: f64 }, Resize { node: String, width: f64, height: f64 },
    SetKind { node: String, kind: String }, SetPorts { node: String, ports: Vec<Port> },
}
pub struct Step { pub matches: Vec<Match>, pub effects: Vec<Effect> }
pub enum Outcome { Converged, Completed, StepLimit, SizeLimit, MatchLimit, Cycle { start: u32, period: u32 }, Cancelled, Refused(Diagnostic) }

pub enum SearchEnd { Complete, Truncated }                // Truncated: more than limits.matches
pub struct MatchSearch;                                   // always pass the same graph
impl MatchSearch {
    pub fn new(rule: &Rule, bindings: &Properties) -> Result<Self, Vec<Diagnostic>>;
    pub fn with_domain(self, domain: Domain) -> Self;        // before the first advance
    pub fn advance(&mut self, graph: &PortGraph, budget: u32) -> Poll<SearchEnd>;
    pub fn matches(&self) -> &[Match];                    // grows in canonical order while pending
}
pub struct Rewrite;      // owns the working graph
impl Rewrite {
    pub fn new(graph: PortGraph, rule: Rule, bindings: Properties, selected: Option<Match>) -> Result<Self, Vec<Diagnostic>>;
    pub fn with_domain(self, domain: Domain) -> Self;     // before the first advance
    pub fn advance(&mut self, budget: u32) -> Progress;   // Progress::Running { steps, elements } | Progress::Done(Outcome)
    pub fn cancel(&mut self);
    pub fn set_isomorphism_bound(&mut self, units: u32);  // default 32 * size + 4096
    pub fn graph(&self) -> &PortGraph;                    // always the last valid graph
    pub fn steps(&self) -> &[Step];
    pub fn warnings(&self) -> &[Diagnostic];              // invalid-field-value per ignored assignment, unknown-property per variable
}
pub fn diagnose(rule: &Rule) -> Vec<Diagnostic>;          // Diagnostic { code, element: Option<String>, severity }
pub enum Severity { Error, Warning }
pub enum DiagnosticCode { DuplicateId, UnknownElement, UnknownNode, UnknownPort, DuplicatePort, NonFiniteNumber, UnboundVariable, DuplicateVariable, AssignmentToDeleted, ReadOnlyProperty, UnboundParameter, KindMissing, UnconstrainedEnsure, InvalidExpression, UnknownProperty, InvalidFieldValue, SelectedMatchInvalid }

impl PortGraph {
    pub fn new() -> Self;
    pub fn from_parts(nodes: Vec<Node>, edges: Vec<Edge>) -> Result<Self, Vec<Diagnostic>>;
    pub fn insert_node(&mut self, node: Node) -> Result<(), Diagnostic>;
    pub fn insert_edge(&mut self, edge: Edge) -> Result<(), Diagnostic>;
    pub fn apply(&mut self, effect: &Effect) -> Result<Effect, Diagnostic>;   // returns the inverse effect
    pub fn node(&self, id: &str) -> Option<&Node>;       pub fn edge(&self, id: &str) -> Option<&Edge>;
    pub fn nodes(&self) -> impl Iterator<Item = &Node>;  pub fn edges(&self) -> impl Iterator<Item = &Edge>;   // id order
    pub fn node_count(&self) -> usize; pub fn edge_count(&self) -> usize; pub fn len(&self) -> usize; pub fn is_empty(&self) -> bool; pub fn degree(&self, node: &str) -> usize;
}
pub use semio_framework_pack_json::{from_json_str, to_json_string, JsonMemberPolicy};   // Rule, PortGraph, Match, Diagnostic are ToValue + FromValue
```

Rules of the interface:

- One budget unit is one constant-bounded piece of work. No call without a budget may scale with the graph, except building, cloning or dropping a `PortGraph`. A change to a node's content costs its degree.
- The exact matching, application, id, ordering and outcome semantics are the crate's `README.md`; wire shapes are its `🧬️schema/🔣️.json`.
- A step is atomic in `graph()`: a caller never observes half a step.
- `Rewrite::new` and `MatchSearch::new` fail only on errors, never on warnings. `InvalidExpression` is never produced by the engine; it is for `compile_rule` when a text expression does not parse.
- Diagnostics are codes with the offending variable. Text belongs to the editor, in English and German.
- `NaN` and infinite numbers are refused in patterns, bindings and results.

The right side of a rule carries the new kinds: a right `kind` on a preserved node or edge (`SetKind`; an edge is deleted and recreated under its id) and on a port of a preserved node (`SetPorts`). There is no separate `newKind` field.

## Handover between packages

The rewriting inferences crate (`semio-s-artifact-trinity-rewriting-inferences`, owned by the editor package) keeps the media contract `trinity.rewrite.invocation` and exposes:

```rust
pub struct RewriteInvocation { pub rule: Rule, pub bindings: PropertyBag }          // the persisted rule record
pub fn decode_invocation_value(value: &DslValue) -> Result<RewriteInvocation, ValueError>;
pub fn compile_rule(rule: &Rule) -> Result<engine::Rule, Vec<engine::Diagnostic>>;  // persisted record to engine rule
```

`compile_rule` fills `PatternPort.any` and `free` from the record, puts `newKind.or(kind)` on the right side and `kind` on the left side of preserved nodes, ports and edges, keeps a port with role `create` off the left and one with role `delete` off the right, and sets `Strategy.times` and the forbidden groups' conditions.

A domain adapter (Puzzle 2D, Puzzle 5D) implements:

1. domain snapshot to `engine::PortGraph`,
2. a turn loop over `Rewrite::advance`,
3. `Step.effects` to one undoable group of native mutations, admitted against a private copy first.

The adapter's tests may construct `engine::Rule` directly, so they do not wait for the editor package.

## Why a rule does not match

```rust
pub struct Explanation { pub partial: Match, pub element: Option<String>, pub reason: MissReason }
pub enum MissReason { NoCandidate, KindMissing, PortMissing, NotConnected, NotInjective, ConditionFalse, Forbidden { group: String }, Dangling, Inadmissible }
// MatchSearch::explanation(&self) -> Option<Explanation>   once a search ended without a match
```

- `partial` is the largest partial match the search reached, `element` the pattern variable that could not be bound.
- The partial match and the failed filter are recorded during the normal search. After a search without a match, `advance` also scans for a missing kind or port and, if no structural embedding was seen, runs a non-injective search to tell `NotConnected` from `NotInjective`; all within the budget and with constant extra memory. `advance` is `Ready` only once the explanation exists.
- The editor names the reason in words, marks the element in the rule and the partial match in the graph.

## Expressions

Text form, semantics and limits: `expression-language.md`. `Expression` gains `Call`, `In` and `Degree`. Evaluation is total and its tree depth is bounded at 512.

`semantics-decisions.md` takes precedence over this file.
