# Remaining Upper Wall Sampled Energy

`verify-upper-remaining-sampled-edges.py` independently opens both hash-pinned historical IFC captures and checks the corresponding authored snapshot with IfcOpenShell and Shapely; it exits 0. For the existing 1/5 wall station the candidate room, number of warm near/far samples and conservative gross-minus-all-hosted-frame area are:

| Wall / ordinal | Source room | Samples | Area margin |
| --- | --- | ---: | ---: |
| East south / 24 | Reused `sp-u3` / 10 | 2 | 2.0628 m² |
| East north / 25 | Reused `sp-u4` / 11 | 7 | 5.7972 m² |
| North / 26 | Reused `sp-u4` / 11 | 13 | 9.1673 m² |
| South / 27 | `sp-u1` / 8 | 7 | 4.08 m² |
| Spine / 28 | Reused `sp-u3` / 10 | 9 | 5.8312 m² |
| West / 29 | Reused `sp-u2` / 9 | 6 | 5.232 m² |

Each selected edge has separated adjacent corners; every independent near point lies in the authored wall band and each far point is outside its room. East north must use `sp-u4`: the smaller `sp-u3` edge cannot beat the conservative full-window deduction. The snapshot contains no thermal property override for these six walls. Captured authoring groups are #5211–#5228.

The private fixture stages the six existing paid sampled witnesses while their exact room owners, gross measures and covers are alive, retains them for ordered publication and checks denied/one-item turns. The source-ordered first-obstacle proof is delegated to the paid cursor and has not run. The Rust fixture has not been compiled or executed.
