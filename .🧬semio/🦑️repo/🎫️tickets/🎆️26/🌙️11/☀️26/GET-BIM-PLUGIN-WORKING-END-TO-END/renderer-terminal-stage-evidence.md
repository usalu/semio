# Renderer Terminal Stage Evidence

Ticket-only candidate: `renderer-terminal-stage.patch` targets the renderer owner and adds a small terminal helper and closed event schema. Both held 5f47 and live owner matched SHA-256 `73f6ebd723e0d2b243e1a1a1acc72ec79712adc90cfd923b3c01a0decaa04fdb` at 04:56 UTC. Recheck preimage immediately before any controlled application; the live publisher owns its cut and is untouched.

Each renderer row invokes the helper around its existing work. `reused` is emitted only after retained roster check and recheck; `produced` only after staging, view/cut rechecks, lane storage recheck and compiler product callback return. Failure/cancellation rethrow the original error after one event, and elapsed time comes from a monotonic clock. The event describes this package operation, not success of the outer compiler store generation recheck, later component publication, server readiness, or acceptance. Schema is staged alongside the code, but this prototype does not yet invoke the existing schema validator at runtime. Logging failure behavior and event transport integration require review before application.

The language-neutral fixture covers reuse, production, staging failure and cancellation. The ticket-local TypeScript helper is byte-identical to the helper new-file hunk in the patch. Managed Bun run `20261210T045708147Z-56744-qi7jzl` executed the actual helper against four cases; independent SQLite oracle `20261210T045738890Z-59478-j6741o` derived outcomes from operation steps and matched all four and checked event shape. The first oracle attempt failed from a quoting typo and was corrected before the successful run. These are isolated helper tests: no production-owner integration, cross-language schema validation, full typecheck, actual compiler/store or real retained-publication test is claimed. The owner hunk and schema must still receive a registered focused integration test, typecheck, and normal review before deployment.

From the workspace reproduce with `repo tools exec --light bun -- <ticket>/renderer-terminal-test.ts <ticket>/🗑️generated/renderer-terminal-results.json` followed by `repo tools exec --light python -- <ticket>/renderer-terminal-oracle.py` (create the generated directory first). No production files were modified.

Fingerprints:

- `renderer-terminal-stage.patch`: `980f32cbdf4cfdabf481c530110d67d6435b63132be24fc250cb452314247d14`
- `renderer-terminal-helper.ts`: `8bca6898e2da48808e443487e910f8350722dd6ec264966af6122f2fe0049d14`
- `renderer-terminal-schema.json`: `0aac9b7c3055d2faf9c432dd85e96c679457766bf89d56101c27f946b83e50b2`
- `renderer-terminal-fixture.json`: `9bb64d43a9fffa5d7720cbf6e59c6472ff52a0a9bf9ba232b7dc42e3898590df`
- `renderer-terminal-test.ts`: `90a38423d5f16e4d39c198e1d2e3ee03dd0260c664a0747bca34dc5eeb291836`
- `renderer-terminal-oracle.py`: `5f7ee5d90d5cc368b529d105c6136465e4c19552d2521498e8a13eb49302eee0`
