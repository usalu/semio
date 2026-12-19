# Promotion candidate probe: "Original parent Script process invocation required" (84d43849)

## Cause
- Raised by `receiveScriptProcessInvocation` (`🧰️framework/🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🟦️.ts`): a command kernel refuses to run without the process envelope (`SEMIO_SCRIPT_PROCESS_INVOCATION`) that only an authentic `repo` launch creates. The guard is correct and unchanged.
- The promotion load check (`loadCheckOfSnapshotV1` -> `runSelfCheckV1` in `🏛️sealed/📤️promotion/🟦️.ts`) started the candidate door directly (`<loader> <digest> --semio-role=door repo leases status`). The door then entered the kernel with the real command, with no launcher in front, so there was no envelope. Real `repo leases status` works because the launcher mints it.
- 24 runs between 01:35 and 01:50 hit it, each blocking the candidate.

## Fix (clean, guard untouched)
The probe must not run the command; it proves the candidate door and its kernel. `runSelfCheckV1` now sets `policy.check.selfCheckVariable` (`SEMIO_SEALED_SELF_CHECK=1`), and `runDoorKernelV1` (`🏛️sealed/🚪️entry/🚀️kernel/🟦️.ts`) answers it with `checkDoorKernelV1`: it starts the kernel its store holds under the check argument (authenticating snapshot and loader exactly like a command start) and runs no command. An empty store answers 0. A real command start without the variable still needs the envelope. This landed in the tree from a peer's concurrent edit just before my first promotion attempt (01:52); I verified it is the root cause and added the missing contract test.

## Test
`🏛️sealed/🧪️tests/🚪️door-kernel/🟦️.ts` (new test) with vectors in `🔣️.json` (`selfCheck`): variable and commands equal policy, Ajv validates the policy shape (independent third-party oracle), the probe spawn sets the variable, a door with the variable answers 0 on an empty store and starts nothing, one without it (`0` or absent) refuses. 7 pass.

## Promotion
`SEMIO_REPO_SEAL=promote ... repo doctor --only=tools` exit 0; sealed snapshot `bf139d69b2aa` (fresh); a second doctor run reports no unpromoted change. Waiting fixes (lossless sidecar hand-over, local unit admission) are in the tree and now sealed.
