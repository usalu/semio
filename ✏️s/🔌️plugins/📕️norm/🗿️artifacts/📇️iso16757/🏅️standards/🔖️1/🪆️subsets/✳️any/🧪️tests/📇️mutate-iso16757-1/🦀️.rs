//! 🦀️ ISO 16757 exhaustive mutation case — the Rust SUBJECT adapter over the current 31-kind `Iso16757Mutation`
//! vocabulary. Every kind applies its committed vector (`../../🧫️fixtures/🧬️mutations/<leaf>/<scenario>`) through the
//! subset's production bridges and asserts, in role, the committed after-snapshot, that the document moved and that
//! its own inverse restores the before-snapshot; `identity-round-trip` re-emits the committed carrier through the DSL,
//! pack and JSON codecs. The reference answer is the shared Python norm engine (`../🐍️.py`).

use semio_repo_test_host::Adapter;
#[cfg(feature = "sut")]
use semio_repo_test_host::{digest, parse_json, Json};

//#region 🔖️Kinds
/// 🏷️ Mirrors `Iso16757Mutation::KINDS` (`../../🧬️schema/🧬️mutations/🦀️.rs`) —
/// duplicated, not imported, because the oracle-only build must not link the subject crate. The
/// contract's mutation-coverage gate keeps this list honest against the catalog;
/// `kinds_match_the_enum_and_the_catalog` in that production file keeps it honest against the enum.
#[cfg(feature = "sut")]
const KINDS: &[&str] = &[
    "change-exchange-process",
    "change-script-limits",
    "replace-part-number-rule",
    "change-part-number-input",
    "remove-part-number-input",
    "change-selection-class",
    "change-selection-series",
    "add-selection-constraint",
    "remove-selection-constraint",
    "rename-catalogue",
    "rename-manufacturer",
    "change-manufacturer-id",
    "introduce-product-group",
    "retire-product-group",
    "rename-product-group",
    "introduce-product",
    "retire-product",
    "rename-product",
    "set-product-type5-evidence",
    "introduce-property-definition",
    "retire-property-definition",
    "introduce-subject",
    "retire-subject",
    "introduce-product-class",
    "retire-product-class",
    "introduce-product-series",
    "retire-product-series",
    "introduce-product-index",
    "retire-product-index",
    "introduce-geometry-object",
    "retire-geometry-object",
];

/// 🧭️ The second vectors of a kind, as `<kind>-<slug>` rows: a target in the middle of its list, or a change of every member.
/// Registered for `mutate-` only: `🧬️schema/🧬️mutations/🧪️tests/🔬️vectors` undoes every committed vector.
#[cfg(feature = "sut")]
const ROWS: &[&str] = &[
    "retire-subject-middle",
    "remove-selection-constraint-middle",
    "retire-product-class-middle",
    "retire-product-index-middle",
    "retire-product-series-middle",
    "retire-product-middle",
    "retire-product-group-middle",
    "retire-property-definition-middle",
    "change-script-limits-every",
];

/// 🗣️ The real committed ISO 16757 document, read where the domain already keeps it.
#[cfg(feature = "sut")]
const DSL_ASSET: &str = "asset://🎬️demo/🗣️.dsl.semio";
/// 🎒️ The same document in its binary envelope, written by a separate codec from the DSL text.
#[cfg(feature = "sut")]
const PACK_ASSET: &str = "asset://🎬️demo/🎒️.pack.semio";
//#endregion 🔖️Kinds

