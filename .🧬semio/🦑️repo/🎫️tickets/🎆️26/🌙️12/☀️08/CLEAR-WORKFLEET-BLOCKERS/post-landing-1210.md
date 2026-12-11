# 🛬️ Post-Landing Dispatch (Wave 12/10)

When `## … INSTALL LANDED: generation` appears, the freeze lifts and these run:

| Lane | Action |
|---|---|
| TC2 | `codesign -dr -` on `~/.local/bin/repo` and new `g/<hash>/repo` → `identifier "semio.repo"` |
| RD | `repo serve list` from installed binary; Rust entrypoint tests |
| CQ | `repo cargo -- test -p semio-framework-capacity-decision` + status tests; measure queue wait |
| FS | apply `🗑️generated/lw/patch/test-rust-no-wall-clock.diff`; rerun TS suite |
| SC | `promo-patch/apply.py`, `apply2.py`, verdict tests; measure promotion before/after |
| PG | Rust engine tests; `🗑️generated/pg/race-patch.py`; race tests ×2 |
| SV | `🧰️scripts/sv/apply-sv.py --check`, then apply; tests; m18 needs one human restart |
| RB | topology patch; Rust capability gate compile |
| DG | Rust trash/compaction/`restore --audit` compile; `vanished.ts` regression check |
| MC | `repo cargo -- test -p semio-framework-repo-mcp-front`; `check -p semio-framework-repo-cli` |
| BR | infinite-dag, os-flow-wasm checks |
| VP | `repo-cli event_daemons`; image-shards + shard-growth check |
| LK | doctor --only=dependencies clean; `repo verify cargo-members`; locks-refresh via repo run |
| WD/RC | verify fleet workers adopt (fault field, cache.refused.<reason>, disk floor) |
