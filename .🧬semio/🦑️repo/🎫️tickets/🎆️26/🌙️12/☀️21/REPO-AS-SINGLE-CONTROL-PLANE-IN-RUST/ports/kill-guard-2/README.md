# 🛑️ kill-guard-2 — the same rule for the mesh gate and the slice pool

`bash apply.sh --apply` (without `--apply`: check only). Files: `files.list`; the schema is the first one written. Do not apply between :50 and :56.

- Mesh: `Policy.signals.minimumPid` in the schema, gate version 44. `meshSignalV1` (one process) and `meshSignalTreeV1` (group only for its leader, never the gate's own group) throw `SignalRefusedError` with a code in en and de. Used by restart-ready, resume, reap, end-orphans, service restart (also before `taskkill`). The rule itself is `emergencySignalRefusalV1` in the gate's emergency companion (part of the gate closure), which also guards the emergency and reclaim signal port (floor 2 even without a schema value).
- Slice pool: `signalProcessTreeV1` refuses a pid below the guard schema's `minimumPid`, the parent, and the caller unless `{own:true}` says it is meant (`endWithPoolV1`).
- `kill(pid,0)` existence probes are unchanged.

Tested in a clone (Bun, not type-checked): new mesh test 2/0, new slice test 1/0, mesh 60/0, commands 23/0, paused 4/0, probe 5/0, schema-lag 2/0, emergency 21/0, reclaim 20/0, slice-orphan 4/0, reap-service 3/0. `🧱️boot` (3/1) and `🪆️captured` (2/2) are red with and without the patch. Not run: Windows, a real gate on a second machine.