//#region 🔖️Fixtures
/// 🧫️ The committed `(before, mutation, after, outcome)` specification vector for one kind, read
/// literally via `include_str!` — the same committed bytes the independent Python oracle reads through
/// the `asset://` URIs the feature declares, so the two sides can never be comparing different inputs.
/// One `include_str!` per committed file; the subject role decodes all four.
#[cfg(feature = "sut")]
fn fixture_text(kind: &str) -> (&'static str, &'static str, &'static str, &'static str) {
    match kind {
        "retire-subject-middle" => (
            include_str!("../🧫️fixtures/🧬️mutations/✂️retire-subject/🧭️middle/🔣️.before.json"),
            include_str!("../🧫️fixtures/🧬️mutations/✂️retire-subject/🧭️middle/🔣️.mutation.json"),
            include_str!("../🧫️fixtures/🧬️mutations/✂️retire-subject/🧭️middle/🔣️.after.json"),
            include_str!("../🧫️fixtures/🧬️mutations/✂️retire-subject/🧭️middle/🔣️.outcome.json"),
        ),
        "remove-selection-constraint-middle" => (
            include_str!("../🧫️fixtures/🧬️mutations/🔓️remove-selection-constraint/🧭️middle/🔣️.before.json"),
            include_str!("../🧫️fixtures/🧬️mutations/🔓️remove-selection-constraint/🧭️middle/🔣️.mutation.json"),
            include_str!("../🧫️fixtures/🧬️mutations/🔓️remove-selection-constraint/🧭️middle/🔣️.after.json"),
            include_str!("../🧫️fixtures/🧬️mutations/🔓️remove-selection-constraint/🧭️middle/🔣️.outcome.json"),
        ),
        "retire-product-class-middle" => (
            include_str!("../🧫️fixtures/🧬️mutations/🗑️retire-product-class/🧭️middle/🔣️.before.json"),
            include_str!("../🧫️fixtures/🧬️mutations/🗑️retire-product-class/🧭️middle/🔣️.mutation.json"),
            include_str!("../🧫️fixtures/🧬️mutations/🗑️retire-product-class/🧭️middle/🔣️.after.json"),
            include_str!("../🧫️fixtures/🧬️mutations/🗑️retire-product-class/🧭️middle/🔣️.outcome.json"),
        ),
        "retire-product-index-middle" => (
            include_str!("../🧫️fixtures/🧬️mutations/🗑️retire-product-index/🧭️middle/🔣️.before.json"),
            include_str!("../🧫️fixtures/🧬️mutations/🗑️retire-product-index/🧭️middle/🔣️.mutation.json"),
            include_str!("../🧫️fixtures/🧬️mutations/🗑️retire-product-index/🧭️middle/🔣️.after.json"),
            include_str!("../🧫️fixtures/🧬️mutations/🗑️retire-product-index/🧭️middle/🔣️.outcome.json"),
        ),
        "retire-product-series-middle" => (
            include_str!("../🧫️fixtures/🧬️mutations/🗑️retire-product-series/🧭️middle/🔣️.before.json"),
            include_str!("../🧫️fixtures/🧬️mutations/🗑️retire-product-series/🧭️middle/🔣️.mutation.json"),
            include_str!("../🧫️fixtures/🧬️mutations/🗑️retire-product-series/🧭️middle/🔣️.after.json"),
            include_str!("../🧫️fixtures/🧬️mutations/🗑️retire-product-series/🧭️middle/🔣️.outcome.json"),
        ),
        "retire-product-middle" => (
            include_str!("../🧫️fixtures/🧬️mutations/🚫️retire-product/🧭️middle/🔣️.before.json"),
            include_str!("../🧫️fixtures/🧬️mutations/🚫️retire-product/🧭️middle/🔣️.mutation.json"),
            include_str!("../🧫️fixtures/🧬️mutations/🚫️retire-product/🧭️middle/🔣️.after.json"),
            include_str!("../🧫️fixtures/🧬️mutations/🚫️retire-product/🧭️middle/🔣️.outcome.json"),
        ),
        "retire-product-group-middle" => (
            include_str!("../🧫️fixtures/🧬️mutations/🧹️retire-product-group/🧭️middle/🔣️.before.json"),
            include_str!("../🧫️fixtures/🧬️mutations/🧹️retire-product-group/🧭️middle/🔣️.mutation.json"),
            include_str!("../🧫️fixtures/🧬️mutations/🧹️retire-product-group/🧭️middle/🔣️.after.json"),
            include_str!("../🧫️fixtures/🧬️mutations/🧹️retire-product-group/🧭️middle/🔣️.outcome.json"),
        ),
        "retire-property-definition-middle" => (
            include_str!("../🧫️fixtures/🧬️mutations/🧽️retire-property-definition/🧭️middle/🔣️.before.json"),
            include_str!("../🧫️fixtures/🧬️mutations/🧽️retire-property-definition/🧭️middle/🔣️.mutation.json"),
            include_str!("../🧫️fixtures/🧬️mutations/🧽️retire-property-definition/🧭️middle/🔣️.after.json"),
            include_str!("../🧫️fixtures/🧬️mutations/🧽️retire-property-definition/🧭️middle/🔣️.outcome.json"),
        ),
        "change-script-limits-every" => (
            include_str!("../🧫️fixtures/🧬️mutations/🚦️change-script-limits/🎚️every/🔣️.before.json"),
            include_str!("../🧫️fixtures/🧬️mutations/🚦️change-script-limits/🎚️every/🔣️.mutation.json"),
            include_str!("../🧫️fixtures/🧬️mutations/🚦️change-script-limits/🎚️every/🔣️.after.json"),
            include_str!("../🧫️fixtures/🧬️mutations/🚦️change-script-limits/🎚️every/🔣️.outcome.json"),
        ),
        "change-exchange-process" => (
            include_str!("../🧫️fixtures/🧬️mutations/🔄️change-exchange-process/✅apply/🔣️.before.json"),
            include_str!("../🧫️fixtures/🧬️mutations/🔄️change-exchange-process/✅apply/🔣️.mutation.json"),
            include_str!("../🧫️fixtures/🧬️mutations/🔄️change-exchange-process/✅apply/🔣️.after.json"),
            include_str!("../🧫️fixtures/🧬️mutations/🔄️change-exchange-process/✅apply/🔣️.outcome.json"),
        ),
        "change-script-limits" => (
            include_str!("../🧫️fixtures/🧬️mutations/🚦️change-script-limits/✅apply/🔣️.before.json"),
            include_str!("../🧫️fixtures/🧬️mutations/🚦️change-script-limits/✅apply/🔣️.mutation.json"),
            include_str!("../🧫️fixtures/🧬️mutations/🚦️change-script-limits/✅apply/🔣️.after.json"),
            include_str!("../🧫️fixtures/🧬️mutations/🚦️change-script-limits/✅apply/🔣️.outcome.json"),
        ),
        "replace-part-number-rule" => (
            include_str!("../🧫️fixtures/🧬️mutations/🧮️replace-part-number-rule/✅apply/🔣️.before.json"),
            include_str!("../🧫️fixtures/🧬️mutations/🧮️replace-part-number-rule/✅apply/🔣️.mutation.json"),
            include_str!("../🧫️fixtures/🧬️mutations/🧮️replace-part-number-rule/✅apply/🔣️.after.json"),
            include_str!("../🧫️fixtures/🧬️mutations/🧮️replace-part-number-rule/✅apply/🔣️.outcome.json"),
        ),
        "change-part-number-input" => (
            include_str!("../🧫️fixtures/🧬️mutations/🎛️change-part-number-input/✅apply/🔣️.before.json"),
            include_str!("../🧫️fixtures/🧬️mutations/🎛️change-part-number-input/✅apply/🔣️.mutation.json"),
            include_str!("../🧫️fixtures/🧬️mutations/🎛️change-part-number-input/✅apply/🔣️.after.json"),
            include_str!("../🧫️fixtures/🧬️mutations/🎛️change-part-number-input/✅apply/🔣️.outcome.json"),
        ),
        "remove-part-number-input" => (
            include_str!("../🧫️fixtures/🧬️mutations/🔌️remove-part-number-input/✅apply/🔣️.before.json"),
            include_str!("../🧫️fixtures/🧬️mutations/🔌️remove-part-number-input/✅apply/🔣️.mutation.json"),
            include_str!("../🧫️fixtures/🧬️mutations/🔌️remove-part-number-input/✅apply/🔣️.after.json"),
            include_str!("../🧫️fixtures/🧬️mutations/🔌️remove-part-number-input/✅apply/🔣️.outcome.json"),
        ),
        "change-selection-class" => (
            include_str!("../🧫️fixtures/🧬️mutations/🎯️change-selection-class/✅apply/🔣️.before.json"),
            include_str!("../🧫️fixtures/🧬️mutations/🎯️change-selection-class/✅apply/🔣️.mutation.json"),
            include_str!("../🧫️fixtures/🧬️mutations/🎯️change-selection-class/✅apply/🔣️.after.json"),
            include_str!("../🧫️fixtures/🧬️mutations/🎯️change-selection-class/✅apply/🔣️.outcome.json"),
        ),
        "change-selection-series" => (
            include_str!("../🧫️fixtures/🧬️mutations/🧵️change-selection-series/✅apply/🔣️.before.json"),
            include_str!("../🧫️fixtures/🧬️mutations/🧵️change-selection-series/✅apply/🔣️.mutation.json"),
            include_str!("../🧫️fixtures/🧬️mutations/🧵️change-selection-series/✅apply/🔣️.after.json"),
            include_str!("../🧫️fixtures/🧬️mutations/🧵️change-selection-series/✅apply/🔣️.outcome.json"),
        ),
        "add-selection-constraint" => (
            include_str!("../🧫️fixtures/🧬️mutations/🔒️add-selection-constraint/✅apply/🔣️.before.json"),
            include_str!("../🧫️fixtures/🧬️mutations/🔒️add-selection-constraint/✅apply/🔣️.mutation.json"),
            include_str!("../🧫️fixtures/🧬️mutations/🔒️add-selection-constraint/✅apply/🔣️.after.json"),
            include_str!("../🧫️fixtures/🧬️mutations/🔒️add-selection-constraint/✅apply/🔣️.outcome.json"),
        ),
        "remove-selection-constraint" => (
            include_str!("../🧫️fixtures/🧬️mutations/🔓️remove-selection-constraint/✅apply/🔣️.before.json"),
            include_str!("../🧫️fixtures/🧬️mutations/🔓️remove-selection-constraint/✅apply/🔣️.mutation.json"),
            include_str!("../🧫️fixtures/🧬️mutations/🔓️remove-selection-constraint/✅apply/🔣️.after.json"),
            include_str!("../🧫️fixtures/🧬️mutations/🔓️remove-selection-constraint/✅apply/🔣️.outcome.json"),
        ),
        "rename-catalogue" => (
            include_str!("../🧫️fixtures/🧬️mutations/📇️rename-catalogue/✅apply/🔣️.before.json"),
            include_str!("../🧫️fixtures/🧬️mutations/📇️rename-catalogue/✅apply/🔣️.mutation.json"),
            include_str!("../🧫️fixtures/🧬️mutations/📇️rename-catalogue/✅apply/🔣️.after.json"),
            include_str!("../🧫️fixtures/🧬️mutations/📇️rename-catalogue/✅apply/🔣️.outcome.json"),
        ),
        "rename-manufacturer" => (
            include_str!("../🧫️fixtures/🧬️mutations/🏭️rename-manufacturer/✅apply/🔣️.before.json"),
            include_str!("../🧫️fixtures/🧬️mutations/🏭️rename-manufacturer/✅apply/🔣️.mutation.json"),
            include_str!("../🧫️fixtures/🧬️mutations/🏭️rename-manufacturer/✅apply/🔣️.after.json"),
            include_str!("../🧫️fixtures/🧬️mutations/🏭️rename-manufacturer/✅apply/🔣️.outcome.json"),
        ),
        "change-manufacturer-id" => (
            include_str!("../🧫️fixtures/🧬️mutations/🏭️change-manufacturer-id/✅apply/🔣️.before.json"),
            include_str!("../🧫️fixtures/🧬️mutations/🏭️change-manufacturer-id/✅apply/🔣️.mutation.json"),
            include_str!("../🧫️fixtures/🧬️mutations/🏭️change-manufacturer-id/✅apply/🔣️.after.json"),
            include_str!("../🧫️fixtures/🧬️mutations/🏭️change-manufacturer-id/✅apply/🔣️.outcome.json"),
        ),
        "introduce-product-group" => (
            include_str!("../🧫️fixtures/🧬️mutations/🧺️introduce-product-group/✅apply/🔣️.before.json"),
            include_str!("../🧫️fixtures/🧬️mutations/🧺️introduce-product-group/✅apply/🔣️.mutation.json"),
            include_str!("../🧫️fixtures/🧬️mutations/🧺️introduce-product-group/✅apply/🔣️.after.json"),
            include_str!("../🧫️fixtures/🧬️mutations/🧺️introduce-product-group/✅apply/🔣️.outcome.json"),
        ),
        "retire-product-group" => (
            include_str!("../🧫️fixtures/🧬️mutations/🧹️retire-product-group/✅apply/🔣️.before.json"),
            include_str!("../🧫️fixtures/🧬️mutations/🧹️retire-product-group/✅apply/🔣️.mutation.json"),
            include_str!("../🧫️fixtures/🧬️mutations/🧹️retire-product-group/✅apply/🔣️.after.json"),
            include_str!("../🧫️fixtures/🧬️mutations/🧹️retire-product-group/✅apply/🔣️.outcome.json"),
        ),
        "rename-product-group" => (
            include_str!("../🧫️fixtures/🧬️mutations/🗂️rename-product-group/✅apply/🔣️.before.json"),
            include_str!("../🧫️fixtures/🧬️mutations/🗂️rename-product-group/✅apply/🔣️.mutation.json"),
            include_str!("../🧫️fixtures/🧬️mutations/🗂️rename-product-group/✅apply/🔣️.after.json"),
            include_str!("../🧫️fixtures/🧬️mutations/🗂️rename-product-group/✅apply/🔣️.outcome.json"),
        ),
        "introduce-product" => (
            include_str!("../🧫️fixtures/🧬️mutations/📦️introduce-product/✅apply/🔣️.before.json"),
            include_str!("../🧫️fixtures/🧬️mutations/📦️introduce-product/✅apply/🔣️.mutation.json"),
            include_str!("../🧫️fixtures/🧬️mutations/📦️introduce-product/✅apply/🔣️.after.json"),
            include_str!("../🧫️fixtures/🧬️mutations/📦️introduce-product/✅apply/🔣️.outcome.json"),
        ),
        "retire-product" => (
            include_str!("../🧫️fixtures/🧬️mutations/🚫️retire-product/✅apply/🔣️.before.json"),
            include_str!("../🧫️fixtures/🧬️mutations/🚫️retire-product/✅apply/🔣️.mutation.json"),
            include_str!("../🧫️fixtures/🧬️mutations/🚫️retire-product/✅apply/🔣️.after.json"),
            include_str!("../🧫️fixtures/🧬️mutations/🚫️retire-product/✅apply/🔣️.outcome.json"),
        ),
        "rename-product" => (
            include_str!("../🧫️fixtures/🧬️mutations/🏷️rename-product/✅apply/🔣️.before.json"),
            include_str!("../🧫️fixtures/🧬️mutations/🏷️rename-product/✅apply/🔣️.mutation.json"),
            include_str!("../🧫️fixtures/🧬️mutations/🏷️rename-product/✅apply/🔣️.after.json"),
            include_str!("../🧫️fixtures/🧬️mutations/🏷️rename-product/✅apply/🔣️.outcome.json"),
        ),
        "set-product-type5-evidence" => (
            include_str!("../🧫️fixtures/🧬️mutations/🖼️set-product-type5-evidence/✅apply/🔣️.before.json"),
            include_str!("../🧫️fixtures/🧬️mutations/🖼️set-product-type5-evidence/✅apply/🔣️.mutation.json"),
            include_str!("../🧫️fixtures/🧬️mutations/🖼️set-product-type5-evidence/✅apply/🔣️.after.json"),
            include_str!("../🧫️fixtures/🧬️mutations/🖼️set-product-type5-evidence/✅apply/🔣️.outcome.json"),
        ),
        "introduce-property-definition" => (
            include_str!("../🧫️fixtures/🧬️mutations/📐️introduce-property-definition/✅apply/🔣️.before.json"),
            include_str!("../🧫️fixtures/🧬️mutations/📐️introduce-property-definition/✅apply/🔣️.mutation.json"),
            include_str!("../🧫️fixtures/🧬️mutations/📐️introduce-property-definition/✅apply/🔣️.after.json"),
            include_str!("../🧫️fixtures/🧬️mutations/📐️introduce-property-definition/✅apply/🔣️.outcome.json"),
        ),
        "retire-property-definition" => (
            include_str!("../🧫️fixtures/🧬️mutations/🧽️retire-property-definition/✅apply/🔣️.before.json"),
            include_str!("../🧫️fixtures/🧬️mutations/🧽️retire-property-definition/✅apply/🔣️.mutation.json"),
            include_str!("../🧫️fixtures/🧬️mutations/🧽️retire-property-definition/✅apply/🔣️.after.json"),
            include_str!("../🧫️fixtures/🧬️mutations/🧽️retire-property-definition/✅apply/🔣️.outcome.json"),
        ),
        "introduce-subject" => (
            include_str!("../🧫️fixtures/🧬️mutations/🌳️introduce-subject/✅apply/🔣️.before.json"),
            include_str!("../🧫️fixtures/🧬️mutations/🌳️introduce-subject/✅apply/🔣️.mutation.json"),
            include_str!("../🧫️fixtures/🧬️mutations/🌳️introduce-subject/✅apply/🔣️.after.json"),
            include_str!("../🧫️fixtures/🧬️mutations/🌳️introduce-subject/✅apply/🔣️.outcome.json"),
        ),
        "retire-subject" => (
            include_str!("../🧫️fixtures/🧬️mutations/✂️retire-subject/✅apply/🔣️.before.json"),
            include_str!("../🧫️fixtures/🧬️mutations/✂️retire-subject/✅apply/🔣️.mutation.json"),
            include_str!("../🧫️fixtures/🧬️mutations/✂️retire-subject/✅apply/🔣️.after.json"),
            include_str!("../🧫️fixtures/🧬️mutations/✂️retire-subject/✅apply/🔣️.outcome.json"),
        ),
        "introduce-product-class" => (
            include_str!("../🧫️fixtures/🧬️mutations/🏷️introduce-product-class/✅apply/🔣️.before.json"),
            include_str!("../🧫️fixtures/🧬️mutations/🏷️introduce-product-class/✅apply/🔣️.mutation.json"),
            include_str!("../🧫️fixtures/🧬️mutations/🏷️introduce-product-class/✅apply/🔣️.after.json"),
            include_str!("../🧫️fixtures/🧬️mutations/🏷️introduce-product-class/✅apply/🔣️.outcome.json"),
        ),
        "retire-product-class" => (
            include_str!("../🧫️fixtures/🧬️mutations/🗑️retire-product-class/✅apply/🔣️.before.json"),
            include_str!("../🧫️fixtures/🧬️mutations/🗑️retire-product-class/✅apply/🔣️.mutation.json"),
            include_str!("../🧫️fixtures/🧬️mutations/🗑️retire-product-class/✅apply/🔣️.after.json"),
            include_str!("../🧫️fixtures/🧬️mutations/🗑️retire-product-class/✅apply/🔣️.outcome.json"),
        ),
        "introduce-product-series" => (
            include_str!("../🧫️fixtures/🧬️mutations/📚introduce-product-series/✅apply/🔣️.before.json"),
            include_str!("../🧫️fixtures/🧬️mutations/📚introduce-product-series/✅apply/🔣️.mutation.json"),
            include_str!("../🧫️fixtures/🧬️mutations/📚introduce-product-series/✅apply/🔣️.after.json"),
            include_str!("../🧫️fixtures/🧬️mutations/📚introduce-product-series/✅apply/🔣️.outcome.json"),
        ),
        "retire-product-series" => (
            include_str!("../🧫️fixtures/🧬️mutations/🗑️retire-product-series/✅apply/🔣️.before.json"),
            include_str!("../🧫️fixtures/🧬️mutations/🗑️retire-product-series/✅apply/🔣️.mutation.json"),
            include_str!("../🧫️fixtures/🧬️mutations/🗑️retire-product-series/✅apply/🔣️.after.json"),
            include_str!("../🧫️fixtures/🧬️mutations/🗑️retire-product-series/✅apply/🔣️.outcome.json"),
        ),
        "introduce-product-index" => (
            include_str!("../🧫️fixtures/🧬️mutations/🔎introduce-product-index/✅apply/🔣️.before.json"),
            include_str!("../🧫️fixtures/🧬️mutations/🔎introduce-product-index/✅apply/🔣️.mutation.json"),
            include_str!("../🧫️fixtures/🧬️mutations/🔎introduce-product-index/✅apply/🔣️.after.json"),
            include_str!("../🧫️fixtures/🧬️mutations/🔎introduce-product-index/✅apply/🔣️.outcome.json"),
        ),
        "retire-product-index" => (
            include_str!("../🧫️fixtures/🧬️mutations/🗑️retire-product-index/✅apply/🔣️.before.json"),
            include_str!("../🧫️fixtures/🧬️mutations/🗑️retire-product-index/✅apply/🔣️.mutation.json"),
            include_str!("../🧫️fixtures/🧬️mutations/🗑️retire-product-index/✅apply/🔣️.after.json"),
            include_str!("../🧫️fixtures/🧬️mutations/🗑️retire-product-index/✅apply/🔣️.outcome.json"),
        ),
        "introduce-geometry-object" => (
            include_str!("../🧫️fixtures/🧬️mutations/📐introduce-geometry-object/✅apply/🔣️.before.json"),
            include_str!("../🧫️fixtures/🧬️mutations/📐introduce-geometry-object/✅apply/🔣️.mutation.json"),
            include_str!("../🧫️fixtures/🧬️mutations/📐introduce-geometry-object/✅apply/🔣️.after.json"),
            include_str!("../🧫️fixtures/🧬️mutations/📐introduce-geometry-object/✅apply/🔣️.outcome.json"),
        ),
        "retire-geometry-object" => (
            include_str!("../🧫️fixtures/🧬️mutations/🗑️retire-geometry-object/✅apply/🔣️.before.json"),
            include_str!("../🧫️fixtures/🧬️mutations/🗑️retire-geometry-object/✅apply/🔣️.mutation.json"),
            include_str!("../🧫️fixtures/🧬️mutations/🗑️retire-geometry-object/✅apply/🔣️.after.json"),
            include_str!("../🧫️fixtures/🧬️mutations/🗑️retire-geometry-object/✅apply/🔣️.outcome.json"),
        ),
        other => panic!("mutate-iso16757-1: no committed fixture is registered for kind {other:?}"),
    }
}

