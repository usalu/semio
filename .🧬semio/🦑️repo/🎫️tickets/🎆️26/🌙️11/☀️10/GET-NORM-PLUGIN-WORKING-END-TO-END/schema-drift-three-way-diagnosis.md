# Schema drift: first divergent inputs and wire ownership

Read-only inspection of the failing schema-sync report from snapshot `ea1c71497dac`; no schema or wire files were changed. Paths below are relative to each standard’s `🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema`. Live files can move while the replica is held; recheck before applying any fix.

## EN 1997: FoundationLoadCase

The first reported discrepancy is `FoundationLoadCase`: root `🔣️.json` has eight original properties and `additionalProperties: false`, but omits `precautionReference`, `precautionAssessment`, and `precautionConclusion`. Snapshot `📸️snapshot/🔣️.json` declares all three as optional nullable strings with null defaults; current snapshot TypeScript declares them optional nullable strings, and snapshot protobuf assigns optional string tags 9–11. The native model and SQL archive also contain them. Consequently the root schema rejects an input already represented by current wire and model.

Independently safe narrow source-authored correction: add precisely those three optional nullable string properties to the root FoundationLoadCase, matching the snapshot contract without making them required. Validate the root schema against inputs containing each value and null, and verify any associated root twins separately. Do not copy the full snapshot or regenerate across standards. This does not resolve the separate SpreadFoundation property ordering or the diff checker’s snake_case comparison.

## EN 1993: En1993Artifact

The first reported discrepancy is property order: root `🔣️.json` and root TypeScript put `cases` first, followed by `annex`; snapshot JSON, snapshot TypeScript and native `En1993Snapshot` put `annex` first and `cases` last. These are the same named fields at this boundary, but the schema checker also reports root TS-reader field drift, and proto/GraphQL ordering drift. Moving an authoring property can change generator output and protobuf numbering; coordinate canonical artifact versus snapshot ordering and tags before correcting it. Do not assume order-only findings authorize wholesale regeneration.

## EN 1998: tank shell

The first mismatch is `En1998TankShellSection.quality`: root JSON constrains it to `unconfirmed | normal | quality | very-high`, snapshot TypeScript expresses that same union, while native snapshot stores a plain `String`. The next native discrepancy is assessment `scope`, likewise constrained in JSON and TypeScript but stored as a String. Root JSON includes `tankShellAssessments`; root TypeScript, protobuf and GraphQL are reported missing it; snapshot TypeScript and Rust include it, although their ordering diverges from snapshot JSON. Mutation `open-tank-shell-assessment` additionally uses an untyped JSON object where native and TS use a typed record.

This is a three-way admission and wire-contract disagreement, not a harmless formatting repair: decide whether the native model should enforce enum variants or preserve unknown documentary evidence, and reconcile typed mutation admission and ordering/field tags with the active owner before changing source or twins. The failed strict twin checker also reports generated changes to this mutation and other shell events; do not mass-regenerate.

The suite reported 39 structural mismatches (16 fields, 12 order, 9 type, 2 missing-type) and 42 strict twin drift/style findings across the three standards. The examples above identify the first actionable divergence, not an exhaustive audit.

## EN 1997 narrow correction and witness

Root FoundationLoadCase now declares the three nullable optional precaution strings with null defaults, matching the current snapshot wire. The neutral JSON fixture and independent Ajv test cover omitted, present, null, unknown field and wrong-type cases. The present case failed before the source edit; all five cases passed afterward.

The later live structural checker reported 2,748 units, 3,197 Rust types and 42 mismatches: 19 fields, 12 order, 9 type and 2 missing-type. The original root Rust mismatch is gone, while root TypeScript, its reader, protobuf and GraphQL each still lack the three fields. Additional shared compliance drift is present in the later live report. The 39-to-42 change is therefore not a stable isolated comparison against the earlier shared snapshot. No twins were regenerated and the broad suite is still expected to fail.

## EN 1997 root wire completion

