# XLSX Vacant Cells and Missing Rows

December 13, 2026, 20:28 CET.

## What changed

The staged forward-paste scheduler now handles holes in existing rows and creates absent rows for number, Boolean, inline text and error values. An empty value over a vacancy advances the same cursor without producing a cell. Payloads retain the original coordinate and source index, including when input cells arrive out of row order.

In an existing row, the cell moves into the original row's journal before its edit is accepted. For an absent row, the row owner counts nonempty payloads from the existing ordered index, reserves the row once, and accepts a cell only after moving its authored node. The finished row reaches the sheet journal before the row boundary is acknowledged. The next target stays authenticated across a preceding row flush.

The worksheet storage keeps the vacancy and missing-row owners at stable addresses in its existing allocation. The completion and release paths check both owners for outstanding custody. The previous missing row can flush while the next occupied cell is already prepared.

## Problems found and fixed

- Work denial now leaves the cursor, node ownership and journals unchanged. One-item-short trials precede every funded vacancy action in the integrated case.
- A missing row previously needed a separate caller-provided row projection and final append. The staged boundary now uses the resident row owner and checks the scheduler summary before authoring the final row output.
- A coarse exclusivity check would have blocked a missing-row flush whenever the next occupied target was prepared. The new missing-row flush borrows the resident row without taking the cell preparation.
- Cancellation can release a held vacancy and the earlier unfinished row without advancing the scheduler. A foreign work issuer cannot release the witness.

## Verification

- Eleven modeled Rust tests passed in repository run `20261213T192814013Z-67471-qmny3q`. The composed test uses the real staged placement driver, ordered index, vacancy witness, scalar author, row owner, and journal handoffs with modeled allocation effects. It verifies a shuffled six-cell paste spanning one original row and two missing rows. lxml and openpyxl independently confirmed the exact rows, values, missing cells and untouched XML. This test assembles the final XML from the admitted journal outputs.
- Twenty-one storage tests passed in run `20261213T192717633Z-66750-6nivwe`. They use the actual staged storage and boundary routing, model the resident preparations, and exercise the real row append and sheet merge. lxml and openpyxl verified four frozen worksheet results.
- The occupied-text agent staged bounded OOXML escaping separately. Thirteen modeled Rust tests and lxml verified the emitted lexical form. Openpyxl did not decode the escape spellings, so logical decoding still needs a compatible independent reader. Existing rich-text replacement remains open. See [the occupied inline-text evidence](🗑️generated/store-array-occupied-inline-escaped/README.md).

## Release forecast and resources

The next checkpoint is one controller spanning the occupied and vacant paths, row completion, cancellation and diff publication. The release gate remains a compile at an authoritative repository revision, a mounted editor paste, undo, redo, save and independent reopen, followed by user-path performance and cross-platform checks. The unchanged operation still needs a durable Hub transition. Risk is concentrated at the native Store and Hub interfaces and in workbook shapes the scalar fixtures do not cover. There is no defensible release date until the mounted build runs. The target for the first smoke is the first working session with an admitted build of the authoritative candidate.

I used three native agent lanes for escaped-text implementation, row-interface audit and fleet verification. Native fixture and storage tests ran locally. At the 20:28 CET sample, the host reported 10 cores, 16 GiB RAM, 7.1 GiB available memory and normal memory pressure. OS free disk was approximately 4.2 GiB and build disk status was hard. The most recent auditable fleet readiness check showed zero ready workers in an incomplete view. A later fleet status request reached the local reporting tool but returned no fleet readiness section. The resource limit at this checkpoint was disk admission and access to an authoritative build. CPU was below saturation. The candidate stays in the ticket to preserve concurrent product changes and local recovery data.

## Development speed

1. Give `repo` lease-scoped verification of a candidate patch against a pinned workspace digest. Publish source only through an explicit compare against the preimage. This would let agents test and coordinate during coordinator or replica failure without putting work into the shared live tree.
2. Run the same language-neutral mutation and history fixtures through the native package, mounted Store and UI. Make the first level available without a full graph build. Keep the independent workbook reader in the suite so application and framework changes can share expected results.
3. Put common work grants, cancellation and custody transitions behind reusable framework contracts. Test each contract with exact and short grants in the framework. App tests can then focus on worksheet semantics and cross-layer handoffs.
4. Prioritize a fleet readiness probe that proves build admission, source revision equality and sufficient disk. Treat worker rollout and lease-aware cache reclamation as one supervised recovery path. Measure time to first useful test and frequency of disk admission refusals before and after these changes.

See [the broader progress and throughput assessment](xlsx-progress-development-speed-dec13.md).