/// 🔎️ Parses one embedded fixture file into the framework's own dependency-free `Json`.
#[cfg(feature = "sut")]
fn canonical(text: &str) -> Json {
    parse_json(text).unwrap_or_else(|error| panic!("committed fixture JSON must parse: {error}"))
}

/// 🎯️ The status the committed `🔣️.outcome.json` declares for one row — `applied`, `rejected` or
/// `no-op` — read out of the committed file rather than transcribed beside it, so the contract a
/// row is held to cannot drift away from the vector that states it.
#[cfg(feature = "sut")]
fn committed_status(kind: &str) -> String {
    let (_before, _mutation, _after, outcome) = fixture_text(kind);
    canonical(outcome).str("status")
}

/// 🏷️ The frozen outcome code a refusal or no-op row's committed `🎯️outcome` declares; empty for `applied`.
#[cfg(feature = "sut")]
fn committed_code(kind: &str) -> String {
    let (_before, _mutation, _after, outcome) = fixture_text(kind);
    canonical(outcome).str("code")
}
//#endregion 🔖️Fixtures

//#region 🔖️Carrier
/// 🧵️ The canonical carrier bytes as a comparable projection: the envelope preamble, every body line
/// as written, and the digest and length of what was emitted. `.dsl.semio` has no grammar document in
/// this repository — the committed `📖️.grammar.semio` is the repository-wide `payload = OCTET+`
/// placeholder — so the identity scenario compares the two implementations at the carrier level rather
/// than mapping carrier tokens onto the snapshot's enum spellings, a mapping nothing states. The
/// independent Python implementation builds the identical shape from ITS re-emission, and `digest` is
/// the coordinator's own sha256, so the two languages' bytes are directly comparable.
#[cfg(feature = "sut")]
fn carrier_projection(text: &str) -> Json {
    let (preamble, body) = text.split_once('\n').unwrap_or((text, ""));
    let body = body.strip_suffix('\n').unwrap_or(body);
    let lines = if body.is_empty() { Vec::new() } else { body.split('\n').map(|line| Json::String(line.to_string())).collect::<Vec<Json>>() };
    Json::Object(vec![
        ("preamble".to_string(), Json::String(preamble.to_string())),
        ("lines".to_string(), Json::Array(lines)),
        ("dslDigest".to_string(), Json::String(digest(text.as_bytes()))),
        ("dslLength".to_string(), Json::Number(text.as_bytes().len() as f64)),
    ])
}
//#endregion 🔖️Carrier

