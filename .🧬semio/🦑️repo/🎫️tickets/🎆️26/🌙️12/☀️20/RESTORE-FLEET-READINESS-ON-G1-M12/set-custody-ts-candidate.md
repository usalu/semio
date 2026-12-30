# TypeScript create-only staging candidate

This exact-base review candidate is deliberately **staging only**: it never installs a target or deletes a stage, undo, or intent. It creates a new transaction directory exclusively, writes and fsyncs a create-only intent, creates adjacent stages with `wx`, and returns `false` after staging. An existing transaction directory or stage refuses the attempt; any successfully created artifacts are retained and a repeat of that ID is refused. It may create parent directories and is not a production freeze gate or a recovery implementation. No live source was changed.

The authored function input is [set-custody-ts-candidate.txt](set-custody-ts-candidate.txt); [set-custody-ts-diff.py](set-custody-ts-diff.py) checks source SHA-256 `7c52e309ab0308b217206b46060719c7d59f4a4c672f3c8ebce04906cc133af9` and emits the unified diff under `🗑️generated/set-custody-ts-candidate.patch`, without writing a source copy. [set-custody-ts-candidate-test.ts](set-custody-ts-candidate-test.ts) independently checks the same base digest, composes the candidate in memory, transpiles it with Bun and imports it in memory. All tested filesystem operations target fresh ticket scratch.

Run `20261227T071539763Z-90442-icqtel` passed: occupied adjacent stage survives unchanged and repeat is refused; occupied undo residue and the existing target survive unchanged; and a target created during staging survives along with the prior existing target and staged incoming bytes. The latter is preserved because the candidate performs no installation, not because it implements an atomic destination compare. Run `20261227T071558460Z-93407-kwsbwv` produced the pinned review diff.

```text
repo tools exec --light bun -- '<ticket>/set-custody-ts-candidate-test.ts'
repo tools exec --light python -- '<ticket>/set-custody-ts-diff.py'
```

Replace `<ticket>` with this report's containing directory. The candidate intentionally cannot complete a set and does not provide per-member old-byte custody, directory durability, strict path anchoring, recovery, startup residue scanning, a global owner fence, or protection against another ID or legacy writer. The intent records names and delete flags, not byte hashes or durable member phases. A crash can leave a partial intent or stage and those must be treated as unresolved. Production acceptance also requires schema-backed recovery and fault injection, a properly coordinated startup freeze, identity-checked per-member custody and atomic installation. Do not apply this isolated candidate or use it to release the hold.
