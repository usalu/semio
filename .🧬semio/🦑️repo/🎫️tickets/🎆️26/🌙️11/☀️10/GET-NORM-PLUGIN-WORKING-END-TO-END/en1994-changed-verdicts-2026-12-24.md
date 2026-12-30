# EN 1994: examples and documents whose verdict or governing row changes (24 December)

Old: oracle and documents of the frozen tree. New: oracle and documents of the live tree. Both sides are the Python oracle; the Rust side is not compiled. "open" means that no row fails and at least one waits for an unconfirmed value.

- **From open to fail (2):** `bridge-fatigue-vehicle` (its column, load introduction 3.277) and `slab-punching-pass`, now `slab-point-force-fail`.
- **From fail to open: none.**
- `beam-connection-pass`, the floor beam, the bridge and the default document stay open. Their column loads or stress range were lowered; the original cases are kept as `column-introduction-fail` and `bridge-stud-weld-fail`.
- Many documents share one column with 1200 and 400 kN, so the new load introduction row (3.277) now governs them. The rows these documents are made for are unchanged unless listed.
- "—" means that the oracle had no such row. Rows for stud detailing, load introduction and the studs beside supports are new in the oracle; the first two existed in the program before.
- Not in the oracle, so not in this list: fire rows, input rows except own weight, design cases.