//#region 🔖️Subject
#[cfg(feature = "sut")]
mod subject {
    use semio_repo_test_host::{parse_json, Context, Json, Outcome};
    use semio_s_artifact_norm_iso16757_mutations::Iso16757Mutation;
    use semio_s_artifact_norm_iso16757_mutations::mutation_bridge::{apply_iso16757_mutation, inverse_iso16757_mutation};

    use semio_s_artifact_norm_iso16757_io::text::mutations::decode_iso16757_mutation_json;
    use semio_s_artifact_norm_iso16757_model::Iso16757Snapshot;
    use semio_s_artifact_norm_iso16757_io::binary::snapshot::encode_iso16757_pack;
    use semio_s_artifact_norm_iso16757_io::binary::snapshot::decode_iso16757_pack;
    use semio_s_artifact_norm_iso16757_io::text::snapshot::encode_iso16757_dsl;
    use semio_s_artifact_norm_iso16757_io::text::snapshot::decode_iso16757_dsl;
    use semio_s_artifact_norm_iso16757_io::text::snapshot::decode_iso16757_snapshot_json;
    use semio_s_artifact_norm_iso16757_io::text::snapshot::encode_iso16757_snapshot_json;
    use semio_repo_test_host::law;

    //#region 🔖️FixtureDecode
    /// 🧫️ Decodes the SAME committed fixture text `../🦀️.rs::fixture_text` embeds, through
    /// this subset's own production JSON bridge — real deserialization of the committed bytes, never
    /// a Rust literal transcribed beside them.
    fn snapshot_of(text: &str, label: &str, kind: &str) -> Result<Iso16757Snapshot, String> {
        decode_iso16757_snapshot_json(text).map_err(|error| format!("mutate-iso16757-1: the committed {label}-snapshot for {kind:?} must decode: {error}"))
    }

