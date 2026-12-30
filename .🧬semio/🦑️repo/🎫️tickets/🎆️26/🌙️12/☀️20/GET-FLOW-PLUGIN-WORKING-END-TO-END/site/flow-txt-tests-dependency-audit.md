# Flow TXT test-named library dependency audit

The current `wEqpfEj/l/unit-graph-release-00-lean.json` for held cut `2c2ca7db0ecd` contains `semio_s_artifact_stdio_txt_tests` as a WASIP2 **library**, not a test invocation. A shortest root path is `flow_component → flow → flow_flow → flow_flow_mutations → flow_flow_exchange → stdio_exchange_graph → stdio_exchange_table → stdio_csv → stdio_txt → stdio_txt_tests`. The `txt_tests` crate is the artifact’s path-preserving production assembly despite its location/name: TXT root unconditionally reexports its editor/viewer apps, artifact definitions and contributions, format/native codecs, IO registry, and mounted standard/subset behavior. Its mirror also places actual law modules behind `#[cfg(test)]`. Simply removing or gating this crate would amputate real TXT behavior.

The graph has only one direct parent of that test-named library: `semio_s_artifact_stdio_txt`. The latter has six direct parents, all CSV packages: `stdio_csv`, `stdio_csv_editor`, `stdio_csv_io_registry`, `stdio_csv_mutations`, `stdio_csv_schema`, and `stdio_csv_snapshot`. Across every Rust source file in the held CSV artifact, only two refer to the full TXT crate: its TXT serializer and deserializer use `semio_s_artifact_stdio_txt::TxtSnapshot`. They construct and parse the TXT carrier while retaining the CSV codec behavior. The full TXT root reexports `schema::snapshot::TxtSnapshot`; `semio_s_artifact_stdio_txt_schema` directly reexports that same canonical type, so importing it from the schema owner can preserve the public type and functions without fabricating a replacement.

A narrowly owned future source cut is therefore to switch both CSV TXT codec imports to the canonical TXT schema package, replace/remove all six CSV package-manifest dependencies on full TXT according to the actual compiled module mounts, and retain every existing serializer/deserializer and registration. The captured graph supports this as a possible elimination of the full TXT and test-named library path; verify the resulting actual graph and every target before claiming success. The CSV workspace dependency, six package manifests and both codec source files in live are byte-identical to the held cut. Such a source cut cannot change the active frozen attempt and was not made here.

Existing checks include CSV editor `natural_file_route_exports_edited_csv_bytes_and_reopens_them` (`✏️editor/🧪️tests/🔬️unit/🦀️.rs:337`), which verifies an edited CSV file with the independent `csv` crate and reopening. The CSV example subset has `demo_subset_integrated_roundtrip` and the SQLite owner has native carrier laws. These are useful parity checks but do not by themselves establish the specific TXT carrier serializer/deserializer route; add a focused typed carrier roundtrip with independent CSV reference, then run appropriate native and WASIP2 checks and graph inspection. No test or compiler was run in this audit.

Read-only repo runs `20261229T185239197Z-35876-cs366m`, `20261229T185309145Z-37074-86cwyq`, `20261229T185333147Z-37914-dcq39s`, `20261229T185345026Z-38311-q1ifsw`, and `20261229T185403327Z-38953-7wcugh` establish the graph, type owner, source references and live/cut equality.


## Exact boundary, graph counterfactual and locks

Under `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📊️csv/`, the six graph-parent package manifests are:

- `📦️packages/🦀️rust/Cargo.toml` (`semio-s-artifact-stdio-csv`)
- `🏅️standards/🔖️rfc4180/🪆️subsets/✳️any/✏️editor/👥️presence/🧬️schema/📦️packages/🦀️rust/Cargo.toml` (`semio-s-artifact-stdio-csv-editor`)
- `🏅️standards/🔖️rfc4180/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/Cargo.toml` (`semio-s-artifact-stdio-csv-io-registry`)
- `🏅️standards/🔖️rfc4180/🪆️subsets/✳️any/🧬️schema/🧬️mutations/📦️packages/🦀️rust/Cargo.toml` (`semio-s-artifact-stdio-csv-mutations`)
- `🏅️standards/🔖️rfc4180/🪆️subsets/✳️any/🧬️schema/📦️packages/🦀️rust/Cargo.toml` (`semio-s-artifact-stdio-csv-schema`)
- `🏅️standards/🔖️rfc4180/🪆️subsets/✳️any/🧬️schema/📸️snapshot/📦️packages/🦀️rust/Cargo.toml` (`semio-s-artifact-stdio-csv-snapshot`)

