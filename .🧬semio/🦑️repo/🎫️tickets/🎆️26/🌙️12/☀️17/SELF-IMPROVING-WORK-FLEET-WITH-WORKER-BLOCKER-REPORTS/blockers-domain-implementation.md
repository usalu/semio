# 🚧️ Blockers domain: implementation

Module `🧰️framework/🛍️products/🦑️repo/🔨️modules/🚧️blockers/` (crate `semio-framework-repo-blockers`), spec: `design.md`.

## Public API (crate root, all `pub`)

```rust
pub fn origin(root: &Path, env: &dyn Fn(&str) -> Option<String>) -> String;   // SEMIO_FLEET_ORIGIN, else originId of .cache/f/machine.json (via machine_state::path), else normalized host; ^[a-z][a-z0-9-]{0,63}$
pub fn valid_origin(text: &str) -> bool;
pub fn normalize_host(host: &str) -> String;
pub fn now_ms() -> u64;

pub struct Blockers { /* root, origin */ }
impl Blockers {
    pub fn open(root: &Path, origin: &str) -> Result<Self, BlockerError>;              // Err(Origin) when invalid
    pub fn origin(&self) -> &str;
    pub fn directory(&self) -> PathBuf;                                                   // <root>/.🧬semio/🦑️repo/🚧️blockers
    pub fn report (&self, request: ReportRequest,  interrupt: &dyn Interrupt) -> Result<ReportOutcome, BlockerError>;
    pub fn confirm(&self, request: ConfirmRequest, interrupt: &dyn Interrupt) -> Result<Blocker, BlockerError>;
    pub fn triage (&self, request: TriageRequest,  interrupt: &dyn Interrupt) -> Result<Blocker, BlockerError>;
    pub fn resolve(&self, request: ResolveRequest, interrupt: &dyn Interrupt) -> Result<Blocker, BlockerError>;
    pub fn list(&self, query: &ListQuery, now_ms: u64, interrupt: &dyn Interrupt) -> Result<Vec<Blocker>, BlockerError>;
    pub fn show(&self, id: &str, now_ms: u64, interrupt: &dyn Interrupt) -> Result<Blocker, BlockerError>;
    pub fn events(&self, interrupt: &dyn Interrupt) -> Result<Vec<Record>, BlockerError>;
}
pub struct ReportOutcome { pub blocker: Blocker, pub confirmed_existing: bool, pub similar: Vec<Blocker> }
pub struct ListQuery { pub status: Option<Vec<Status>>, pub category: Option<Category>, pub origin: Option<String>, pub limit: Option<usize> } // Default; no status filter = every status
```

- Requests: `ReportRequest::new(agent, summary, category, severity, suggestion)`, `ConfirmRequest::new(agent, blocker)`, `TriageRequest::new(agent, blocker, decision)`, `ResolveRequest::new(agent, blocker, resolution)`. All fields are `pub`; optional `client`, `llm`, `at: Option<u64>` (ms, default now), plus detail/area/evidence/ticket/goal (report), note/ticket (confirm), priority/duplicate_of/ticket/note (triage), ticket (resolve).
- Enums `Category, Severity, SuggestionKind, SuggestionScope, Decision, Priority, Status` with `ALL`, `as_str()`, `FromStr` (error `Unknown{field,value}`), `Display`; `Severity::weight()`.
- `Blocker` (camelCase serde, matches schema `Blocker`), `Suggestion`, payload structs, `Record`, `fold/rank/score/similar/unresolved`, `fingerprint/normalize/tokens/jaccard`.
- `BlockerError` keys (`.key()`): `required, unknown, invalid-origin, not-found, already-resolved, invalid-duplicate, cancelled, store`; Display `blocker.<key>: <detail>`.
- Re-exports: `serde_json`, `Interrupt, Progress, StoreError, Uninterrupted` from the events crate (pass `&Uninterrupted` when no cancellation is needed).

## Semantics decided

- Blocker id `<origin>-<sequence>` derives from the origin file and the store sequence of the report event; fold ignores the payload `blocker` of a report.
- Dedupe: unresolved = status not resolved and not duplicate (rejected/deferred still absorb reports). Matching fingerprint appends `blocker.confirm` (note = detail, ticket = ticket); `similar` excludes the confirmed blocker, max 5, sorted by Jaccard desc then rank.
- Fold orders all events by (at, origin, sequence). Confirm/triage/resolve of an unknown or resolved blocker are ignored in the fold; commands refuse them. A later triage replaces decision, priority, duplicateOf and triageTicket. Triage: `accepted` requires priority, `duplicate` requires an existing other `duplicate_of`, `duplicate_of` with another decision is refused.
- Score rounded to 6 decimals; rank = status order, priority (none last), score desc, id.
- Appends retry up to 5 times on a store `Duplicate` (concurrent same-origin writer).