| Document | Old verdict, governing row | New verdict, governing row | Rows that changed between fail and not fail (old → new) |
|---|---|---|---|
| example composite-bridge-girder | open, 2.6.8.2.delta-sigma.girder-G1 0.972 | open, 6.6.5.detailing.girder-G1 1.000 | none |
| example composite-showcase | fail, 2.6.8.3.stud.beam-B3-end-span 49.953 | fail, 2.6.8.3.stud.beam-B3-end-span 49.953 | 6.7.4.introduction.col-C1-filled — → 3.277 fail; 6.7.4.introduction.col-C2-encased — → 1.901 fail; 6.7.4.introduction.col-C3-partially-encased — → 8.052 fail |
| example composite-floor-beam | open, 9.3.sheeting.slab-S1 0.920 | open, 6.6.5.detailing.beam-B1 0.979 | none |
| example composite-floor-beam-failing | fail, 6.6.1.2.etamin.beam-B1 5.101 | fail, 6.6.1.2.etamin.beam-B1 5.101 | 6.6.5.detailing.beam-B1 — → 1.765 fail; 6.7.4.introduction.col-C1 — → 3.277 fail |
| beam-bar-spacing-fail | fail, 7.4.crack.beam-B1 1.067 | fail, 6.6.2.perstud.beam-B1 4.698 | 6.6.2.perstud.beam-B1 — → 4.698 fail; 6.6.6.vlrd.beam-B1 0.000 → 1.250 fail; 6.7.4.introduction.col-C1 — → 3.277 fail |
| beam-bending-fail | fail, 6.6.2.perstud.beam-B1 12.491 | fail, 6.6.2.perstud.beam-B1 12.491 | 6.7.4.introduction.col-C1 — → 3.277 fail |
| beam-cantilever | fail, 9.3.sheeting.slab-S1 1.018 | fail, 6.7.4.introduction.col-C1 3.277 | 6.7.4.introduction.col-C1 — → 3.277 fail |
| beam-cantilever-fail | fail, 7.4.3.tension-stiffening.beam-B1 1.793 | fail, 6.7.4.introduction.col-C1 3.277 | 6.7.4.introduction.col-C1 — → 3.277 fail |
| beam-cantilever-studs-fail | new document | fail, 6.7.4.introduction.col-C1 3.277 | 6.6.3.1.prd.beam-B1 1.566 fail, 6.7.4.introduction.col-C1 3.277 fail, 9.3.sheeting.slab-S1 1.018 fail |
| beam-class4-fail | fail, 6.6.6.vlrd.beam-B1 1.276 | fail, 6.7.4.introduction.col-C1 3.277 | 6.7.4.introduction.col-C1 — → 3.277 fail |
| beam-connection-fail | fail, 6.6.2.perstud.beam-B1 8.378 | fail, 6.6.2.perstud.beam-B1 8.378 | 6.7.4.introduction.col-C1 — → 3.277 fail |
| beam-connection-pass | open, 7.3.1.deflection.beam-B1 0.964 | open, 6.6.5.detailing.beam-B1 0.979 | none |
| beam-construction-fail | fail, 6.2.1.construction.beam-B1 1.719 | fail, 6.7.4.introduction.col-C1 3.277 | 6.7.4.introduction.col-C1 — → 3.277 fail |
| beam-deflection-fail | fail, 6.6.1.2.etamin.beam-B1 2.280 | fail, 6.7.4.introduction.col-C1 3.277 | 6.7.4.introduction.col-C1 — → 3.277 fail |
| beam-end-span | fail, 7.4.crack.beam-B1 1.018 | fail, 6.7.4.introduction.col-C1 3.277 | 6.7.4.introduction.col-C1 — → 3.277 fail |
| beam-end-span-hogging-fail | fail, 7.4.3.tension-stiffening.beam-B1 13.565 | fail, 7.4.3.tension-stiffening.beam-B1 13.627 | 6.7.4.introduction.col-C1 — → 3.277 fail |
| beam-end-span-point-offset | fail, 9.3.sheeting.slab-S1 1.018 | fail, 6.7.4.introduction.col-C1 3.277 | 6.7.4.introduction.col-C1 — → 3.277 fail |
| beam-high-grade-fail | new document | fail, 6.6.6.vlrd.beam-B1 3.324 | 6.6.3.1.prd.beam-B1 1.301 fail, 6.6.2.perstud.beam-B1 1.301 fail, 6.6.6.vlrd.beam-B1 3.324 fail, 6.2.2.4.vm-sagging.beam-B1 1.122 fail, 7.3.1.deflection.beam-B1 1.243 fail |
| beam-hogging-interaction-fail | fail, 6.6.6.vlrd.beam-B1 2.841 | fail, 6.6.2.perstud.beam-B1 10.017 | 6.6.2.perstud.beam-B1 — → 10.017 fail; 6.6.3.1.prd.beam-B1 — → 2.087 fail; 6.7.4.introduction.col-C1 — → 3.277 fail; 7.2.2.stress.beam-B1 0.871 → 1.479 fail |
| beam-inputs-missing | fail, input.own-weight.composite.beam-B1 2.278 | fail, 6.7.4.introduction.col-C1 3.277 | 6.7.4.introduction.col-C1 — → 3.277 fail |
| beam-interior-span | fail, 9.3.sheeting.slab-S1 1.018 | fail, 6.7.4.introduction.col-C1 3.277 | 6.7.4.introduction.col-C1 — → 3.277 fail |
| beam-interior-span-point-offset | fail, 9.3.sheeting.slab-S1 1.018 | fail, 6.7.4.introduction.col-C1 3.277 | 6.7.4.introduction.col-C1 — → 3.277 fail |
| beam-neighbour-studs-fail | new document | fail, 6.7.4.introduction.col-C1 3.277 | 6.6.3.1.prd.beam-B1 1.958 fail, 7.4.crack.beam-B1 1.050 fail, 6.7.4.introduction.col-C1 3.277 fail, 9.3.sheeting.slab-S1 1.018 fail |
| beam-partial-connection | fail, 6.6.1.2.etamin.beam-B1 3.578 | fail, 6.6.1.2.etamin.beam-B1 3.578 | 6.7.4.introduction.col-C1 — → 3.277 fail |
| beam-patch-bending-fail | new document | fail, 6.6.6.vlrd.beam-B1 1.919 | 6.6.6.vlrd.beam-B1 1.919 fail, 6.4.patch.beam-B1 1.043 fail |
| beam-point-load-offset | fail, 6.6.1.2.etamin.beam-B1 1.431 | fail, 6.7.4.introduction.col-C1 3.277 | 6.7.4.introduction.col-C1 — → 3.277 fail |
| beam-section-overruled | fail, 6.6.6.vlrd.beam-B1 1.700 | fail, 6.7.4.introduction.col-C1 3.277 | 6.7.4.introduction.col-C1 — → 3.277 fail |
| beam-shear-fail | fail, 6.2.2.4.vm.beam-B1 4.025 | fail, 6.6.2.perstud.beam-B1 11.557 | 6.6.2.perstud.beam-B1 — → 11.557 fail; 6.6.3.1.prd.beam-B1 — → 2.408 fail; 6.7.4.introduction.col-C1 — → 3.277 fail |
| beam-short-studs-fail | new document | fail, 6.6.1.2.etamin.beam-B1 2.185 | 6.6.1.2.etamin.beam-B1 2.185 fail, 6.6.5.detailing.beam-B1 1.140 fail, input.own-weight.composite.beam-B1 1.181 fail |
| beam-stud-spacing-fail | fail, 6.6.1.2.etamin.beam-B1 4.771 | fail, 6.6.1.2.etamin.beam-B1 4.771 | 6.6.5.detailing.beam-B1 — → 1.765 fail; 6.7.4.introduction.col-C1 — → 3.277 fail |
| beam-studs-nonuniform | fail, 6.6.5.5.spacing.beam-B1 1.520 | fail, 6.7.4.introduction.col-C1 3.277 | 6.6.5.detailing.beam-B1 — → 1.520 fail; 6.7.4.introduction.col-C1 — → 3.277 fail |
| beam-studs-nonuniform-fail | fail, 6.6.5.5.spacing.beam-B1 1.961 | fail, 6.7.4.introduction.col-C1 3.277 | 6.6.5.detailing.beam-B1 — → 1.961 fail; 6.7.4.introduction.col-C1 — → 3.277 fail |
| beam-tension-stiffening-fail | fail, 7.4.3.tension-stiffening.beam-B1 1.761 | fail, 6.7.4.introduction.col-C1 3.277 | 6.7.4.introduction.col-C1 — → 3.277 fail |
| beam-uplift | fail, 6.6.3.1.prd.beam-B1 inf | fail, 6.6.3.1.prd.beam-B1 inf | 6.7.4.introduction.col-C1 — → 3.277 fail |
| beam-variable-deflection-fail | fail, 6.6.2.perstud.beam-B1 32.790 | fail, 6.6.2.perstud.beam-B1 32.790 | 6.7.4.introduction.col-C1 — → 3.277 fail |
| bridge-cantilever | fail, 2.6.8.2.delta-sigma.beam-B1 8.361 | fail, 2.6.8.3.stud.beam-B1 9.230 | 6.7.4.introduction.col-C1 — → 3.277 fail |
| bridge-fatigue-vehicle | open, 6.6.1.2.etamin.beam-B1 1.000 | fail, 6.7.4.introduction.col-C1 3.277 | 6.7.4.introduction.col-C1 — → 3.277 fail |
| bridge-fatigue-vehicle-end-span | fail, 2.6.8.3.stud.beam-B1 2.382 | fail, 2.6.8.3.stud.beam-B1 3.501 | 6.7.4.introduction.col-C1 — → 3.277 fail |
| bridge-fatigue-vehicle-interior-span | fail, 2.6.8.3.stud.beam-B1 2.522 | fail, 2.6.8.3.stud.beam-B1 3.328 | 6.7.4.introduction.col-C1 — → 3.277 fail |
| bridge-lanes-fail | fail, 2.6.8.3.stud.beam-B1 6.133 | fail, 2.6.8.3.stud.beam-B1 6.133 | 6.7.4.introduction.col-C1 — → 3.277 fail |
| bridge-lanes-recommended-fail | fail, 2.6.8.3.stud.beam-B1 5.224 | fail, 2.6.8.3.stud.beam-B1 5.224 | 6.7.4.introduction.col-C1 — → 3.277 fail |
| bridge-stud-weld-fail | new document | fail, 2.6.8.3.stud.girder-G1 1.239 | 2.6.8.3.stud.girder-G1 1.239 fail |
| bridge-unpropped-fail | new document | fail, 2.6.8.3.stud.beam-B1 5.346 | 2.5.4.1.shear-lag.beam-B1 1.151 fail, 2.lm1.beam-B1 1.988 fail, 7.3.1.deflection.beam-B1 1.742 fail, 2.6.8.2.delta-sigma.beam-B1 4.255 fail, 2.6.8.3.stud.beam-B1 5.346 fail, 2.6.6.5.cross-spacing.beam-B1 1.267 fail, input.own-weight.construction.beam-B1 1.260 fail |
| column-bars-fail | new document | fail, 6.7.4.introduction.col-C1 10.933 | 6.7.3.mn.col-C1 2.270 fail, 6.7.4.introduction.col-C1 10.933 fail |
| column-encased | fail, 6.6.1.2.etamin.beam-B1 1.431 | fail, 6.7.4.introduction.col-C1 1.901 | 6.7.4.introduction.col-C1 — → 1.901 fail |
| column-encased-fail | fail, 6.7.3.mn.col-C1 2.271 | fail, 6.7.4.introduction.col-C1 4.597 | 6.7.4.introduction.col-C1 — → 4.597 fail |
| column-filled | fail, 6.6.1.2.etamin.beam-B1 1.431 | fail, 6.7.4.introduction.col-C1 3.277 | 6.7.4.introduction.col-C1 — → 3.277 fail |
| column-filled-fail | fail, 6.7.3.mn.col-C1 2.042 | fail, 6.7.4.introduction.col-C1 3.720 | 6.7.4.introduction.col-C1 — → 3.720 fail |
| column-introduction-fail | new document | fail, 6.7.4.introduction.col-C1 1.079 | 6.7.4.introduction.col-C1 1.079 fail |
| column-rebar-axis-fail | fail, 6.7.3.mn.col-C1 1.161 | fail, 6.7.4.introduction.col-C1 4.262 | 6.7.4.introduction.col-C1 — → 4.262 fail |
| column-resistance-fail | fail, 6.7.3.mn.col-C1 1000000.000 | fail, 6.7.3.mn.col-C1 1000000.000 | 6.7.4.introduction.col-C1 — → 19.365 fail |
| column-section-overruled | fail, 6.6.1.2.etamin.beam-B1 1.431 | fail, 6.7.4.introduction.col-C1 2.780 | 6.7.4.introduction.col-C1 — → 2.780 fail |
| column-uplift | fail, 6.6.1.2.etamin.beam-B1 1.431 | fail, 6.7.4.introduction.col-C1 5.314 | 6.7.4.introduction.col-C1 — → 5.314 fail |
| column-wall-slender-fail | fail, 6.6.1.2.etamin.beam-B1 1.431 | fail, 6.7.4.introduction.col-C1 4.088 | 6.7.4.introduction.col-C1 — → 4.088 fail |
| forgotten-entries | fail, 6.7.3.mn.col-C3 1000000.000 | fail, 6.7.3.mn.col-C3 1000000.000 | 6.7.4.introduction.col-C1 — → 6.921 fail; 6.7.4.introduction.col-C2 — → 1.387 fail; 6.7.4.introduction.col-C3 — → 10.401 fail |
| slab-bars-fail | new document | fail, 9.7.3.mk.slab-S1 4.671 | 9.7.2.mrd.slab-S1 1.083 fail, 9.7.3.mk.slab-S1 4.671 fail, 9.7.5.vrd.slab-S1 3.361 fail, 9.8.sls.slab-S1 4.154 fail |
| slab-bending-fail | fail, 9.7.3.mk.slab-S1 2.519 | fail, 6.7.4.introduction.col-C1 3.277 | 6.7.4.introduction.col-C1 — → 3.277 fail |
| slab-concrete-thickness-fail | fail, 6.6.1.2.etamin.beam-B1 1.431 | fail, 6.7.4.introduction.col-C1 3.277 | 6.7.4.introduction.col-C1 — → 3.277 fail |
| slab-continuous | fail, 6.6.1.2.etamin.beam-B1 1.431 | fail, 6.7.4.introduction.col-C1 3.277 | 6.7.4.introduction.col-C1 — → 3.277 fail |
| slab-insulation-fail | fail, 6.6.1.2.etamin.beam-B1 1.431 | fail, 6.7.4.introduction.col-C1 3.277 | 6.7.4.introduction.col-C1 — → 3.277 fail |
| slab-overall-thickness-fail | fail, 6.6.1.2.etamin.beam-B1 1.431 | fail, 6.7.4.introduction.col-C1 3.277 | 6.7.4.introduction.col-C1 — → 3.277 fail |
| slab-point-force-fail | open, 6.6.5.5.spacing.beam-B1 0.760 | fail, 9.7.2.mrd.slab-S1 5.350 | 6.7.4.introduction.col-C1 — → 3.277 fail; 9.7.2.mrd.slab-S1 — → 5.350 fail; 9.7.3.mk.slab-S1 — → 4.373 fail; 9.7.5.vrd.slab-S1 — → 1.806 fail; 9.8.sls.slab-S1 — → 1.953 fail |
| slab-point-force-shear-fail | new document | fail, 9.7.3.mk.slab-S1 1.093 | 9.7.3.mk.slab-S1 1.093 fail |
| slab-punching-fail | fail, 9.7.6.punching.slab-S1 1.697 | fail, 9.7.2.mrd.slab-S1 16.003 | 6.7.4.introduction.col-C1 — → 3.277 fail; 9.7.2.mrd.slab-S1 — → 16.003 fail; 9.7.3.mk.slab-S1 — → 13.656 fail; 9.7.5.vrd.slab-S1 — → 5.221 fail; 9.8.sls.slab-S1 — → 6.431 fail |
| slab-shear-fail | fail, 9.7.3.mk.slab-S1 4.384 | fail, 9.7.3.mk.slab-S1 4.384 | 6.7.4.introduction.col-C1 — → 3.277 fail |
| slab-shear-resistance-fail | fail, 9.7.2.mrd.slab-S1 9.611 | fail, 9.7.2.mrd.slab-S1 9.611 | 6.7.4.introduction.col-C1 — → 3.277 fail |
| slab-sheeting-deflection-fail | fail, 9.3.sheeting.slab-S1 3.436 | fail, 9.3.sheeting.slab-S1 3.436 | 6.7.4.introduction.col-C1 — → 3.277 fail |
| slab-sheeting-weight-stage-fail | fail, 7.4.crack.beam-B1 1.018 | fail, 6.7.4.introduction.col-C1 3.277 | 6.7.4.introduction.col-C1 — → 3.277 fail |
| slab-top-reinforcement-fail | fail, 6.6.1.2.etamin.beam-B1 1.431 | fail, 6.7.4.introduction.col-C1 3.277 | 6.7.4.introduction.col-C1 — → 3.277 fail |
| stand-ins-unentered | fail, 6.6.1.2.etamin.beam-B1 1.360 | fail, 6.7.4.introduction.col-C2 6.921 | 6.7.4.introduction.col-C1 — → 3.277 fail; 6.7.4.introduction.col-C2 — → 6.921 fail; 6.7.4.introduction.col-C3 — → 1.901 fail; 9.7.3.mk.slab-S2 — → 1.007 fail |

Unchanged in verdict and governing row: the default document (Rust constructor) and `column-inputs-missing`.

## Added on 25 December (second review)

| Document | Before | Now |
|---|---|---|
| Opened floor example, default document (Rust), `beam-connection-pass` with 1.0 mm slab sheeting | open, sheeting 0.920 | fail, 1.009 (ponding); kept as `slab-ponding-fail`. The three now have 1.2 mm: open, 0.771 |
| Bridge example with 12 cm²/m of bars | open, crack row 0.922 | fail, 1.039; kept as `bridge-least-bars-fail`. The example now has 15 cm²/m: open, 0.896 |
| `stand-ins-unentered` | sheeting open, 0.920 | would fail; its first slab now has 1.2 mm |

Values that moved without a new verdict: `slab-continuous` and `slab-sheeting-weight-stage-fail` 1.018 to 1.128, `slab-sheeting-deflection-fail` 3.436 to 5.309 (all in the sheeting row).

Not part of the comparison above: the row of Table 4.7 for concrete-filled columns, new since 24 December, fails with 1.83 or more in most of these documents; all of them failed before.
