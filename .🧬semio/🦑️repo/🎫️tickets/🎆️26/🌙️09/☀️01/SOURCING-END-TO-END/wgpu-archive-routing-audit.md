# WGPU Archive Routing Audit

The React History journey activates `exportArtifactDocument` and `importArtifactDocument`; it requires a browser Download and file chooser, and the original bytes are independently decoded and checked for exactly one typed catalog member by `catalog-history-handoff.ts`. React tracks transfer cancellation, checks the exact mounted owner and package, loads the full archive into a fresh instance, and publishes only after ownership and cancellation checks.

WGPU's browser host can deliver a real anchor download (`🚪️host-io/🟦️.ts`) and a real picker (`🛬️picked-files/🟦️.ts` → `requestFileSelectionV1`). This alone does not establish an accessible command route. The plugin's `shell_owned_verb` rejects the two reserved actions and commands with `framework.document-transfer.shell-owned`. WGPU's action and command dispatchers intercept only the natural-file open/save verbs and native media/snapshot exports, so the archive commands reach that refusal.

The unreferenced `📂️doc-open/🎨️theme-file-import-and-accessibility/📦️archive.rs` is incomplete: no module includes it, its `ArchiveFile` answer is absent from the enum and frame pump, neither dispatcher starts it, its sibling file readers are private, and its load calls the unobserved archive loader. A correct repair needs an owner-checked and cancellable archive-read/export task using `read_app_document_archive`, the canonical encoder and `present_media_export_bytes_cancellable`; an observed cancellable bounded import; and publication of the fresh instance only after verifying the source session and package, with rollback and destruction on refusal. It must handle both primary and spawned session ownership.

No managed browser archive was exported or imported. No synthetic bytes stand in for a live result.

## Export Slice

WGPU now intercepts archive export at both action and command routes and retains the resolved session. A single opening task reads and encodes the complete archive, checks the mounted session and package before delivery, and uses the existing cancellable browser/native byte-delivery door. Cancellation or an owner/package change suppresses pending publication. The task cannot interrupt an in-flight `read_app_document_archive`: the current bridge exposes no cancellable archive-read API; it checks cancellation immediately before and after that read. The separate import command remains unimplemented.

Three neutral filename vectors were independently checked with Luxon; a Rust test consumes the same vectors. Tree-sitter parsed the modified Rust modules and TypeScript transpilation of `wgpu-archive-export-acceptance.ts` found no syntax diagnostics. No Rust typecheck, Rust test, actual WGPU Download, or catalog-child acceptance has run. The acceptance helper uses the real browser Download and canonical wire decoder rather than fabricating a React History verdict.

The present owner check recognizes the primary and currently mounted spawned session. Switching away from a spawned tab while its export runs cancels the export; the React path can keep a still-live inactive spawned instance. This is a conservative parity limitation, not a passing multi-tab result.

## Import Slice

The formerly dormant import loader is now connected to both dispatch routes and the opening pump. It performs a bounded real pick, decodes the canonical archive, loads a fresh instance, and retains it under a drop guard until publication. Native loading uses the observed cancellable bridge; the browser bridge checks cancellation around its in-flight load. The pump revalidates the original host, source tab and package, including inactive tabs still in the host roster. Primary publication checks cancellation before adoption and restores the former backbone on cancellation or retirement refusal. Space publication registers the already-loaded instance as a new tab. The former spawned-export limitation is resolved by the same roster check.

The separate `wgpu-archive-import-acceptance.ts` helper uses a real exported Download, changes a visible count to zero, supplies those bytes through the real file chooser, and waits for the archived count to return. It and the Rust sources have syntax checks only. Rust typechecking, test execution, actual Download/picker behavior, and end-to-end catalog preservation remain unverified.

## Shared Download and Round-Trip Gate

The export helper returns the actual browser Download bytes separately from its bounded evidence. The import helper consumes that exact Download, verifies its typed catalog child, resolves the original Pool stepper with `curatedStepper`, changes its count to zero, and supplies those bytes to the real chooser. A restored count in the same window is the primary-playground case. If the imported instance instead publishes under a distinct window, the gate requires the exact original window/key still present at zero; an inactive source absent from the projection cannot pass as a proven survivor. No currently traced WGPU control selects an arbitrary inactive spawned instance for that proof.

Native source owners are `semio-renderer-wgpu-shell-doc-open`, `semio-renderer-wgpu-shell-session`, `semio-renderer-wgpu-shell-actions`, `semio-renderer-wgpu-shell-frame-pumps`, and their `semio-renderer-wgpu-program-bridge` dependency. The inline native filename vector filter is `archive_names_match_shared_vectors`; no `testkit` feature is needed for it. Source cfg inspection confirms the observed archive-load port is native-only and the browser route uses its own bridge. None of this substitutes for the pending Rust and mounted-browser gates.

## Spawned Navigation and Publication Audit

The WGPU Space roster is not an existing tab-selection surface: its source consumers validate and store entries, keep owner identities, close entries, and render only `active_spawned_id`. No native WGPU tab renderer or selection action consumes the inactive roster. Returning to an old spawned archive therefore crosses a separate Space navigation boundary and has not been claimed as tested.

The primary archive publication audit found that backbone detachment can fail after detaching, and the previous code destroyed the original instance before the new session's contributions settled. The publication now retains the original instance through preparation and the final cancellation check, restores the old session/window and remembered backbone document identity on failure, and reports rollback failures rather than swallowing them. The updated Rust parses under tree-sitter; no Cargo or mounted failure-path run has verified this change.

Archive publication now uses a separate strict contribution-settlement method. It awaits the existing native or wasm guest result, returns errors instead of logging them as success, and holds requested effects until the imported instance is committed; unrelated flows retain their existing best-effort method. Cancellation or refusal before commit restores the original session, exact backbone owner and document ID. A tree-sitter parse passed for both modified modules; Rust compilation and failure-path execution remain pending.

## Publication Admission Law

The production primary import now invokes `admit_archive_publication` after the real contribution result and before destroying the source. It checks the captured source plugin/app/instance and the newly mounted plugin/app/instance, checks cancellation, and passes a contribution refusal into the actual rollback branch. It also rechecks the mounted package after the awaited contribution call. The neutral `🔣️archive-admission.json` vectors cover success, post-load cancellation, contribution refusal, a changed source, and a foreign mounted instance; Lodash identity comparisons independently confirmed the vector outcomes. The Rust vector test is authored but has not executed. This law verifies admission only; it does not by itself prove asynchronous session/backbone rollback or the hidden spawned-tab case.
