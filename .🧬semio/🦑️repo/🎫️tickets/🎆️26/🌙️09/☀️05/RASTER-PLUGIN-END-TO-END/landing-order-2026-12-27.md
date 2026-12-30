# Landing order, 2026-12-27

Nothing here is compiled or run. Do not land or run anything until `main` says so.

## Candidate for the second native build (no eyedropper, layer effects, brush)

| # | Patch | SHA-256 |
|---|---|---|
| 1 | `port-rust-core.patch` | `8e26ee747ed65efc0739edb4b8afb98ea15ecdb08fcbcdcaf90570206037a344` |
| 2 | `features-a-2026-12-27.patch` | `b88db495f2618e2016e19907e8794c6d671f0040ca3f7e2ee09e7b7e65d89a9c` |
| 3 | `features-c-2026-12-27.patch` | `d330efd4e7632bd77a0b67b67dff5e3bbc771a7e907ba84b8639e5aecc2cf290` |
| 4 | `features-d-2026-12-27.r2.patch` | `7277f079ee04e86f52dd7302e26ceb5f05ee81edd918db9b39d1a6cb767bd5a1` |
| 5 | `features-b-2026-12-27.r2.patch` | `5c8237cd6cd3765f5a853d442e4c1d8d1736936f84f587f388a4536deca7bc02` |
| 6 | `port-ui-2026-12-27.patch` | `69722b289cdcf5520c50f7bcb87b81749f59781a8f06f91445caabef12918717` |
| 7 | `stack-fixups-2026-12-27.patch` | `92088943495995bc0c707265a9a89576c37d8256e5983261f695fdcdfe7e787a` |
| 8 | `mask-inverse.patch` | `c74c9278a9eaf8cf76826db082def61fd577822292f4b09d9df2c4d1f2e46ad9` |
| 9 | `port-rust-d2.patch` | `b2acd314bf3cf758654ff43a5ac9c244424fc23794bf630cc253472186d0162c` |

9 (`d2`) is separate and may be left out. `python3 integrate.py` (in this folder; `--no-d2` to omit) copies the touched live files to `~/raster-integrated/{base,new}`, applies the stack with `patch -F0 -E`, parses JSON and Rust and writes `manifest.json`. With d2: 245 files, 0 parse failures. Tree hash (path and file digests in manifest order): `922d09a8d9fb4ae7d39f6f9fa6b1e89b3d712f21fe88e8a08ac9d08e2a891383`. `integrate.py`: `d0408bc95f1ecb369b39a475a761de92d13238f258fb3834ac3263992c196f60`.

Superseded, do not apply: `port-rust-2026-12-27.patch`/`.r2`, `features-b-2026-12-27.patch`, `features-d-2026-12-27.patch`.

Review: `features-b-review-2026-12-27.md`. Known gap: a `.cube` above 4096 bytes is refused, so real LUTs do not work yet.

### Apply to live

```sh
cd /Users/ueli/Documents/semio
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END"
for p in port-rust-core features-a-2026-12-27 features-c-2026-12-27 features-d-2026-12-27.r2 features-b-2026-12-27.r2 port-ui-2026-12-27 stack-fixups-2026-12-27 mask-inverse; do patch -p1 -F0 -E --no-backup-if-mismatch < "$T/$p.patch" || break; done
patch -p1 -F0 -E --no-backup-if-mismatch < "$T/port-rust-d2.patch"
```

## Eyedropper (`python3 integrate.py --eyedropper`)

After `port-ui`, apply these two, then `mask-inverse`; the second **replaces** `stack-fixups-2026-12-27.patch`. Applies with 0 parse failures (258 files). Tests: the list in `features-eyedropper-2026-12-27.md`.

| Patch | SHA-256 |
|---|---|
| `features-eyedropper-2026-12-27.patch` | `48c4bee556516b56128e6ba2288b57333822d5b3e3c0b2522197186a80ce1c78` |
| `stack-fixups-eyedropper-2026-12-27.patch` | `82d2404fc7e43523319dd1287bdbf0dc4df07052c9ccca9369459a51551edccc` |

## Not integrated yet

