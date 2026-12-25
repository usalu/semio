# 🎻️ `dev playground … react` cannot start from live (2026-12-24)

`📜️script.ts` (lines 152 and 190) imports `withOrchestratorCapacityV1` from
`🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🟦️.ts`, which does not export it, on live and in
l2. Only `…/🛰️resident-servers/🧪️tests/🎻️orchestrator/🟦️.ts` refers to it. `residentOrchestratorMegabytesV1` exists. So every
React playground command ends at once with `TypeError: withOrchestratorCapacityV1 is not a function`.

Since: after 00:22 on 2026-12-24 (that night's root script did not have these lines).

Missing: the function in the host capacity module (the additional memory reservation for the orchestrating process),
or the removal of its two uses in the root script.

Website build only: the build folder's root script skips the branch when the function is missing and takes the earlier
way (lazy root capacity). No protection is switched off; only the additional reservation is left out.