    fn mutation_of(text: &str, kind: &str) -> Result<Iso16757Mutation, String> {
        decode_iso16757_mutation_json(text).map_err(|error| format!("mutate-iso16757-1: the committed mutation payload for {kind:?} must decode: {error}"))
    }

    fn projection(snapshot: &Iso16757Snapshot) -> Result<Json, String> {
        parse_json(&encode_iso16757_snapshot_json(snapshot))
    }

    /// 🚨️ A failure message that names WHAT disagreed, in the same JSON the fixtures are written in,
    /// so a red scenario is readable without re-running anything.
    fn disagreement(what: &str, got: &Iso16757Snapshot, expected: &Iso16757Snapshot) -> String {
        format!("{what}\n     got: {}\nexpected: {}", encode_iso16757_snapshot_json(got), encode_iso16757_snapshot_json(expected))
    }
    //#endregion 🔖️FixtureDecode

    //#region 🔖️Handlers
    /// 🎯️ Applies the row's mutation to the committed before-snapshot and asserts the result IS the committed
    /// after-snapshot, under whichever contract the committed `🎯️outcome` declares: an `applied`
    /// vector must be accepted without a diagnostic and must move the projection (`law::
    /// mutation_is_observable`), a `rejected` or `no-op` one must raise the committed outcome code and leave
    /// the document bit-identical. A handler that merely returned `Ok` would report a pass having checked nothing.
    pub fn mutate(kind: &'static str) -> impl Fn(&Context) -> Result<Outcome, String> {
        move |_ctx: &Context| {
            let (before, mutation, after, _outcome) = super::fixture_text(kind);
            let base = snapshot_of(before, "before", kind)?;
            let expected = snapshot_of(after, "after", kind)?;
            let mutation = mutation_of(mutation, kind)?;
            let status = super::committed_status(kind);
            let code = super::committed_code(kind);
            let applied = apply_iso16757_mutation(&base, &mutation);
            let current = match (status.as_str(), applied) {
                ("applied", Ok((snapshot, messages))) if messages.is_empty() => snapshot,
                ("applied", Ok((_snapshot, messages))) => return Err(format!("mutate-{kind}: the committed vector declares this mutation applied, yet it raised {messages:?}")),
                ("applied", Err(error)) => return Err(format!("mutate-{kind}: the committed vector declares this mutation applied, yet this implementation refused it: {error}")),
                ("rejected" | "no-op", Ok((snapshot, messages))) if !messages.iter().any(|message| message.ends_with(&format!(":{code}"))) => return Err(format!("mutate-{kind}: the committed vector declares {status} with {code}, yet it raised {messages:?} — the document came back as {}", encode_iso16757_snapshot_json(&snapshot))),
                ("rejected" | "no-op", Ok((snapshot, _messages))) => snapshot,
                ("rejected", Err(_error)) => base.clone(),
                (other, _) => return Err(format!("mutate-{kind}: unknown committed outcome status {other:?}")),
            };
            if current != expected {
                return Err(disagreement(&format!("mutate-{kind}: the applied document does not match the committed after-snapshot"), &current, &expected));
            }
            let (base_projection, mutated) = (projection(&base)?, projection(&current)?);
            if status == "applied" {
                law::mutation_is_observable(kind, &mutated, &base_projection, &[])?;
            } else if law::divergence(&mutated, &base_projection).is_some() {
                return Err(disagreement(&format!("mutate-{kind}: a rejected mutation must leave the document untouched"), &current, &base));
            }
            Ok(Outcome::with_raw(mutated.to_string().into_bytes(), mutated))
        }
    }

