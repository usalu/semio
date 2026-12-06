# 🧭 Wave 1206 Brief (12/06 02:45)

Coordinator: main chat (Opus 5.5 medium). Executors: Sonnet 5.5 medium. Audits: Haiku 5.5 medium.
Goal: no workfleet blockers; remote caching and remote execution work end to end. Proof = worker feedback (wave 14 `worker-feedback-wave-14.md`, newer waves when they appear) and live train/fleet signals.

All rules of `brief-wave-1205c.md` and the briefs it names apply unchanged (W = this `wave-1127` folder, T = the ticket root).
Stage root for this wave: `/Users/ueli/semio-wave-sp/1206/<LANE>/`.
Additions:
- If the fleet mechanism (`repo` train, proof slots, fleet workers) does not answer within its deadline, fall back to native tools (cargo/bun/tsc run directly under `T/🧰️scripts/proof-slot.sh`). Never wait idle.
- Disk/RAM pressure: delete only your own generated output or stale caches named in `result-DG*.md`; never another lane's stage.
- One line in `W/coordination.md` with prefix `<LANE> HH:MM (12/06):`.