Root FoundationLoadCase TypeScript interface and reader, protobuf and GraphQL now mirror the existing snapshot’s three optional nullable strings. Protobuf appends tags 9–11, preserving every existing field and tag. An independent Ajv schema witness and the root and snapshot readers exercised the same five neutral cases: omitted, present, null, unknown member and wrong type. The root reader rejected the present case before the change; afterward both tests passed (15 assertions).

The later live structural checker reports 38 mismatches: 15 fields, 12 order, 9 type and 2 missing-type, down from 42/19 fields immediately before the twin updates. No FoundationLoadCase mismatch remains in that report. Other EN 1997 ordering/diff, EN 1993, EN 1998 and shared compliance drift remain; no mass generation was performed.

## EN 1998 shell admission review

Read-only follow-up: root and snapshot JSON restrict section quality to unconfirmed/normal/quality/very-high and assessment scope to unconfirmed/cylindrical-steel; snapshot TypeScript carries those unions. Native snapshot fields are strings and SQLite writes their exact text. Native open and basis mutation handlers admit only the two scope strings; document-section mutation checks the section identity but does not impose a quality enumeration. The elastic formula maps only normal/quality/very-high and returns no limit for every other string; assessment evaluates unmatched scope as unverified. Therefore turning the native fields into enums or broadening JSON would choose a policy for preserved unknown evidence, not merely repair a type spelling. Leave for the shell owner’s reconciliation.

One reported mutation type mismatch is checker interpretation: open-tank-shell-assessment JSON uses an allOf with an external reference to the typed snapshot assessment and a zero-section constraint. Its committed TypeScript reader calls the snapshot assessment reader and explicitly rejects nonempty sections; native open mutation also refuses nonempty sections. The shared semantic invariant is a typed empty assessment, not an unconstrained object. A safe narrowly scoped follow-up is to improve the schema checker’s allOf/external-ref resolution and test this case without changing admission semantics or replacing the manually constrained reader with generated generic JSON. A checker change needs its own independent regression and proof that its resolution handles the referenced schema and retained maxItems constraint; none was made in this read-only review.

The root artifact’s missing shell collection and its output twins cannot be regenerated blindly: snapshot Rust and root JSON place the collection at the end, snapshot TypeScript places it after tanks, and committed protocol twins omit it. Decide wire order and tags with the owner before projecting that collection.

## Narrow allOf checker correction

The structural checker now recognizes a referenced external snapshot object narrowed by required typed arrays with `maxItems: 0`, only after resolving the local snapshot and matching its `$id` and target definition. Unsupported intersections, missing or unrelated references and contradictory or invalid constraints retain the prior untyped-object result. The source schema node remains attached to the checker field; this is representation resolution, not a new general constraint-equivalence checker.

The focused mutation check initially reported three mismatches in `20261213T180936564Z-86558-w6ji6p`; afterward `20261213T181228933Z-89268-tpgt81` reported one: the independently existing scope enum versus native String. No production schema or reader changed. The new Python regression verifies resolution and preservation of the original empty-array constraint, rejects unsupported forms, and exercises enum and wire-order drift. Independent Ajv validates the real referenced schema and checks that a nonempty sections array fails its `maxItems` rule. The registered focused suite passed two tests and six assertions (`20261213T181246321Z-89466-yeehlt`).

## Shared CheckResult evidence-only wire

Rust models evidence_only as bool, with false omitted/defaulted by serde. JSON permits an omitted or boolean evidenceOnly and rejects null. The shared TypeScript interface and strict reader now accept an optional boolean, GraphQL has nullable Boolean for absent output, and protobuf appends optional bool tag 16 while preserving existing tags 1–15. Explicit false remains distinguishable from omission in the reader and proto presence; no null is accepted by the JSON reader. The neutral fixture plus independent Ajv and reader test failed before and now passes 8 tests / 92 assertions, covering true, false, omission and null.

The later live full structural checker reports 32 mismatches (12 order, 11 fields, 7 type, 2 missing-type), with no CheckResult mismatch. Separate shared Quantity proto/GraphQL enum findings remain untouched. No broad twin regeneration was performed.