The CSV workspace manifest `Cargo.toml:68` owns the current full-TXT workspace dependency. The two leaves are mounted by the mutations package mirror at `🏅️standards/🔖️rfc4180/🪆️subsets/✳️any/🧬️schema/🧬️mutations/📦️packages/🦀️rust/🪞️mirror/🦀️.rs:82,103`; CSV root reexports those modules at `🦀️.rs:73–74`. Static source search found no other full-TXT identifier in any CSV Rust source. Therefore the mutations package is the identified owner requiring a direct canonical TXT-schema dependency for those two bridge leaves; the other five full-TXT dependencies appear unused. Do not remove bridge mounts or change the full TXT root to obtain this cut.

A read-only graph traversal removing precisely the six captured CSV→full-TXT edges makes the full TXT unit 941 and test-named unit 946 unreachable from Flow root 538, while canonical TXT schema unit 945 remains reachable. This rules out another path to those exact units in the **existing graph**; changed manifests may produce different resolution/features, so only a new actual graph and build can prove the future result.

Flow component explicitly declares workspace `🌎️hub`, and `🌎️hub/Cargo.lock` currently records all six old edges. CSV package owners belong to the CSV workspace and `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📊️csv/Cargo.lock` records the same edges. Both locks need normal owner-managed regeneration for a changed dependency; the active frozen files must not be manipulated. The held source scan found 68 workspace `Cargo.lock` files containing the CSV package, including `✏️s/Cargo.lock`, Flow artifact/bridge locks and `🌎️hub/Cargo.lock`; their package records can also require regeneration under their respective normal workflows. Presence of CSV alone is not proof every lock changes. No Cargo resolution or lock mutation was run. Read-only runs `20261229T185453030Z-41279-rtrfhh`, `20261229T185459409Z-41445-p82a4o`, `20261229T185530372Z-42748-e4hl1f` and `20261229T185551710Z-43619-ln81gj`.

## Exact `d5b4f285d53e` workspace lock inventory

The 68-lock observation above counted only locks containing the top-level CSV package. A complete parse of all 191 non-cache, non-ticket `Cargo.lock` files in this cut finds **71** workspace locks with at least one of the six old CSV → full TXT dependency rows: **68 have all six**, and **3 have two** (CSV editor and CSV snapshot), for **414 affected package dependency rows**. All 71 have a sibling `Cargo.toml` declaring `[workspace]`; these are distinct workspace roots, not copies in generated caches. Three partial locks were missed by the earlier top-level-package-only search. This is source-lock inventory, not evidence that every lock must change for a particular chosen command or that Cargo resolution will remove full TXT entirely.

Below, each suffix is appended to its group prefix; `(2)` marks the three partial locks, otherwise all six rows are present.

- `✏️s` (1): `Cargo.lock`

- `✏️s/🔌️plugins/✒️writer` (2): `🏭️bridge/Cargo.lock`, `🗿️artifacts/✒️writer/Cargo.lock`

- `✏️s/🔌️plugins/➗️mathematical` (2): `🏭️bridge/Cargo.lock`, `🗿️artifacts/➗️equation/Cargo.lock`

- `✏️s/🔌️plugins/🌊️flow` (2): `🏭️bridge/Cargo.lock`, `🗿️artifacts/🌊️flow/Cargo.lock`

- `✏️s/🔌️plugins/🌍️gis` (3): `🏭️bridge/Cargo.lock`, `🗿️artifacts/🏔️gisterrain/Cargo.lock`, `🗿️artifacts/🗺️gismap/Cargo.lock`

- `✏️s/🔌️plugins/🌿️vcs` (2): `🏭️bridge/Cargo.lock`, `🗿️artifacts/🌿️vcs/Cargo.lock`

- `✏️s/🔌️plugins/🎞️animate` (2): `🏭️bridge/Cargo.lock`, `🗿️artifacts/🎬️presentation/Cargo.lock`

- `✏️s/🔌️plugins/🎪️demonstrator` (2): `🏭️bridge/Cargo.lock`, `🗿️artifacts/🎪️playground/Cargo.lock`

- `✏️s/🔌️plugins/🎬️sequence` (2): `🏭️bridge/Cargo.lock`, `🗿️artifacts/🎬️sequence/Cargo.lock`

