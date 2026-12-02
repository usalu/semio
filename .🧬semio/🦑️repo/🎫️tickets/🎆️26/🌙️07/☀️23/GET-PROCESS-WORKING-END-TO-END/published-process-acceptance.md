# Published Process Browser Acceptance

`run-published-process-acceptance.sh` runs the focused world and archive scenarios, the existing 19-scenario browser acceptance, and three world chains against an already activated publication. It does not rebuild or activate a component. Supply `EXPECTED_PROCESS_IDENTITY` and `EXPECTED_ROBOTIC_IDENTITY` as the expected `wasmSha256 provenanceSha256` pairs from the intended cut and use a fresh `V`. The helper checks the two full identities and served activation before and after the relevant phases; focused reports must also contain the expected pair and pass every step. The existing browser acceptance and chain scripts retain their report and receipt assertions.

Every derived run tag is checked and claimed before execution. The focused archive uses `$V-historyedit-focus` so it cannot overwrite the standard `$V-historyedit` scenario. The existing `BROWSER_SERIAL=1` gates and default overlap are retained, as is `$G/$V-preview.pid` when this helper starts the preview. The helper does not stop that preview; the owner can stop the exact recorded PID after terminal completion.

For standalone use, for example from this ticket directory, set `V` to a new tag and both expected identity variables, then run `./run-published-process-acceptance.sh`. Obtain the expected values from an independent receipt for the desired cut, not from the current publication at the start of the standalone run.

## Prepared Integration Change

Do not apply while `rebuild-process-acceptance.sh` is running. After its activation and optional native wait, replace the block beginning with `phase=preview` through the end with:

```zsh
phase=browser-identities
process_identity=$("$B" "$T/publish-hub.ts" process --verify --with-provenance 2> "$G/$V-process-identity.txt") || exit $?
robotic_identity=$("$B" "$T/publish-hub.ts" process-extension-robotic --verify --with-provenance 2> "$G/$V-robotic-identity.txt") || exit $?
phase=browser
V="$V-published-run" EXPECTED_PROCESS_IDENTITY="$process_identity" EXPECTED_ROBOTIC_IDENTITY="$robotic_identity" ./run-published-process-acceptance.sh || exit $?
phase=browser-complete
```

The rebuild's existing status trap continues to record the parent phase. The helper has its own independently claimed tag, status, receipts and preview PID.

The helper passed `zsh -n`. A mock test checked valid publication identities, rejected mismatches for each component, accepted a matching focused report, rejected a mismatched report, and checked the serial gates, phase order, distinct archive tag and preview PID. These checks did not start a build, preview, publication or browser and do not constitute a live browser run.

## Reusing Completed Focus Reports

Set `PRIOR_HISTORYEDIT_FOCUS_TAG` and/or `PRIOR_WORLD_FOCUS_TAG` to a completed independent focus tag to skip only that focused run. With either variable absent, its focus runs normally; the full 19-scenario gate still includes history-edit and world. Before preview or browser startup, the helper requires a safe tag, its `.done` status of zero, the exact report tag, passing result, all expected ordered step names and counts, zero console errors and failures, the shell-equivalent scenario SHA-256, and the expected Process and Robotic identities. History-edit must name `process-actions-historyedit.json`; a prior world scenario must live under the ticket generated folder and contain the canonical helper-generated world fixture.

The full report SHA-256 is retained and both supplied reports are revalidated immediately before the full gate; publication and activation verification also runs then. The shell-equivalent hash strips all trailing LF bytes, as command substitution does, and leaves other bytes intact. The mock check covered positive cases, altered tags, source, hashes, status, steps, identities, console errors and changed report bytes, plus shell syntax. No browser was started by that check.


## Publish-Only Rebuild

`PUBLISH_ONLY=1 V=<fresh-tag> ./rebuild-process-acceptance.sh` retains the source-receipt build and publication checks, activates and checks the local installed publication, verifies both complete component identities, then records `published status=0` without starting the browser or waiting for the optional native completion marker. `$G/$V-process-identity.value` and `$G/$V-robotic-identity.value` each contain the exact `wasmSha256 provenanceSha256` pair; existing identity diagnostic logs remain separate. Both files are written only after both identities verify and match the expected format. A later standalone browser gate must additionally verify the served activation.

With the option absent, the optional native wait and browser acceptance remain in their normal order. A ticket-generated mock passed the publish-only and normal browser paths, rejected a malformed identity and an activation failure, and checked shell syntax; no actual build, activation or browser was started by the mock.
