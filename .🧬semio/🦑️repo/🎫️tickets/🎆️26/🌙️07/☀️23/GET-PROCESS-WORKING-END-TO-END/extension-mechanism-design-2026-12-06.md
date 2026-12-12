# Process Extension Mechanism Completion — Design (2026-12-06)

## Findings

- Machine catalogs reach the editor only through the `process.machines` topic (`ContributedMachineCatalog`) plus the built-in `GenericCatalog` (`✏️editor/🧰️kit/🦀️.rs` `installed_catalogs`).
- The core schema crate still carries `MetalCatalog`, `WoodCatalog`, `RoboticCatalog`, `ConcreteCatalog` (`🧬️schema/🦀️.rs:193-700`) that duplicate the four extension crates byte-for-byte and are never installed. Domain content inside the domain-neutral host violates the framework/extension split.
- Catalog texts (machine, capability, parameter labels) are English-only strings. The rule violation reason (`validation_reason`) is a hard-coded English sentence in millimetres.
- Parameters carry only `{id,label,value}`: no unit, range or step, so the workshop cannot constrain edits.
- Rules are `Min`/`Max` of a stock dimension against one parameter. No parameter-to-parameter relations (slenderness), no placement-aware rules (edge distance), no severities (recommendation vs hard limit), no per-rule message.
- Recipes cover six tool shapes. The kernel offers box, cylinder and sphere tools, so spherical cuts/attachments and rectangular slots are missing.
- Capabilities have no time model, so steps cannot preview a duration.

## Decisions

1. Remove the four duplicated domain catalogs from the core; the core keeps only `GenericCatalog` and `ContributedMachineCatalog`. The closed `MachineCatalogs` enum shrinks to `Generic` and `Contributed`.
2. `CatalogText { en, de }` localizes every catalog-sourced text: machine `label`/`description`, capability `label`/`description`, parameter `label`, rule `message`. No default language. Step labels stay user data (`String`), seeded from the active locale.
3. `CapabilityParameter { id, label, value, unit, min, max, step }` with `ParameterUnit = length | angle | count | ratio | duration`. Workshop edits clamp to `[min,max]` and snap to `step`; out-of-range values are diagnostics.
4. `CapabilityRule { id, left, comparison, right, factor, margin, severity, message }` with `RuleOperand = stock{quantity} | parameter{id} | placement{quantity} | constant{value}`, `Comparison = atLeast | atMost`, `RuleSeverity = error | warning`, `PlacementQuantity = edgeDistance`. The check is `left ⋚ factor·right ± margin`. Errors block placement and the step command; warnings annotate.
5. Recipes gain `sphereCut{radius}`, `slotCut{width,length,depth}`, `sphereAttach{radius}`.
6. `Capability.duration = { setupSeconds, secondsPerCubicMeter }` yields a step duration estimate from the tool volume.
7. Validation returns one `RuleOutcome` per rule (passed, actual, required, severity, message) so the preview renders a full checklist; `validation_reason` formats localized outcomes per unit.
8. Every extension ships an exhaustive catalog (≥10 machines, multi-capability machines, full parameter metadata, slenderness/edge/thickness rules, en+de texts).
9. Editor preview: catalogue rows show localized label, description, tool summary, duration estimate and the rule checklist; placement ghost reflects error/warning/ok; workshop parameter editing respects unit/range/step; inspection shows the step origin's outcomes and duration.

## Verification

- Language-agnostic fixtures: `🧩️extensions/🧪️tests/🧫️fixtures/🔣️.json` (catalog shape) and a new rule-evaluation case table checked by Rust and by an independent third-party (`serde_json`) evaluation.
- Native process3d and extension tests, scoped typecheck, then the managed Chrome scenarios.

## Contract (binding for all parallel work)

Schema (`🧬️schema/📸️snapshot/🪚️machines-and-catalogs/🦀️.rs`, mirrored in `🧬️schema/📸️snapshot/🟦️.ts` and every JSON/proto/graphql/sqlite/binary/text facet that lists these records). Wire names camelCase.