## Files

Created under `🚧️blockers/`: `README.md`, `🦀️.rs`, `📐️model/🦀️.rs`, `🔑️fingerprint/🦀️.rs`, `🏷️origin/🦀️.rs`, `📈️projection/🦀️.rs`, `🗄️store/🦀️.rs`, `🧬️schema/🔣️.json`, `📦️packages/🦀️rust/{Cargo.toml,📋️project.json,📜️script.ts}`, `🔮️oracles/{🔣️.json,🐍️.py}`, `🧪️tests/🧫️fixtures/{📥️scenarios.json,🔬️expected.json}`, `🧪️tests/🔬️unit/🦀️.rs`, `🧪️tests/{🗃️report-confirm-dedupe,🏅️ranking,⚖️triage-resolve-lifecycle,🧾️schema-conformance}/{🥒️.feature,🦀️.rs}`.

Changed: `📡️events/🧬️schema/🔣️event-kinds.json` (+4 kinds, constants `EventBlockerReport/Confirm/Triage/Resolve`), `📡️events/🧬️schema/🔣️.json` (Event kind enum), `📡️events/📋️event-kinds/🦀️.rs` (+`BLOCKER_*` consts and catalog), `📡️events/🦀️.rs` (re-export), `📡️events/📦️packages/🐹️go/🏛️core/🐹️.go` (constants + `AllEventKinds`), `📚️library/🐹️.go` (constants), root `Cargo.toml` (workspace member), `📋️build-owners.json` (row `@semio-tech/repo-blockers-rs`). Event-kind tests enumerate dynamically (no counts), so no test edits were needed.

Ticket helper: `blockers-scenarios-source.py` regenerates `📥️scenarios.json` (inputs).

## Build and test results

- `repo cargo` / MCP `cargo` are blocked: the installed `repo` binary is stale against the checkout's tool registry (`stale-binary-contract`), and the automatic reinstall (`repo run repo-mcp:install`) failed (log `~/.local/share/semio/repo/reinstall.log`). Raw cargo is refused by the compiler ingress. Nothing was run through the repo launcher.
- Verification workaround (scratch workspaces outside the repo, plain nightly-2026-07-20 cargo, offline, repo sources via path): `cargo check` of the lib clean; `cargo test`: 8/8 unit tests pass (scenarios equal the Python oracle, fingerprints, similarity, schema cases, origin resolution, host normalization, cancellation, stable error keys); the four case adapters type-check against `semio-repo-test-host`; events `kind_constants_match_schema_catalog` passes with the 4 new kinds.
- `.venv/bin/python 🔮️oracles/🐍️.py` passes: `jsonschema` draft 2020-12 validates every event record, payload, row, list and schema case; expected fixture is byte-identical.
- Not verified: the `🧪️test` harness run of the four `🥒️.feature` cases (needs the repo launcher; the Python oracle is registered in `🔮️oracles/🔣️.json` but has no harness-side adapter, the Rust adapters project the same JSON the oracle writes to `🔬️expected.json`), Go build of the added constants, `workspace:verify build-owners`, `Cargo.lock` update (the new crate needs a lock entry when the launcher next runs).

## Audit-fix delta (see `blockers-rules-audit.md`, section "Audit fixes")

- `list` returns `Listing { blockers, warnings }`; new `warnings()`, `append_raw()` (hand-append simulation, replay judges it later), `decode/gate` (payload gate, schema-driven member sets from `SCHEMA = include_str!`), `Problem`, `Warning`, `canonical`, `closes_cycle`, `valid_id`, `Blocker::from_graphql`, `rows/listed/listing/report_outcome` (wire rules shared by CLI and MCP). `fold` returns `Folded { rows, warnings }`.
- Vocabularies: `Category::NAMES` etc. are the single Rust source (cross-checked against the schema in a unit test); GraphQL enums, CLI help and MCP choices derive from them.
- Semantics: a report matching a duplicate confirms the canonical blocker; confirm of a duplicate is forwarded; duplicate triage without `duplicateOf` is `required`, a target that closes a cycle is `invalid-duplicate`; the score rounds half away from zero in Rust and Python.
- Tests: `🧪️tests/🧰️support/{🔬️steps,🖥️host}` shared by the unit test and the five adapters (new case `🛡️replay-validation`); scenarios regenerate with `blockers-scenarios-source.py` and `.venv/bin/python 🔮️oracles/🐍️.py --write`.

