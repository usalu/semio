# Option M: Per-Consumer Semio Member Rosters (2026-12-05)

Status: **staged, not landed, never compiled.** Option M of [hub-component-carve-plan-2026-12-05.md](hub-component-carve-plan-2026-12-05.md). The stage contains 83 files: 67 edits with recorded bases and 16 new files.

- Stage: `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️05/MEMBER-ROSTERS/🗑️generated/m`
- Generator: `…/MEMBER-ROSTERS/member-rosters-stage.py`
- Pre-land checks: `…/MEMBER-ROSTERS/ajv-roster-check.ts`, `ajv-notices-check.ts`

**Why the stage lives in a separate ticket.** This ticket's slug is long, so staged deep cad and raster test paths reached 256 to 264 characters. Under the short ticket `26/12/05/MEMBER-ROSTERS`, the worst staged path is 246 characters. Also, `🗑️generated/m` (and every other free single letter here) already holds someone else's unlanded stage: `m` is a Dec 4 member-open de-genericization of `🏪️store/🧩️composition/🚪️open/🏭️operation/🦀️.rs`. I left those stages untouched.

## Result (Desk-Checked)

The `semio-s-artifact-stdio-semio` aggregator is no longer reachable from the three component roots. This was measured on the staged manifests with a Cargo manifest closure walker covering `[dependencies]` and wasm target tables, path and workspace inheritance included:

| Component | Crates before | Crates after | Roster | Members |
|---|---:|---:|---|---|
| `semio-hub-raster-component` | 901 | 704 | `semio-s-artifact-raster-raster-members` (`RasterSemioMembers`) | Drawing, Image |
| `semio-hub-cad-component` | 911 | 747 | `semio-s-artifact-cad-cad-members` (`CadSemioMembers`) | Brep, Drawing, Mesh, Model |
| `semio-hub-process-component` | 844 | 670 | `semio-s-artifact-process-process3d-members` (`Process3dSemioMembers`) | Brep, Flow |

These are crate counts, not compile units. The plan's unit model predicts 843 → 689, 876 → 752 and 807 → 675 units. The editor and viewer libraries (`VcsArtifactApp`/`OriginalVcsApp` over the roster) now instantiate over 2 to 4 members instead of 18. Their peak is unmeasured until the release rows exist.

Each roster holds exactly the subsets its family's production code names. Raster: `drawing` and `image`. Cad: `model`, `brep`, `drawing`, plus `mesh` through mesh-export. Process: `brep` and `flow`. Process code never names `model`, so it is outside that roster.

## Design

1. **Schema first.** `🏪️store/🎲️space-members-macro/🧬️roster/🔣️.json` (`semio.member-roster/v1`) declares one consumer's roster: the consumer, the composable artifact (`s.stdio.semio` v1), its members (variant, subset, member package), and the outside refusal (code plus `on-artifact-kind` route). Each roster crate carries its `👥️members/🔣️.json`, embeds it as `ROSTER_DECLARATION`, and builds its enum from it with `space_member_groups!` over the existing per-subset `👥️member` crates.
2. **Roster crates.** One per family at `<artifact>/🏅️standards/🔖️1/🪆️subsets/✳️any/👥️members/`, registered as a workspace member, a family workspace dependency (with path entries for the member crates), a hub workspace dependency, and a `📋️build-owners.json` row. The cad roster also carries the Model local-genesis triple (`LOCAL_MODEL_MEMBER_SCHEMA`, `local_model_member_demands`, `start_local_model_member`) over `CadSemioMembersOpen`; these previously lived in the aggregator.
3. **Consumers.** In raster, cad and process (artifact plus hub composition), every `semio_s_artifact_stdio_semio::SemioMembers` and every local-model function now points at the family roster. The aggregator dependency is removed from every family manifest. The roster dependency is added in `[dependencies]` where production code names the roster, and in `[dev-dependencies]` where only tests do. Coverage is proven by walking each crate's `[lib]`, `[[test]]`, `[[bench]]` and `[[example]]` module trees through `#[path]`. That proof found 4 cad test files compiled only through `[[test]]` targets, which a lib-only walk had missed.
4. **Raster media bridge.** `ensure_stdio_semio_and_png_registered` now registers only the drawing and image subset io plus their four conversions, instead of the aggregator's `register`, which pulled in all 18 subsets and the envelope.
5. **Refusal and routing.** `MemberOpenDeclaration::names(dialect)` (`🚪️open/📜️history/🏭️factory/🦀️.rs`) is the single roster predicate, used by `space_member_group_owns!` and by the host. `ActiveArtifactStoreReplacement::admit_member` refuses an ingress whose dialect is outside `M::OPEN_DECLARATIONS` before anything opens. It returns the request and identity unchanged, which is the existing rejected-admission path, so no retirement changes. The fault is `plugin.document-load.member-outside-roster` (`semio_plugin_decl_app::document_load_member_outside_roster_fault`), with params `ordinal`, `kind`, `standard` and `subset`. Its en/de notice is added to all three notice tables, in the same order: the Rust `🎠️kernel/📜️history`, TS `🏷️notice-labels`, and the fixture `🧫️framework-notices`. The TS `documentArchiveMemberRoute(fault)` in `🧾️app-channel/🗃️archive-load-host` returns `on-artifact-kind:<kind>` for exactly that code. For a Semio member this is `on-artifact-kind:s.stdio.semio`, which activates the `stdio-semio` component through the existing activation grammar.