    /// ↩️ The metamorphic inverse law, asserted in role through `law::inverse_restores`: applying the
    /// kind and then its OWN computed inverse must restore the committed before-snapshot exactly —
    /// collection POSITION included, not merely membership. A kind the committed outcome declares
    /// `applied` must additionally produce a non-empty inverse, because a mutation that changes the
    /// document and reports nothing to undo silently breaks the event-sourced undo history.
    /// The projection carries BOTH the mutated and the restored document: projecting only the restored
    /// one would make every row of the table project the same value and the differential vacuous.
    pub fn inverse(kind: &'static str) -> impl Fn(&Context) -> Result<Outcome, String> {
        move |_ctx: &Context| {
            let (before, mutation, _after, _outcome) = super::fixture_text(kind);
            let base = snapshot_of(before, "before", kind)?;
            let mutation = mutation_of(mutation, kind)?;
            let original = projection(&base)?;
            let mut current = match apply_iso16757_mutation(&base, &mutation) {
                Ok((snapshot, _messages)) => snapshot,
                Err(error) => return Err(format!("inverse-{kind}: the forward mutation could not be applied to its own committed before-snapshot: {error}")),
            };
            let mutated = projection(&current)?;
            let steps = inverse_iso16757_mutation(&mutation, &base).expect("valid retained mutation inverse fixture");
            if super::committed_status(kind) == "applied" && steps.is_empty() {
                return Err(format!("inverse-{kind}: this kind changes the document, so its computed inverse must not be empty"));
            }
            for step in &steps {
                current = apply_iso16757_mutation(&current, step).map_err(|error| format!("inverse-{kind}: an inverse step was rejected: {error}"))?.0;
            }
            let restored = projection(&current)?;
            law::inverse_restores(kind, &restored, &original)?;
            if current != base {
                return Err(disagreement(&format!("inverse-{kind}: undoing the mutation did not restore the before-snapshot"), &current, &base));
            }
            let projection = Json::Object(vec![("mutated".to_string(), mutated), ("restored".to_string(), restored)]);
            Ok(Outcome::with_raw(projection.to_string().into_bytes(), projection))
        }
    }

