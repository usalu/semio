# Resident server ingress reconciliation

Workspace root 📜️script.ts imported and called residentGrantMegabytesV1 while the initially read live resident-servers owner, closed schema and table lacked that export and grant field. At that point this was a live-source mismatch, not evidence that the stored repo launcher supplied the missing export. Four available source snapshots (main, repo, repo-2, repo-3) also lacked the symbol.

Immediately before a guarded edit, a concurrent replica update restored the owner, schema, table and tests. The guard detected the new export and refused the edit; workspace root was not changed. The restored contract authors grantMegabytes 1024 for dev playground, preserves retained reservation, and leaves other resident rows on their existing service or flat command handling. Its existing test checks the playground value, absent values, custom row and schema.

repo test-file for the resident-server target did not execute a test: stored tool generation a887f962164c reads ledger format 8, while an active row uses format 9. The live tool had fallen back because an import under 🏃️process/💾️state/🤝️handoff/📥️source/🟦️.ts was missing; the emitted path was truncated. Snapshot a98ad7fdb0b9 changed concurrently, and no test verdict is established. The parent owns direct ingress retry and shared tooling recovery.
