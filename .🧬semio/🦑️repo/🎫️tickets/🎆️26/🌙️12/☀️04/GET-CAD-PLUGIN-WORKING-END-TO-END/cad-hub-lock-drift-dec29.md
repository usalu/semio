# CAD Hub lock drift on December 29

The locked CAD Core build dispatched to g1-m07 in run `20261229T110701023Z-12425-8rbls9`. Worker Cargo run `20261229T110748250Z-92587-ndu0lv` exited 101 during dependency resolution because `🌎️hub/Cargo.lock` needed updating.

The live Block 3D editor manifest declares `semio-ui-contract-colour` as an unconditional dependency. The Hub lock listed the colour package and its dependencies, but the Block 3D editor's package record omitted the edge. The sole Hub lock change adds `semio-ui-contract-colour` to that record. The four standalone CAD extension locks required no change.

| Workspace | Members | Path manifests inspected | Lock discrepancies after repair |
| --- | ---: | ---: | ---: |
| Hub | 394 | 4,482 | 0 |
| CAD Building | 2 | 637 | 0 |
| CAD Energy | 2 | 529 | 0 |
| CAD Structure | 2 | 529 | 0 |
| CAD Shape | 2 | 529 | 0 |

The path-closure audit expands workspace members, resolves inherited path dependencies and compares manifest names against each lock record. Its initial run found the one missing Hub edge. The rerun verified the five closures and found zero missing package records, missing or stale edges, or unreachable path packages. Both runs used the retained [audit script](cad-lock-edges-dec29.py). Run receipts `20261229T110918564Z-19225-ebb4sp` and `20261229T111007486Z-21603-x67csq`.

The independent SQLite comparison in `20261229T111024414Z-22410-k07hwh` found 5,254 unchanged package identities and exactly one added dependency edge. Removing that line from the repaired lock reproduced its original SHA-256 `6f8d85f3c95f3b20de856633ba21cfa8a35ab000e66aebd54aba9a5efdca9a02`. The repaired SHA-256 is `8eca1bdb367294d9cc953d72f4625ea8fe5d51c2b6b2fbd2c85d663009448b0c`.

The manifest limits check examined all five workspace roots and returned zero findings. The parent session is responsible for a fresh signed locked build on a worker with the repaired lock.