```rust
pub struct CatalogText { pub en: String, pub de: String }            // fn resolve(&self, locale: semio_ui_locale::Locale) -> &str
pub enum ParameterUnit { Length, Angle, Count, Ratio, Duration }     // bare-string enum like StockQuantity: "length"|"angle"|"count"|"ratio"|"duration"
pub enum PlacementQuantity { EdgeDistance }                          // "edgeDistance"
pub enum Comparison { AtLeast, AtMost }                              // "atLeast"|"atMost"
pub enum RuleSeverity { Error, Warning }                             // "error"|"warning"
pub enum RuleOperand {                                               // tag "operand"
    Stock { quantity: StockQuantity }, Parameter { id: String }, Placement { quantity: PlacementQuantity }, Constant { value: f64 },
}
pub struct CapabilityRule { pub id: String, pub left: RuleOperand, pub comparison: Comparison, pub right: RuleOperand, pub factor: f64, pub margin: f64, pub severity: RuleSeverity, pub message: CatalogText }
// holds when: left >= factor*right + margin (atLeast) | left <= factor*right - margin (atMost)
pub struct CapabilityParameter { pub id: String, pub label: CatalogText, pub value: f64, pub unit: ParameterUnit, pub min: f64, pub max: f64, pub step: f64 }
pub struct CapabilityDuration { pub setup_seconds: f64, pub seconds_per_cubic_meter: f64 }
pub enum MeasureRecipe { DiscCut{diameter,kerf}, BladeCut{kerf,length,depth}, PocketCut{diameter,depth}, SlotCut{width,length,depth}, SphereCut{radius}, BoreDrill{radius,depth}, CylinderAttach{radius,length}, BoxAttach{width,depth,height}, SphereAttach{radius} }
pub struct Capability { pub id: String, pub label: CatalogText, pub description: CatalogText, pub icon_id: String, pub recipe: MeasureRecipe, pub parameters: Vec<CapabilityParameter>, pub rules: Vec<CapabilityRule>, pub duration: CapabilityDuration }
pub struct WorkshopMachine { pub id: String, pub label: CatalogText, pub description: CatalogText, pub icon_id: String, pub catalog_id: Option<String>, pub capabilities: Vec<Capability> }
pub trait MachineCatalog { fn catalog_id(&self)->&str; fn label(&self)->&CatalogText; fn icon_id(&self)->&str; fn machines(&self)->Vec<WorkshopMachine>; }
pub struct ProcessMachinesTopicPayload { app_id, module_id, label: CatalogText, icon_id, machines_json }
```

`MachineCatalogs` = `Generic | Contributed` only. Domain catalogs live only in `🧩️extensions/*`.

Inference API (`🧬️schema/💡️inferences/🦀️.rs`):

```rust
pub struct PlacementContext { pub edge_distance: f64 }
pub struct ValidationContext { pub stock_width: f64, pub stock_depth: f64, pub stock_height: f64, pub placement: Option<PlacementContext> }
pub struct RuleOutcome { pub rule_id: String, pub severity: RuleSeverity, pub passed: bool, pub actual: f64, pub required: f64, pub comparison: Comparison, pub unit: ParameterUnit, pub message: CatalogText }
pub fn evaluate_capability(capability: &Capability, ctx: &ValidationContext) -> Vec<RuleOutcome>; // placement rules omitted when ctx.placement is None; unknown parameter => failed error outcome
pub fn parameter_range_outcomes(capability: &Capability) -> Vec<RuleOutcome>;                     // one failed error per parameter outside [min,max]
pub fn blocks(outcomes: &[RuleOutcome]) -> bool;                                                   // any failed error
pub fn outcome_reason(outcomes: &[RuleOutcome], locale: semio_ui_locale::Locale) -> String;        // failed outcomes: localized message + "required vs actual" in unit
pub fn edge_distance(extent: [f64; 3], local_position: [f64; 3]) -> f64;                           // min horizontal distance to the stock's side faces, stock-local coordinates centered on the stock
pub fn tool_volume(measure: &ProcessMeasure) -> f64;
pub fn estimate_duration_seconds(capability: &Capability, measure: &ProcessMeasure) -> f64;        // setup + secondsPerCubicMeter * tool_volume
pub fn measure_for_capability(capability: &Capability, position: Option<[f64; 3]>) -> ProcessMeasure; // + slotCut box, sphereCut/sphereAttach sphere
```

Generic machines (core): generic saw/drill/attacher keep their tools, gain en/de texts, units/ranges and zero rules.
