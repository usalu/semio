# Result CWP (12/11 18:45): cold authorizer walk vs vitest/config (m03/m08 workspace stage)

## Finding
- The failing chain is NOT the authorizer pair: m08's fault (reference e95b644d, identical on m02) starts at `🏗️build/🕸️graph/🕰️generations/🔌️load/🟨️.mjs` -> generations -> closure-kinds -> walk-farm -> inference -> project-nodes -> project-farm 🟨️.mjs -> host-capacity -> disk -> disk-recovery/real -> snapshot -> frozen/used -> `🔬️test-file/🧪️vitest/🟦️.ts` (`await import("vitest/config")`).
- Cold walk (captureNxAuthorizerSourcesV1, no memo, no installed packages, live tree snapshot) of that load entry, the runtime and script authorizer entries (installed true and false), project-farm, disk-recovery/real and `used`: no refusal, 3537/3600/3539 files, zero `node_modules` paths, `test-file/🧪️vitest/🟦️.ts` not captured. Only other-named vitest modules (testing/vitest, process testing vitest, declarations) are in the closure; none imports `vitest`.
- `used` imports only `vitest/📍️declarations` (HEAD 0aa757588225 has the same). The only fault log with this text is `.cache/f/faults/e95b644d.log` written 08:49, before the 08:59 `used` / 09:01 vitest edits. So the current tree cannot produce the refusal; m03/m08 are walking a stale pre-08:59 copy of `used` (replica lag) or an older pinned tool. The live tree needs no source fix; a worker with a current replica stops hitting it. (m03 at 18:31 fleet status already shows repo-mcp, fault null.)

## Done
- Regression test in `⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🧪️tests/🧭️closure-law/🟦️.ts`: "the workspace-stage cold walks of the graph and authorizer entries reach no test runner or node_modules path" (load .mjs, project-farm .mjs, disk-recovery/real, used). Complements WSF's authorizer-entry law.

## Verified-by
- `repo test-file` closure-law file: 11/11 pass (369 s), incl. the new test.

## Not done
- Worker-side trees not inspectable from here; stale-replica cause inferred from fault-log timestamp + live cold walk. If m08 still fails after its replica applies `used`, send its tree's `used` header hash.
- No INSTALL REQUEST (test only). Replica lag of m08 is a DSG/IN4 matter.