## Tests (Staged)

- **Roster law** `🏪️store/🎲️space-members-macro/🧪️rosters/{🟦️.ts,🐍️.py,🔣️.json}`: Ajv validates every declaration and refuses hostile ones. Each enum names exactly the declared variants and packages in order, each roster crate depends on exactly those member packages, and no consumer keeps the aggregator in production dependencies. The outside code is labelled en/de, and the route maps only that fault. The stdlib Python oracle recomputes the same verdicts.
- **Rust per roster** `👥️members/🧪️tests/🦀️.rs`: `OPEN_DECLARATIONS` equals the declared subsets, each declared exactly once, with outsiders absent.
- **Kernel** `🧪️framework-notices/🦀️.rs`: a new law checks that the outside-roster notice fills `{ordinal}` and `{subset}` in both locales.

Checks run now, without compiles:

- The Python oracle, run against the staged tree, matches the expected verdicts: no aggregator consumers, and the routes are `[s.stdio.semio, null, null, null]`.
- Ajv run through `repo` accepts all three declarations and refuses all 12 hostile variants.
- The new notice row is identical, and in the same position, in the Rust, TS and fixture tables.
- The generator's own `verify` asserts path length below 256, balanced braces, parseable JSON, the closure result, roster coverage and unique docstring emojis.

**Pre-existing red, not mine.** The live `🧫️framework-notices/🔣️.json` gained a top-level `note` property about 10 minutes before my check. Its schema has `additionalProperties: false`, so the TS notices law (`🧪️framework-notices/🟦️.ts`) is already red on the live tree. Someone is editing that file, so I left it alone. The fix is to remove `note` or allow it in the schema.

## Risks to Verify After the Release

1. **Raster registration.** The svg and png hops now go through only the drawing and image subset registration. Dispatch keys are subset dialects, so the envelope codec should not be needed. Proof is the raster io and media-bridge tests.
2. **Behaviour change.** A raster, cad or process document that owns a Semio member outside its roster no longer loads in that app. It is refused with the typed notice and routed to `stdio-semio`. Before, all 18 subsets opened anywhere.
3. **Lockfiles.** Adding three crates changes the family `Cargo.lock` files and the hub `Cargo.lock`. The first `repo cargo` run of each workspace writes them; nothing was hand-edited.
4. **Shared hot path.** The roster check in `admit_member` applies to every app. With a full roster it changes nothing; an unknown dialect is now refused earlier, with a typed fault instead of `Identity`.

## Post-Release Verification Sequence

Run these only after the Play release finishes, one compile at a time, never next to a release compile. Set the stage variable first:

```bash
STAGE=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️05/MEMBER-ROSTERS/🗑️generated/m"
```

1. Re-stage against the then-live tree, so every base is fresh:
   ```bash
   .cache/b/t/m/python/interpreters/cpython-3.14.4-macos-aarch64-none/bin/python3.14 -I .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️05/MEMBER-ROSTERS/member-rosters-stage.py
   ```
2. Run the static gates:
   ```bash
   repo land check "$STAGE"
   ```
   This covers stale bases, dangling imports, typecheck, Rust check and the suite law.
3. Run the TS laws after landing, or from the overlay:
   ```bash
   repo test-file -- "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🎲️space-members-macro/🧪️rosters/🟦️.ts" "🧰️framework/🔨️modules/🎠️kernel/🧪️tests/🧪️framework-notices/🟦️.ts" "🧰️framework/🛍️products/💻️os/🧪️tests/🧪️document-archive-load-host/🟦️.ts"
   ```
4. Run the framework Rust tests, one at a time, with the same command for each package: `semio-framework-kernel`, `semio-os-store-space-member`, `semio-plugin-decl-app` and `semio-plugin`.
   ```bash
   repo cargo --store=shared --configuration=prototype --lang=en -- test -p semio-framework-kernel --lib -j 2
   ```
5. Run the roster crate tests, then the consumer tests, one at a time, using each family's workspace manifest. For example, for cad:
   ```bash
   repo cargo --store=shared --configuration=prototype --lang=en -- test --manifest-path "✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/Cargo.toml" -p semio-s-artifact-cad-cad-members -j 2
   ```
   Repeat for `semio-s-artifact-raster-raster-members` and `semio-s-artifact-process-process3d-members`. Then test the consumers: the cad editor and viewer plus their `[[test]]` suites, process viewer, editor and harness, raster io, media-bridge and editor.
6. Build the wasm finals and record peaks, one at a time:
   ```bash
   repo cargo --store=shared --configuration=release --lang=en -- build -p semio-hub-raster-component --target wasm32-wasip2 -j 2
   ```
   Repeat with `-p semio-hub-cad-component` and `-p semio-hub-process-component`. Compare the peaks with the targets: finals ≤ 4096 MiB, editor and viewer libraries toward 1536 MiB. Recount units with a fresh `--unit-graph` capture as the independent oracle, per §6 of the plan.
7. Check limits:
   ```bash
   repo limits
   ```
8. Land:
   ```bash
   repo land "$STAGE"
   ```
   Then replace the matching `unitCeiling.carving` rows with the measured values.