- `features-style-2026-12-27.patch`: wait for its r2. r1 was built on the previous `features-b` r2 (`2d0d01ee…`) without d, and one hunk of the config unit test conflicts with d. r2 must rebase on the hashes above, must not edit the four wire-law counts (set them once in the fixups of the final stack), and `editor-commands-2` has no file left.
- `port-ui-tests-2026-12-27.patch` applied cleanly on the previous stack; `port-ui-follow-2026-12-27.patch` had one failed hunk (React vitest config). Neither is in the candidate.
- brush: no patch yet.
- Add any of them with `python3 integrate.py --with NAME.patch@AFTER`.
- Quick mask is deferred. **Never delete `~/raster-colour-scratch-2026-12-25`**: it holds the only wired version.

## Compile and test

The lists below still hold. Add: pixels `gaussian`, `decontaminate`, `cube` tests; raster `editor-commands-paint` tests (`import_cube`), `mutations-pixels-tests --lib coloured_mask`, host `undo-regions`; the TS fault-notice test; `select-pixels` companion tests; surface paint and scene tests (`paint2d_editing_options_preserve_the_neutral_carrier`).

---

# Earlier note (core, a, c, d2 only)

## Compile and test (cheapest first)

```sh
C="repo cargo --store=shared --configuration=prototype --"
ROOT=Cargo.toml
FW=🧰️framework/Cargo.toml
RA="✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/Cargo.toml"
```

`R` = `semio-s-artifact-raster-raster` in the crate names below.

### core

Check (`check --tests`):

- `$ROOT`: `semio-framework-pixels-png`, `semio-framework-pixels-jpeg`, `semio-plugin-reactor-app`, `semio-plugin-instance-app`, `semio-plugin-runtime-ops-document`, `semio-plugin-reactor-core`
- `$RA`: `R-fault-notices`, `R-io`, `R-import-ingress`, `R-editor-commands-paint`, `R-editor-commands`, `R-editor`

```sh
$C check --manifest-path $ROOT -p semio-framework-pixels-png -p semio-framework-pixels-jpeg -p semio-plugin-runtime-ops-document -p semio-plugin-reactor-core -p semio-plugin-instance-app --tests
$C check --manifest-path "$RA" -p semio-s-artifact-raster-raster-editor -p semio-s-artifact-raster-raster-editor-commands -p semio-s-artifact-raster-raster-import-ingress -p semio-s-artifact-raster-raster-io --tests
$C test --manifest-path $FW -p semio-framework-pixels-tests --lib png_decoding
$C test --manifest-path $FW -p semio-framework-pixels-tests --lib jpeg_decoding
$C test --manifest-path "$RA" -p semio-s-artifact-raster-raster-fault-notices --lib
$C test --manifest-path "$RA" -p semio-s-artifact-raster-raster-import-ingress --lib
$C test --manifest-path "$RA" -p semio-s-artifact-raster-raster-io --lib composite
$C test --manifest-path "$RA" -p semio-s-artifact-raster-raster-command-tests --lib
$C test --manifest-path "$RA" -p semio-s-artifact-raster-raster-editor --lib retained_commands
$C test --manifest-path "$RA" -p semio-s-artifact-raster-raster-editor-wire-tests --lib
$C test --manifest-path "$RA" -p semio-s-artifact-raster-raster-editor-tests --lib commands_
$C test --manifest-path $ROOT -p semio-plugin-tests-11-2 --lib reactor_native_open_preserves_the_neutral_actor_authority
```

### features-a + features-c (run after both)

Check:

- `$ROOT`: `semio-framework-pixels`, `semio-framework-surface-paint` (and `-model`, `-pixel-keys`), `semio-os-kernel`
- `$RA`: `R-model`, `R-mutations`, `R-mutations-pixels`, `R-host`, `R-io`, `R-io-formats`, `R-import-ingress`, `R-fault-notices`, `R-editor-geometry`, `R-editor-geometry-work`, `R-editor-modes`, `R-editor-panels`, `R-editor-commands`, `R-editor`, `R-editor-assembly`

