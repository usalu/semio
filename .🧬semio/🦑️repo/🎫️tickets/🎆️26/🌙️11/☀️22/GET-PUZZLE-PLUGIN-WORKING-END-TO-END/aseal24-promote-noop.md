# SEMIO_REPO_SEAL=promote ran nothing for a non-test command

Root cause: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🚦️trampoline/🟦️.ts` handles `SEMIO_REPO_SEAL=promote` by calling `promoteVerifiedV1` and returning. That function (`✅️verification/🏃️promote/🟦️.ts`) ran the argv only when it is a test operation (`test-file`, `test-rust`; `sealedVerifyCommandV1`). For any other command (`run ...`) it printed "Sealed snapshot X (fresh|promoted)." and returned 0: the documented "promote ... run nothing" mode, but indistinguishable from success. The detached background refresh (`refreshV1`) relies on the same no-run behaviour, so it could not simply be changed.

Fix (TypeScript only, no native rebuild; takes effect through the sealed implementation promotion):
- `🔣️.json`: new `backgroundVariable` (SEMIO_SEALED_BACKGROUND) and bilingual message `promoteNotRun`.
- `🟦️.ts` (policy type): `backgroundVariable`.
- `🚦️trampoline/🟦️.ts`: the detached refresh sets the background variable.
- `✅️verification/🟦️.ts`: pure `sealedPromoteDispatchV1` = verify | run | none (none only for the background refresh, bare `repo`, help).
- `✅️verification/🏃️promote/🟦️.ts`: after a successful promotion (fresh or promoted) a dispatching start runs its command on the promoted snapshot and returns its exit status; if the door cannot start it prints `promoteNotRun` (en+de) and exits 1.
- Tests: oracle `✅️verification/🧪️tests/🐍️.py` (dispatch vectors) -> `🔣️.json` regenerated; `✅️verification/🧪️tests/🟦️.ts` two new tests; `🧪️tests/🧾️verdict/🟦️.ts` bare-promotion argv adjusted.
(all paths under 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed)

Not verified: running the door on the promoted snapshot for a kernel-group install without a pin (runs like the sealed door; no activation/wasm run was done).

Test status: `repo test-file` of the two test files was started in the background; both stall in the lane clone ('Cloning 191968 source snapshot entries into lane repo-3', 5+ min). Results land in 🗑️generated/aseal24-verif.txt and aseal24-verdict.txt (aseal24-done.txt marks the end). Not yet seen green. Native install is not needed (TypeScript only); the fix reaches commands after the sealed implementation is promoted (SEMIO_REPO_SEAL=promote once, or a landing).