- `✏️s/🔌️plugins/🏗️fem` (2): `🗿️artifacts/◻️2d/Cargo.lock`, `🗿️artifacts/🧊️3d/Cargo.lock`

- `✏️s/🔌️plugins/🏙️bim` (2): `🏭️bridge/Cargo.lock` (2), `🗿️artifacts/🏢️model/Cargo.lock` (2)

- `✏️s/🔌️plugins/🏛️architect` (2): `🏭️bridge/Cargo.lock`, `🗿️artifacts/🏛️program/Cargo.lock`

- `✏️s/🔌️plugins/💡️reasoning` (2): `🏭️bridge/Cargo.lock`, `🗿️artifacts/🔌️wires/Cargo.lock`

- `✏️s/🔌️plugins/📋️forms` (2): `🏭️bridge/Cargo.lock`, `🗿️artifacts/📋️forms/Cargo.lock`

- `✏️s/🔌️plugins/📕️norm` (17): `Cargo.lock`, `🏭️bridge/Cargo.lock`, `🗿️artifacts/⚖️en1990/Cargo.lock`, `🗿️artifacts/⚡️din18599/Cargo.lock`, `🗿️artifacts/🌍️en1997/Cargo.lock`, `🗿️artifacts/🌬️din16798/Cargo.lock`, `🗿️artifacts/🏋️en1991/Cargo.lock`, `🗿️artifacts/🏛️en1992/Cargo.lock`, `🗿️artifacts/🏭️vdi3805/Cargo.lock`, `🗿️artifacts/📇️iso16757/Cargo.lock`, `🗿️artifacts/🔩️en1993/Cargo.lock`, `🗿️artifacts/🧩️en1994/Cargo.lock`, `🗿️artifacts/🧱️din4108/Cargo.lock`, `🗿️artifacts/🪨️en1996/Cargo.lock`, `🗿️artifacts/🪵️en1995/Cargo.lock`, `🗿️artifacts/🪶️en1999/Cargo.lock`, `🗿️artifacts/🫨️en1998/Cargo.lock`

- `✏️s/🔌️plugins/📖️playbook` (2): `🏭️bridge/Cargo.lock`, `🗿️artifacts/📖️playbook/Cargo.lock`

- `✏️s/🔌️plugins/📜️imperative` (2): `🏭️bridge/Cargo.lock`, `🗿️artifacts/📜️procedure/Cargo.lock`

- `✏️s/🔌️plugins/🔋️energy` (1): `🗿️artifacts/🔋️model/Cargo.lock`

- `✏️s/🔌️plugins/🔱️trinity` (3): `🏭️bridge/Cargo.lock`, `🗿️artifacts/♻️rewriting/Cargo.lock`, `🗿️artifacts/🔌️jack/Cargo.lock`

- `✏️s/🔌️plugins/🕸️dag` (2): `🏭️bridge/Cargo.lock`, `🗿️artifacts/🕸️dag/Cargo.lock`

- `✏️s/🔌️plugins/🗄️stdio` (3): `🗿️artifacts/🏗️ifc/Cargo.lock` (2), `🗿️artifacts/📊️csv/Cargo.lock`, `🗿️artifacts/🧿️semio/Cargo.lock`

- `✏️s/🔌️plugins/🧩️puzzle` (3): `🏭️bridge/Cargo.lock`, `🗿️artifacts/◻️2d/Cargo.lock`, `🗿️artifacts/🖐️5d/Cargo.lock`

- `✏️s/🔌️plugins/🪐️space` (2): `🏭️bridge/Cargo.lock`, `🗿️artifacts/🏠️home/Cargo.lock`

- `✏️s/🔌️plugins/🪵️sourcing` (2): `🏭️bridge/Cargo.lock`, `🗿️artifacts/🗂️curation/Cargo.lock`

- `✏️s/🧑‍💻dev` (3): `🎭️variants/🌍️gis/💡️services/Cargo.lock`, `🧩️composition/Cargo.lock`, `🧹️fixture-sweep/Cargo.lock`

- `🌎️hub` (3): `Cargo.lock`, `🧩️compositions/📋️forms/Cargo.lock`, `🧩️compositions/🪵️sourcing/Cargo.lock`


Read-only inventory and workspace-manifest checks: `20261229T191709731Z-92199-gh3nje`, `20261229T191800331Z-93772-e9i2qi`. No locks, compiler or running process were changed.