## EN 1997 SpreadFoundation declaration order

Root and snapshot JSON and native Rust agree that base-interface friction and reference precede loadCases. Root and snapshot protobuf and GraphQL declarations now use that same order, preserving all field types and protobuf tags: loadCases 7, friction 8, reference 9. A neutral fixed protobuf wire payload was decoded independently with protobufjs through both schemas, with all nine tags verified: 2 tests and 30 assertions passed. The full structural checker fell from 32 to 28 mismatches, with order findings reduced from 12 to 8 and no remaining SpreadFoundation finding; other categories remained 11 fields, 7 type and 2 missing-type. Diff declarations and other standards were untouched.

## EN 1997 footing patch: unresolved wire semantics

Read-only inspection: native En1997FootingsPatch explicitly derives both serde and value codecs with camelCase and defaults; its Rust fields are snake_case only internally. The checker strips line comments before parsing, and the doc comment between the attributes and struct becomes a blank line, apparently separating the attributes from its struct matcher. Renaming native fields to silence this finding would not be justified. A targeted parser regression must establish the exact failure before altering the checker or moving source documentation.

Native field order and the committed TypeScript interface, protobuf and GraphQL place loadCases before the four evidence/clear fields. JSON and the TypeScript reader place loadCases last. Protobuf currently assigns loadCases tag 6 and the evidence/clear fields tags 7–10; those tags must remain unchanged. The native patch uses Option for the four fields: omitted or null does not set a value; clear=true takes precedence over a simultaneous value, and absorption and inverse preserve this explicit clearing. loadCases is a defaulted list delta, not a nullable scalar.

No source correction was made: a safe change requires a native serialized/value-codec and apply/inverse witness for omitted, null, value, clear=true, conflicting value plus clear, and nonempty loadCases, together with independent protobuf decoding that preserves tags. Until that is available, choosing an order or changing the checker risks concealing real default/clear behavior.

## Attached Rust attributes and footing patch order

The schema checker now retains attached attributes when stripped doc comments or blank lines occur before a struct. A neutral three-case fixture tests camelCase across a doc comment, across a blank line, and no leakage across an intervening item; it failed before and passes after, including through the registered Bun test.

The footing patch JSON property and TypeScript reader order now place loadCases before evidence fields, matching native, interface, protobuf and GraphQL declarations without changing any field types or tags. Independent TypeScript reader and protobufjs fixed-byte tests cover omitted fields, nulls, explicit values/clear flags and an empty nested delta (1 test, 15 assertions). The broader checker now reports 25 findings: 10 fields, 5 order, 7 type, 2 missing-type and 1 optional. The latter is loadCases: the schema allows omission and native declares a non-Option field with enclosing serde/value default; the checker records but does not apply the parsed default. This newly visible default handling needs its own semantic regression; no claim is made that the native apply/inverse behavior was executed in this lightweight run.

## Container defaults and next candidate

The checker now treats a missing non-nullable schema field as admissible when its enclosing Rust type explicitly declares a bare default in both serde and value codecs. It does not infer a null value from a missing-value default, or apply a nested type’s default to its parent, or assume serde-only, value-only, default_controlled, or custom default-function syntax. Required schema fields retain their existing comparison. Seven neutral Rust cases and four required/nullable comparison cases pass; the registered Bun attribute/default tests pass 2/2. Full structural findings declined from 25 to 24 and the footing loadCases optional finding disappeared.

The strongest next candidate is EN 1993 root artifact declaration order: root JSON and its TypeScript interface put cases first; native snapshot, snapshot JSON/TS, root reader, protobuf and GraphQL place it last. The root reader does contain cases; the checker labels its order discrepancy as fields. A narrow root JSON/interface reorder may align these owners without touching protobuf tags, but it should be accompanied by an independent complete artifact reader witness and coordinated with the active EN 1993 owner. No EN 1993 source was changed in this audit.

## EN 1993 artifact order

