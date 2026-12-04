# Cargo Lock Edit-Health Audit

The local fleet edit-health store at inspection reported g1-m05 broken in eight TypeScript test files. Its capped diagnostics include TS2322 in the two host-capacity cancellation scheduler mocks at line 17; TS2769 in scheduler pause handover line 40 and pause line 69; TS2367 at pause identity line 27 and TS2339 at line 33; and TS2345 in submission lines 41, 64 and 69. The file list additionally names heartbeat and lock-queue tests. The ten reported diagnostics are the configured maximum, so do not assume there are no others. g1-m12 reports production cargo/🚪️launcher/🟦️.ts:101–102 TS7053 because a lock kind is absent from an indexed object; a separate owner is repairing it.

The fleet edit-health gate applies to cargo independent of whether the reported files are production code. Its policy at 🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🚒️edit-health/🧬️schema/🔣️.json sets a 120-second maximum wait and five-second poll. The wait owner says it then proceeds and the build invocation handles wait failure; cancellation remains cancellation. This is bounded advice, not a permanent block. No switch should be used to circumvent it.

The previously exercised scoped lock-writing route is `repo cargo --store=shared --configuration=prototype -- update --offline --workspace --manifest-path <owner>/Cargo.toml`; select each affected actual workspace and preserve normal admission, ownership and custody. No separately proven narrower lock-writing entry point was found. This audit did not execute an update, test or build.

## Later fleet health observation

The g1-m08 fleet record independently reported TS2322 in `🧰️framework/🔨️modules/🏃️process/🎛️owned-execution/🧪️tests/📤️long-stream/🟦️.test.ts:14,19,20`: JSON-inferred `fixture.limits.stream` widens to boolean, whereas the output type accepts literal `true` or absent. The test validates that fixture against the output schema and retains an independent SHA-256 stream witness, nonzero exit and cancellation assertions. A test-only explicitly narrowed object such as `{...fixture.limits, stream:true as const}` can satisfy the type without weakening the production contract; verify the fixture validation remains and run the focused test plus the repository scoped semantic TypeScript check. No test was run here. The same record included two scheduler pause diagnostics under separate ownership.

The g1-m12 record continued to show launcher TS7053 at lines 101–102; those lines in the live file still index `policy.subcommands` with the broader declared kind union, so stale-record status alone was not established. The snapshot owner documents root mode as a snapshot child and digest mode as the live checkout; whether a particular lock-writing request is allowed and correctly owned depends on the admitted Cargo operation and lock custody, not snapshot mode alone. No lock-writing behavior was exercised.

## Current Focused Check

The current edit-health wait identified g1-m12 Cargo launcher rather than g1-m05 scheduler tests. A focused check of the eight scheduler/cancellation files waited the standard 120 seconds, captured snapshot `sha256:449ce746630e`, and then waited for a 4096 MB capacity grant when only 577 MB was spare. It was cancelled under host memory pressure; no new compiler diagnostics were produced. No fixture or production files were changed, and the g1-m05 blocker appears stale.


## December 4, 16:28 Berlin follow-up

The long-stream test inferred the JSON fixture's stream flag as `boolean`, while the owned command intentionally accepts only `stream?: true`. The test now keeps a literal true in its passed output options and still validates the unmodified fixture with Ajv. A standalone TypeScript compiler check against the actual changed test declaration reproduced TS2322 before the narrowing and returned no semantic diagnostics after it. The file's behavioral test started through registered Bun. The Warden suspended its process during host pressure, then cancelled it after the guard wait. No behavioral test verdict or full-repository TypeScript check is verified for this edit.


## December 4, 16:55 Berlin verification

Retried the actual registered long-stream suite after admission pressure receded. Both tests passed with five assertions. The run covered the complete byte count and checksum, a nonzero child exit, and owned cancellation. The first run's Warden stop was environmental.
