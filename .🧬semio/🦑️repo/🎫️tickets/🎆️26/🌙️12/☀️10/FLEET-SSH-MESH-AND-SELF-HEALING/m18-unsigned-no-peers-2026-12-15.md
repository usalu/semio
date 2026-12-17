# g1-m18: unsigned entry and accepted 0 (2026-12-15)

Conditions that give an unsigned own entry (`identity` undefined) in a provisioning round:
- origin key not at `join(worktree,".cache/f/identity/origin.key")` because the machine state is relocated (`SEMIO_MACHINE_STATE_DIRECTORY`, protected checkout default dir, library placement): fixed, the mesh now spells the path like `machinePathV1`, falls back to the checkout cache and prefers a key matching the registered `fleet-auth.json` origin key;
- an old mesh source (before signing) in the worktree.

Conditions that give accepted 0 / known 0 (every peer "no-roster-entry"): the usable roster is empty, i.e. each row is revoked, stale, unsigned, has no origin key in the store, fails verification, or `validate("RosterEntry")` refuses it (old schema without `signature`). The store read was verified here: current code admits 10 of 15 rows.

New: `meshRosterVerdictsV1`, `meshDiagnosisV1`; `mesh.json` carries `diagnosis` (notices `mesh.entry-unsigned`, `mesh.store-rejected`, `mesh.roster-unusable`).

Live: m18 restarted three times by store orders (plain, plain, `rebaseline`); it still runs the old mesh and healer copies (no `diagnosis` key, entry unsigned, accepted 0). New files reach its tree (file count rises like g1-server), edits with a base apparently do not. Not verified because its files are unreadable from here.
