# 🔎️ Type check by reading: landing steps 23 to 36

No cargo, no tsc, no test run. Live tree untouched.

## Errors found and fixed

| # | Step | File | Why | Fix |
| --- | --- | --- | --- | --- |
| 1 | 35 | `🔄️sync/🌐️wasm/🎭️actor/🚇️wasm-actor-relay-and-bootstrap/🦀️.rs` line 147 | syntax: `AtomicPortStep::Pending => return;` inside `match` | `return,` |
| 2 | 35 | `🔄️sync/🖥️native/🎭️actor/🎬️actor-construction-drive-and-commands/🦀️.rs` line 384 | same: `=> return false;` | `return false,` |
| 3 | 29 | `📂️doc-open/🎨️theme-file-import-and-accessibility/🦀️.rs` line 17, `🎞️original-picker.rs` 3 places | `ui_host` is the crate `semio-ui-host`; `clipboard_media` is in `semio-ui-wgpu-hosting` | use `semio_ui_wgpu_hosting::host::clipboard_media` |
| 4 | 29 | `📂️shell-doc-open/📦️packages/🦀️rust/Cargo.toml` | that crate was not a dependency | added, non-wasm only |
| 5 | 31 (test fails, compiles) | `🧪️wgpu-time-travel/📡️reprojection-blur-import-and-context-menu/🦀️.rs` | still expects the old size-limit sentence | expects "larger than the 0.5 MiB …" in en and de |
| 6 | 35 (test fails, compiles) | `🔄️sync/🧪️tests/🧪️command-rejection/🦀️.rs` | asserts 10 rejection codes, schema has 11 | 11 |
| 7 | 35 (test fails, compiles) | `🧪️wgpu-time-travel/🪟️reveal-indicator-and-refusals/🦀️.rs` | same, over the React corpus | 11 |

Corrected copies (owner patches not edited): `wgpu-native-media.landing.patch` (3, 4), `image-limits-hosts.landing.patch` (5), `3-rust-sync.landing.patch` (1, 2, 6, 7).

Checked: on a fresh clone, `land.py apply` 4, 9, 22, 29, 31, 32, 36 all apply, with the other agents' `.landing.patch` files present at that time. The result differs from `types/s36` only by these fixes. The 85 `.rs` files of steps 23 to 36 parse (`-Zparse-crate-root-only`); only errors 1 and 2 failed before.

## `Cargo.lock`

No new external crate. Only `dependencies` lists change; every added crate is already in each lock. `repo dependencies lock` must cover all of them, not only the root lock as `IMAGE-DROP-PASTE/README.md` says.

| Package | Gains | Lock files holding the package |
| --- | --- | --- |
| `semio-renderer-wgpu-shell-pointer` (27) | `semio-renderer-wgpu-canvas2d-host` | root, `✏️s/🧑‍💻dev/💡️services`, `…/🎭️variants/🌍️gis/💡️services` |
| `semio-ui-wgpu-hosting` (29) | `semio-framework-pixels` (Windows) | root, `🧰️framework`, both services locks |
| `semio-renderer-wgpu-shell-doc-open` (29, fix 4) | `semio-ui-wgpu-hosting` | every lock that lists it (not enumerated) |
| `semio-hub-hostile-input-laws` (33) | `semio-os-kernel-db-storage` | `🌎️hub` |

## Items checked

| Item | Places |
| --- | --- |
| `PdfSampleBytes`: every `PdfImageBody::Samples` literal, pattern and reader, including files of steps 5 to 31 and `📏️layout` | about 25 in 15 files; all convert or deref |
| New type's imports and trait signatures; model, testkit dependencies | 1 type, 8 traits |
| `PAGED_DCT_*` | 0 left |
| `IMAGE_MAXIMUM_BYTES`, header pixel walk, `PdfFault` (61 entries), `check_image_file` callers | 5 crates |
| `FileOpenRefusal.maximum_bytes`, `NativeOriginalMediaPoll.oversized`, `refuse_original_media` | 5 literals + 1 pattern, 1, 3 |
| wgpu drop, paste, progress: `OpeningState` fields, `queue_original_media`, `claim_held_media`, `media_call`, host notes, `task_nodes` move | all callers, 1 to 3 each |
| Clipboard helper: Linux, macOS, Windows gates, PNG encoder API | 4 files |
| Hub admission: `AtomicScope`, `push_scoped`, `parts`, socket loop, hub laws, DB law | 12 files |
| Rust sync: `AtomicEditRelay`, `LocalHubOutdated` matches, actor literals, async recursion, borrows, source-pin tests | native 6, wasm 4, shared 4 files |
| Against `RUST-DELIVERY` in the sync actors | no duplicate or missing name seen |
| Guest carrier: `prefix`, port bound, two new laws | 4 files |
| TypeScript: named imports from and into touched files, removed exports, changed signatures, `ArtifactState` literal, rejection-code table | 51 files, 1600 imports |

## Only a compiler can settle

- AppKit and user32 FFI (macOS, Windows); the Windows clipboard code has never been built anywhere.
- `wasm32` closures in `deliver_original_media_bytes`, and the wasm sync actor.
- `Send` of the native actor and shell futures with the new fields.
- `PdfSampleBytes` against the derives (`NativeReceive`, `RetainedClone`, `CanonicalJsonTree`).
- Exact-count laws over PDF receiving and retirement may move (see `IMAGE-SHARING/PLAN.md`).

## Seen, not changed

- `🥣️shell-tests-docs-3/🦀️.rs` keeps an unused `import_transfer_notice` import after step 31 (warning).
- TypeScript, already so in `base`: `📋️clipboard-activation/🧪️tests/shortcut-owner/🟦️.test.ts` imports `appOwnsWorkspaceClipboardShortcutV1`, which the module does not export.

## Not checked

TypeScript types (only imports, exports and the items above); JSON fixtures against Rust expectations beyond the three tests above; crate size limits after the fixes; anything at run time.