Root artifact JSON and its TypeScript interface now place cases last, matching the native, snapshot, reader, protobuf and GraphQL owners. Field definitions and protobuf tags are unchanged. The committed complete office fixture passes independent Ajv validation and both artifact/snapshot readers; the field-order assertion failed before and the full witness now passes (1 test, 4 assertions). The structural checker fell 24 to 20 findings: order 5 to 2, fields 10 to 9, type 7 and missing-type 2 unchanged. All four prior EN 1993 findings had the same root-order cause and are now absent.

## Shared quantity enum wire

The Quantity enum findings were genuine missing members rather than protobuf casing normalization: both protobuf and GraphQL omitted EnergyPerArea, PowerPerPerson, FanPower and MassPerArea. They now include all four in schema declaration order. Original protobuf numeric assignments 0–19 are unchanged; new members use 20–23. A neutral numeric-wire fixture decoded through independent protobufjs and GraphQL schema introspection verifies all 24 tags, four new byte values and full enum membership (1 test, 29 assertions). The structural checker dropped from 20 to 18 findings, all remaining in EN 1998 shell scope (5 type, 9 fields, 2 missing-type, 2 order).

Focused read-only strict twin projection on shared compliance returned GraphQL identical and protobuf drift. The owning protobuf enum renderer assigns numbers from declaration index and exposes no persisted enum tag mapping in enumDeclaration; regenerating would renumber previously assigned Quantity values 12–19. The message renderer also assigns field tags by declaration order, so the newly inserted evidenceOnly position can renumber existing CheckResult fields. The committed protobuf twin intentionally retains the existing numeric contracts. Generator reconciliation needs an owned schema annotation and independent regressions for both enum values and message fields; no generator was changed in this audit.

## Schema-owned protobuf enum numbers

TypeScript and Rust protobuf twin renderers now accept x-semio-protobuf-enum-numbers, an exact member-to-int32 map with unique values and zero on the first proto3 member. Missing members, extras, duplicates, nonintegers and nonzero first values are refused; absent metadata preserves the previous ordinal projection. QuantityKind declares all 24 existing/new stable numbers. The TypeScript renderer and independent protobufjs tests pass 3 tests / 41 assertions, including reorder and malformed maps; matching Rust tests use the same neutral vectors but native compilation has not run. Rustfmt parsed the native source and reported formatting differences. The focused strict twin report now reaches CheckResult field numbering as its sole protobuf drift; GraphQL is identical. Schema annotation registry and message-field numbers are coordinated separately.

## EN 1998 snapshot shell order

The snapshot TypeScript interface and reader now place tankShellAssessments last, matching the authored snapshot JSON and native Rust field order. Existing complete office and two documented shell fixtures validate with independent Ajv and round-trip through the reader unchanged; the output-order assertion failed before and the witness now passes (1 test, 4 assertions). Structural findings fell from 18 to 16, removing one fields and one order finding. No protobuf tag, input admission, shell enum or root artifact contract was changed.

## EN 1998 root shell exposure boundary

Read-only follow-up: root and snapshot protobuf both lack the assessment and section message types themselves, not merely the collection field. Root TypeScript and GraphQL likewise lack both typed definitions and the collection; artifact protobuf tags 1–23 are occupied. Root and snapshot JSON schemas do define both records, with no x-semio-formats exclusion. Exposing them therefore requires new cross-format type/field contracts, a tag decision and resolution of the documented native String versus schema enum admission boundary. No wire source was changed in this audit.

## EN 1997 friction and precaution projections

The authored foundation and interface mutation schemas admit an omitted or null friction angle, and finite numbers from 0 inclusive to 90 exclusive. The snapshot and interface mutation TypeScript readers now use the same range. The diff GraphQL types expose the already-authored nullable numeric, text and Boolean fields for interface and load-case precaution evidence. The independent Ajv and GraphQL regression failed before these changes. The final focused run `20261213T192604965Z-39412-wkdgup` passed six tests and 79 assertions, including the previous protobuf wire witnesses. Existing field numbers were preserved.
