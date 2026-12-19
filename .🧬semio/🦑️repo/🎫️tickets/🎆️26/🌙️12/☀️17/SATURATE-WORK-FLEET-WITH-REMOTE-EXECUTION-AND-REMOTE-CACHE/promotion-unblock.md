# Promotion Unblock

- Ran `SEMIO_REPO_SEAL=promote repo doctor --only=tools --language=en` (sealed env vars unset).
- Result: exit code 0, no blocking diagnostics. The earlier "candidate is blocked" type errors had already been fixed by concurrent edits, so no source change was needed.
- Promoted partition snapshots: preflight 4dbb306dd4a7, dependencies 049f689c8022, runtime 48e29eca9bd9, current 83a395af142e, pinned 7625608edc16, utility 6405d7125210, cache e16147c1f28b, ledger c88e71d0881c, task efd35c5fba6c.
- New sealed digest: 3d79d8068728 (promoted).
- Run log: .cache/f/runs/20261218T153218968Z-98546-98mr3a
