# Interim capture on 7bc6452f715a: what recompiles (27 Dec 21:40, computed, nothing built)

Method: the fix scripts applied in memory on the capture (`interim-overlay.py`), reverse dependency closure from the manifests (`interim-impact.py`). "changed" = crates holding a changed file; "recompile" = those and every dependant inside the component; "observing" = units whose DSL derive records reads, which are never stored and compile locally on every new capture path, changed or not (procedural 107, brep 46, draw 6, math 6).

| set | files | procedural changed | procedural recompile | + unchanged observing | compiled locally at least | emitter | brep | draw | math |
|---|---|---|---|---|---|---|---|---|---|
| upper-only | 11 | 5 | 26 | 106 | 107 of 132 | 0 | 0 | 0 | 0 |
| a | 18 | 9 | 117 | 90 | 107 of 207 | 0 | 18 | 6 | 6 |
| b | 20 | 10 | 126 | 90 | 107 of 216 | 0 | 27 | 15 | 15 |
| c | 44 | 23 | 128 | 90 | 107 of 218 | 0 | 28 | 16 | 16 |
| d | 60 | 33 | 152 | 87 | 107 of 239 | 0 | 54 | 31 | 31 |
| e | 93 | 47 | 685 | 0 | 107 of 685 | 69 | 461 | 218 | 218 |

- upper-only (preview-eval, editor, viewer without the flow host) does not compile: examples-3d-fix calls `settle_refused_evaluation` / `refused_evaluation_demands` from the flow host latch.
- a = examples-3d-fix + preview-run-reasons; preview-run-reasons needs interim-flow-host-cold applied first (anchor), so a cannot be applied without b: a = b as scripted.
- b = a + interim-flow-host-cold (no bottom crate). c = b + scene-deadline-carriers + drawing-export (3) + bilingual-strings. d = c + node disable (files taken from release27: port-node-disable.py does not apply to the capture). e = d + document-archive-copy.
- Not included in any set: retirement-payable/bulk quotes (bottom crate) and their host/session close follow-ups.

## Time and space (estimates from this evening, one Mac to ourselves)

| set | procedural compile | link, transpile, describe | total |
|---|---|---|---|
| b, c | 25-35 min | about 16 min (measured 20:38-20:53) | 40-55 min |
| d | 28-40 min | 16 min | 45-60 min |
| e | 60-90 min | 16-20 min | 75-110 min |

Basis: the first pass on 7bc6452f715a compiled 217 units and reused 924 in 31-48 min under memory contention. Assumes the store still holds the 7bc entries and the emitter restores from it. Image: the storage gate wants the predicted pass plus 2 GB at the start (8679 MiB seen for a fresh pass); 7750 MiB are free now, so the other session's lane has to leave or be squeezed. Lane growth about 4.5 GB, about 1.6 GB squeezed. brep/draw/math are not needed for the interim; each would add about 15-25 min.

## Recommendation

c. It costs 2 crates more than b (128 against 126). d costs another 24 crates, cheap in itself, but needs a node-disable port for the capture first. e is three to four times the work. Whether c makes the 2D examples and SVG export work is not verified: nothing of it has been compiled.

Script: `interim-derive.sh check|seal c` (check ran: all scripts of c apply).
