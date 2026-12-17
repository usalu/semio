# Descriptor Scheduler Generation

The held component driver passed its broker preflight but the independently built descriptor emitter selected the held guest scheduler through snapshot-only cargo helper. That scheduler declared an older admission protocol than the active host broker.

The native artifact entry now chooses the workspace scheduler only when the producer is the descriptor emitter, an exact held or ordinary descriptor lane was already verified, the caller code root is the workspace, and the emitter source is a distinct snapshot. The scheduler itself remains admitted with its Cargo inputs and checked against the broker protocol. The emitter Cargo plan and preparation still use the snapshot-only law and held source. Other artifact and unsupported-code-root paths keep their prior scheduler selection.

Run `20261216T213700113Z-9090-jsmzal`: 4 tests, 30 assertions, including SQLite authority oracle, lane verification, and held preparation guard ordering. No compiler build was performed.

Surrounding test run `20261216T213814188Z-10167-ocy3jx`: 19 passed, one setup failed. All snapshot-only refusal cases passed for live scheduler, preparation and observation roots. The ordinary descriptor custody fixture failed before assertions because its ticket-generated scratch snapshot path was 191 characters against the 160-character snapshot-root limit. Its other two static lane tests passed. No supported short alias was identified; the empty ticket scratch directory was removed. No native build was performed.