```sh
$C check --manifest-path $ROOT -p semio-framework-pixels -p semio-framework-surface-paint -p semio-os-kernel --tests
$C check --manifest-path "$RA" -p semio-s-artifact-raster-raster-mutations-pixels -p semio-s-artifact-raster-raster-mutations -p semio-s-artifact-raster-raster-io -p semio-s-artifact-raster-raster-host -p semio-s-artifact-raster-raster-editor -p semio-s-artifact-raster-raster-editor-assembly --tests
$C test --manifest-path $ROOT -p semio-framework-pixels --lib similar
$C test --manifest-path "$RA" -p semio-s-artifact-raster-raster-model --lib
$C test --manifest-path "$RA" -p semio-s-artifact-raster-raster-mutations-pixels-tests --lib erase_similar
$C test --manifest-path "$RA" -p semio-s-artifact-raster-raster-mutations-pixels-tests --lib apply_filter
$C test --manifest-path "$RA" -p semio-s-artifact-raster-raster-mutations --lib
$C test --manifest-path $ROOT -p semio-framework-surface-paint --lib
$C test --manifest-path "$RA" -p semio-s-artifact-raster-raster-command-tests --lib
$C test --manifest-path "$RA" -p semio-s-artifact-raster-raster-editor-wire-tests --lib
$C test --manifest-path "$RA" -p semio-s-artifact-raster-raster-editor-tests --lib
```

Then the TypeScript tests named in `features-a-2026-12-27.md` and `features-c-2026-12-27.md`, and the `mutate-raster-1` scenario (`repo test-file <feature> --dry-run` shows its route).

### d2

Check:

- `$ROOT`: `semio-plugin-decl-app`, `semio-plugin-decl-surface`, `semio-plugin-instance-typed-ops`, then the test crates `semio-plugin-tests-05-5`, `-01`, `-12-2`
- `$RA`: `R-editor`

```sh
$C check --manifest-path $ROOT -p semio-plugin-decl-app -p semio-plugin-decl-surface -p semio-plugin-instance-typed-ops
$C check --manifest-path "$RA" -p semio-s-artifact-raster-raster-editor
$C test --manifest-path $ROOT -p semio-plugin-tests-12-2 --lib retained_ephemeral_completion_rejects_an_intervening_document_edit
$C test --manifest-path $ROOT -p semio-plugin-tests-12-2 --test publication-boundaries
$C test --manifest-path $ROOT -p semio-plugin-tests-01 --lib typed_command_full_operation_tests
```

The first of the three tests holds the new law `retained_emission_across_document_edit`.

Package names and workspaces were read from the `Cargo.toml` files; test filters from the module mounts. None of these commands was run, so a wrong filter shows as "0 tests": check the count.

## What D2 does now (changed since the review file)

- A verb publishes across an intervening document edit only if its app declares `command_ignores_document(verb)` (new hook, default `false`), and its emission edits nothing. Raster declares its pure session settings; selections, fit zooms, size options and the magic eraser are not declared.
- Every other verb is refused `interactive-job.stale`, also while its config row is still publishing, so no value computed from an older revision is published. The hosts already answer that code by running the command again on the edited document.
- Once part of an emission has committed, the rest publishes: refusing it would make the rerun apply the committed part twice.
- Law cases (`🖱️emission-across-document-edit.json`): declared and undeclared verbs, edit before publication, during config publication and after the config commit, a document load, and the rerun publishing.
- Limit: the wgpu host does not rerun a command that a later action has superseded (`🌉️ProgramBridge/🔁️rerun`), and both hosts stop after their retry limit. An undeclared command is then lost with its notice. Other plugins declare no verb yet, so they keep today's behaviour.

Items 1 and 2 under "Open" in `port-rust-review-2026-12-27.md` are resolved by this.

## Review: features-c magic eraser inverse

The inverse is exact by construction for layer pixels: it recomputes the same deterministic erasure on the same base and hands it to the repaint inverse that paint stroke and fill already use (restore the changed samples, or the previous asset). No defect that blocks landing.

- **Untested path:** the test's base asset is keyed `wall`, not by content, so only the whole-image inverse runs. The app's images are content-keyed and take the `write-pixel-region` path. Cheapest test: erase twice and invert the second click, whose base is content-keyed.
- **Mask target untested.** On a content-keyed mask stored with colour (not white plus coverage), the region restore writes the canonical form, so the restored bytes differ. This comes from the shared repaint canvas and applies to paint and fill too.
- **Python oracle:** it clears every similar pixel to `0,0,0,0`; the kernel leaves an already transparent pixel's colour untouched and applies partial selection coverage. It agrees on the present fixture only.
- Binary tag 30 is also claimed by the unmounted `change-layer-style` leaf (the author notes this).
