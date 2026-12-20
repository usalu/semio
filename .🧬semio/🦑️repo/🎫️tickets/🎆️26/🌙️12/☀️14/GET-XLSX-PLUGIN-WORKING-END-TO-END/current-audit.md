# Current Verification Audit

The December 15 handoff records uncompiled window-model and i18n edits, a placeholder law fixture, an unlanded array-close patch, and no fresh component or hub verification after the Rust changes. The earlier browser journey therefore does not prove the current tree. The broader open-item triage is historical and needs revalidation.

The supported hub catalog invocation from `🌎️hub/🧩️compositions/🗄️stdio/📦️packages/🦀️rust` is `repo cargo --parallelism=2 --store=shared --configuration=prototype -- test --test editor_catalog --test editor_catalog_stdio_office`. Prior attempts refused capacity before running tests. `xlsx-pane-boot.sh` builds both stdio and office components for `wasm32-wasip2`, publishes and serves them; `JOURNEY=1` runs the English and German window-model browser journey. The script's wasm discovery falls back to the newest cached artifact, so verify each artifact belongs to the successful current build before relying on its result.

On December 20 fleet status reported five capacity waiters and negative 3273 MB spare; one cargo request had waited 22 minutes. Fleet and worker health readers timed out, so remote readiness was not established. Host free disk was approximately 29.2 GB, below the boot script's 30 GiB preflight requirement. These observations do not prove a future run cannot be admitted.

No current TypeScript regression or gate failure was established by this read-only audit; the historical TypeScript report predates subsequent edits and must be rerun on the current tree.

## Fleet and orphan investigation

The workers section returned incomplete after its deadline but showed nine ready, seven working and zero idle; g1-m02, g1-m03, g1-m16 and g1-m17 had relatively fresh ready records. An explicitly targeted `repo fleet run --on g1-m16 ...` is a possible diagnostic, not proof it will accept work. `repo fleet mesh reach` and `repo fleet collect --all --what=leaked-processes --dry-run --wait=10` did not return promptly. The documented leaked-process collector selects only repository-owned trees reparented to init or a reaper, without a live capacity grant, at least 15 minutes old and 64 MB; an actual collection sends termination signals. Inspect a successful dry-run receipt before considering collection. No process was terminated in this investigation. Capacity documentation states grants of dead processes are automatically reclaimed.

## Browser dialect coverage

`xlsx-window-model-journey.ts` drives the wildcard Base editor; it has no dialect or viewer selector. Its spawned fallback selects `s.stdio.xlsx@ecma-376/*#editor`. It does not establish Strict, Transitional, or viewer coverage.

The earlier COMPLETE ticket's `e2e-worksheet-windows.ts` accepts locale, URL and `--base`, `--strict`, or neither (Transitional), plus `--spawned`. With a served pane, invoke `repo tools exec bun -- <path-to-e2e-worksheet-windows.ts> en http://127.0.0.1:6272/ --base --spawned`, repeat with `--strict --spawned` and `--spawned`, and repeat in German. It saves and opens a viewer selected by the saved dialect; the Base route therefore does not explicitly establish wildcard Base viewer coverage. These are source-level findings, not current-build passing receipts.

## Disk cache investigation

Ledger status reported 10.91 GiB for `native:b/birth-926de5cc289090241c541658`, 3.71 GiB for `native:compiler` and 2.09 GiB for `native:b/tmp`, recorded about one hour earlier. Their ownership and eligibility were not established; size or quota excess is not evidence that these can be removed. `repo fleet collect --all --what=build-outputs,leaked-images --dry-run --wait=10` failed because the shared fleet store was not probed. A general `repo cache gc --dry-run --reclaim=15GiB` was still running after scanning 9,115 Cargo hashes; no completed reclaim plan was obtained.
