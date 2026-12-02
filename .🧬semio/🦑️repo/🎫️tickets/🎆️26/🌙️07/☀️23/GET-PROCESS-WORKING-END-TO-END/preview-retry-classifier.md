# Preview Retry Classifier

`preview-retry.py` is a ticket-local, fail-closed classifier for the existing Firefox BiDi report and the host warden JSONL journal. It does not launch or retry anything and does not change either input. Exit 0 means eligible for one outer-runner retry; exit 1 means reject. The caller must capture the listener and ancestor warden IDs from the actual preview process tree and independently enforce a single retry, preserve both reports, and pass the actual journal and expected endpoint.

```sh
python3 preview-retry.py --report REPORT --journal WARDEN_JSONL --endpoint ws://127.0.0.1:PORT/semio-stream-mux --listener-id PID.GENERATION --ancestor-id PID.GENERATION
```

Repeat `--ancestor-id` for each recorded ancestor; omit it if the listener itself was suspended. The report must finish all steps without action exception or timeout, and its complete log, console, step errors, and failure list must agree exactly. Every error must be one of the two exact Firefox messages for the supplied local endpoint. Warden records must show a suspension of the supplied listener or ancestor during the run, all errors before a subsequent resume of that same suspended process or the listener, and no intervening resume of the suspended process or listener. IDs include the warden generation to avoid PID reuse. These records establish a narrow temporal association, not proof of causation.

## Verification

`PREVIEW_RETRY_JOURNAL=/Users/ueli/Library/Caches/semio/host-capacity/warden/alarms.jsonl PYTHONDONTWRITEBYTECODE=1 python3 test-preview-retry.py` passed three tests, including synthetic positive and negative cases, the actual published6 report with the LocalQuery fault rejected, and an in-memory hypothetical copy with that fault removed accepted against the actual journal. No report was modified. The real-report test skips when the generated report or explicitly supplied journal is absent. The positive hypothetical is only a classifier test, not a claim that the actual run passed.

## Opt-in Runner Integration

`BROWSER_RETRY_PREVIEW=1` enables the recovery path in `run-forest-render.sh`; the default run remains unchanged. After the Firefox process is admitted and immediately before navigation, `preview-retry-metadata.ts` resolves the unique local preview listener, records up to eight process generations using the warden APIs, and rechecks the listener and generations. Missing tools, unsupported platforms, ambiguous listeners, or inaccessible process identities produce no metadata and therefore no retry. Observe-only alarm records are never sufficient.

When a completed scenario fails, `preview-retry-control.py` checks the captured identities and journal, validates that the report's scenario digest matches the exact original assertions, and invokes the classifier. It copies any generated scenario `save` evidence and archives the first report, output, live log, screenshots, metadata, terminal status, and relevant warden records under a unique `TAG-preview-retry-*` directory in `🗑️generated`. It then permits exactly one additional scenario execution through the existing capacity admission and fresh Firefox profile, retaining the original receipt checks. Save paths outside the generated directory, missing evidence, malformed metadata, or archive errors refuse retry.

The classifier and control test suites each passed all three tests with the real journal supplied. Control fixtures show a successful one-retry mock with preserved output and saved evidence, and no retry for synthetic and actual mixed product faults; the real report's exact scenario digest was verified. `zsh -n` passed for the runner. A local socket-only probe verified that the metadata helper resolves the actual listener generation and ancestors; it did not launch Firefox or a build.

## Captured Ancestor Resume

For the cut8 archive focus, the captured Vite listener resumed before the relevant errors; its captured Vite ancestor was then suspended throughout both errors and later resumed. The warden uses the subject scope to signal a planned process tree and resumes recorded members, so the classifier also accepts a resume of the exact captured suspended ancestor, with the same listener/ancestor intervening-resume exclusion. A different captured ancestor, PID or generation cannot complete that interval. This is a temporal association, not proof of cause.

The original cut8 report and warden journal were read without modification: all 32 steps completed, and the only errors were the two allowed transport messages attributed to the initial `w` step. The new same-ancestor case and the real report were red before the change and passed afterward; removing the ancestor resume rejects the real case. Synthetic wrong-PID, wrong-generation, unrelated-ancestor, observed-only and intervening-resume cases reject. The classifier suite passed 5/5 with the journal supplied, and the control suite passed 3/3 including the separate actual mixed product fault rejection.

## Live Panels Retry

The first panels run in the retained browser batch traversed 13 of 13 steps. The only failures were both allowed StreamMux console errors and their attribution to the initial readiness step. The captured Vite listener had an exact matched suspend and resume. The runner preserved the first attempt under `d1202cut8-batch-light-panels-preview-retry-26dd3a5a` and started a fresh profile without a new host grant. The fresh run passed 13 of 13 with zero console errors, exit 0 and both exact publication identities. Placement started under the same retained grant.