    /// 🔁️ The real committed document through every encoding it has. The DSL carrier is deliberately
    /// byte-preserving here — the committed file IS this printer's own canonical output — so
    /// `law::carrier_is_exact` is the correct half of the identity law and the usual
    /// no-byte-pass-through inequality would be the wrong claim. What proves the document was PARSED
    /// rather than copied is the agreement of three independently written codecs: the hand-written
    /// DSL grammar, the hand-written binary pack protocol, and the JSON projection. A shortcut that
    /// handed back its input bytes could not survive the pack leg.
    pub fn round_trip(ctx: &Context) -> Result<Outcome, String> {
        let text = String::from_utf8(ctx.input_bytes(super::DSL_ASSET)?).map_err(|error| format!("identity-round-trip: the committed ISO 16757 artifact is not UTF-8: {error}"))?;
        let parsed = decode_iso16757_dsl(&text)?;
        let reprinted = encode_iso16757_dsl(&parsed);
        law::carrier_is_exact(reprinted.as_bytes(), text.as_bytes())?;
        let reparsed = decode_iso16757_dsl(&reprinted)?;
        if reparsed != parsed {
            return Err(disagreement("identity-round-trip: printing the document back to DSL and reparsing it lost content", &reparsed, &parsed));
        }
        let repacked = decode_iso16757_pack(&encode_iso16757_pack(&parsed))?;
        if repacked != parsed {
            return Err(disagreement("identity-round-trip: encoding the document to a pack and decoding it back lost content", &repacked, &parsed));
        }
        let rejson = decode_iso16757_snapshot_json(&encode_iso16757_snapshot_json(&parsed))?;
        if rejson != parsed {
            return Err(disagreement("identity-round-trip: encoding the document to JSON and decoding it back lost content", &rejson, &parsed));
        }
        let twin = decode_iso16757_pack(&ctx.input_bytes(super::PACK_ASSET)?)?;
        if twin != parsed {
            return Err(disagreement("identity-round-trip: the committed binary twin decodes to a different document than the committed text artifact", &twin, &parsed));
        }
        law::round_trip_preserves(&projection(&repacked)?, &projection(&parsed)?)?;
        Ok(Outcome::with_raw(reprinted.as_bytes().to_vec(), super::carrier_projection(&reprinted)))
    }
    //#endregion 🔖️Handlers
}
//#endregion 🔖️Subject

//#region 🔖️Registration
/// 🧭️ Registration entry point the generated host calls. Registration is by FULL expanded scenario
/// id, so the loop mirrors the feature's `Examples` tables exactly. SUBJECT role only: the reference
/// answer now comes from the independent Python implementation registered as this subset's oracle, and
/// registering this repository's own answer on the oracle side as well would compare it with
/// itself.
pub fn adapter() -> Adapter {
    #[allow(unused_mut)]
    let mut built = Adapter::new("rust");
    #[cfg(feature = "sut")]
    {
        for kind in KINDS {
            built = built.subject(&format!("mutate-{kind}"), subject::mutate(kind)).subject(&format!("inverse-{kind}"), subject::inverse(kind));
        }
        for row in ROWS {
            built = built.subject(&format!("mutate-{row}"), subject::mutate(row));
        }
        built = built.subject("identity-round-trip", subject::round_trip);
    }
    built
}
//#endregion 🔖️Registration
