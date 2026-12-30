# Portable weather snapshot mount

The Energy snapshot now owns a nullable `portableWeather` alongside the selected `weatherLink`. A capture contains its own exact pinned link and paged UTF-8 source; `selected_portable_weather()` only exposes an eligible capture when that link equals the selected link. An old capture remains retained across a link change, so restoring the prior link can select it again. The selected link and stored capture are therefore intentionally independent authorities; no caller may infer that an arbitrary stored capture matches the selected link.

The field is mounted through the public, reference, and original schemas and their TypeScript, GraphQL and protobuf counterparts; the original sealed owner, reference value, state projection, retained root diff, genesis, direct document and reference conversion, and the reference Pack record. Genesis admits one additional sealed field and advances through 21 stages. Root diff fixed work was increased for the additional retained field. SQLite persistence is integrated separately; see `portable-weather-sqlite.md`.

All 1,316 Energy JSON fixture documents identified by the `energy.model` schema plus model and weatherLink fields received an explicit null `portableWeather`, using JSON structural edits that preserved other values and source formatting. The original and native snapshot fixture field lists were updated separately. No migration or legacy read path was introduced by these fixture edits.

Validation evidence:

- Language-neutral selection fixture, AJV and D3 identity oracle: `portable-selection.test.ts`, one passing test and twelve assertions, repo run `20261228T041126367Z-30072-9lk70i`.
- Original document and public snapshot AJV schema tests, including a populated capture and refusal of a head pin or non-string source: four passing tests and 39 assertions, repo run `20261228T042134402Z-58207-sqwhyo`.
- Tree-sitter Rust syntax parsing reported zero errors for the native original owner, genesis, direct carrier, original tests, reference owner, root diff, reference Pack codec, and top-level artifact schema. This is grammar validation only.
- Native root test added for receiving, exact selected-link behavior, document/reference round trip and retirement. It has not been compiled or run.

Remaining integration and risks:

- Native Rust compilation, full workspace integration, funded original and SQLite Pack round trips, cancellation, work receipts and retirement tests remain unverified. In particular, derived native receive and serialization trait implementations must be confirmed by the coordinated build.
- The snapshot mount alone did not implement capture mutation or consumption by the annual simulation path; the subsequent authored mutation is described below. The direct synchronous reference conversion clones or flattens the source and does not establish a bounded interactive path for an 8 MiB capture.
- The root direct decoder and SQLite decoder reject ineligible captures. A caller of the low-level derived native receiver must still validate before treating stored content as a capture; `selected_portable_weather()` performs that eligibility check.


## Reversible mutation preparation

The reference diff now has a tagged `PortableWeatherDelta`, so an absent diff, clearing a capture, and replacing a capture remain distinguishable on the wire. Its compound constructor sets both the selected link and complete optional capture, `absorb` includes the capture, apply prepares both before installation, and `inverse` reads both from the same original reference document. The original retained diff already stages and applies both sealed fields in one root patch. An actual cold reference inverse/codec test and a native retained patch/identity/receipt test were added, but neither Rust test has been compiled or run.

Neutral fixture `portable-weather-mutation.json` covers new and replacement captures and restoration of a mismatched historical capture. Its independent SQLite model passed with six assertions, together with the original snapshot AJV tests, repo run `20261228T042621921Z-72986-gxx37b`. This models the intended transition; it does not exercise Rust mutation dispatch.

At this intermediate point the authored operation was still pending; the subsequent implementation and its verification limits are described below.

The schema additionally accepts the tagged reference diff form and a missing unchanged model branch. The current snapshot/diff AJV suite passes five tests and 43 assertions (`20261228T043207403Z-11572-is7a25`). Rust grammar parsing is green for the new native inverse test and reference diff unit test, but is not a compiler or execution verdict.


## Authored weather mutation and current verification

The shared source now registers `SetPortableWeather` in the weather crate and aggregate mutation. Public producer API: `mutations::SetPortableWeather { weather_link: Option<ArtifactLink>, portable_weather: Option<PortableWeather> }.into()`. Its schema, TypeScript, GraphQL and protobuf facets, DslRecord binding, native decode derive, cold diff and inverse, native leaf bridge and aggregate target/action dispatch were added. The native preparation independently stages and seals the new optional link and capture, prepares both prior values, publishes both sealed fields in one root diff, and constructs one inverse from the prior pair. Its no-op comparison checks both links and then scans the paged UTF-8 bytes in bounded fragments, including across unequal chunk boundaries; it never flattens the source.

The native owned-receive, cold inverse and DslRecord test and native payload receiving test with a source larger than 4 KiB have been authored but **not compiled or run**. The previous preparation driver used obsolete APIs and was replaced with a compilable-shape receiving test; denied grants, every-prefix cancellation, no-op across different chunk splits, native work quotes and physical receipts still need executable coverage. Runtime release is conditional on those tests and coordinated compiler results. The remote-only fleet test was cancelled after it failed to return for more than a minute; it produced no test result. The currently passing independent AJV and SQLite suite is seven tests / 54 assertions, repo run `20261228T045005853Z-73381-uzlco9`; it does not exercise the native mutation.
