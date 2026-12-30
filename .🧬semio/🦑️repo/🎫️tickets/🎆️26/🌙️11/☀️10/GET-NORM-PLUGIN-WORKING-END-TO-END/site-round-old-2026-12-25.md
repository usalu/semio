# Round on http://127.0.0.1:8800

## How to run

`node site-round.mjs --url <site> --jobs 1` (table in `🗑️generated/site-round/round.md`; a stopped run resumes; `--fresh`, `--norms a,b`, `--only check,check`). The full round below took 82 minutes with one browser while cores were compiling. `step downloads` was added after this run.

## Driver-caused results in this run

Repaired: en1996 and en1997 history (an integer field was picked), en1992 labels after edit (no column header exists; it now compares the field labels of col-C1), viewer names (physics symbols such as a_g are no longer reported), console noise "interaction selection lost ... state-pruned".
Still open: en1994 nested reach (the field appears on scroll, the driver does not get there; check by hand).
Everything else that fails below is a fault of the old site.

pass 128, FAIL 56, new 6, OLD 9, check 33, n/a 19

| norm | check | verdict | s | detail |
|---|---|---|---|---|
| din16798 | catalogue | n/a | 10 | no catalogue choice on an element reached |
| din16798 | console (integers) | FAIL | 12 | ["input #3 setField refused: dispatch-failed (user window=norm-din16798-room-table) — norm.editor.edit-unresolved: newOccupants.expected an exact u32 integer, found Float(21.0)","input #5 setField refused: dispatch-failed (user window=norm-din16798-room-table) |
| din16798 | console (overtaken) | FAIL | 22 | ["input #3 setField refused: dispatch-failed (user window=norm-din16798-room-table) — norm.editor.edit-unresolved: newOccupants.expected an exact u32 integer, found Float(60.0)","input #5 setField refused: dispatch-failed (user window=norm-din16798-room-table) |
| din16798 | english | pass | 9 | no foreign chrome words |
| din16798 | files | pass | 30 | 2 commands |
| din16798 | german | pass | 8 | no foreign chrome words |
| din16798 | heights | pass | 22 | 600 900 1200 1600 2400 |
| din16798 | history | pass | 32 | value 60 (expected 60) ms {"open":1439,"edit step":994,"draft":2163,"accept":657,"undo":647,"redo":535}  |
| din16798 | integers | FAIL | 12 | [{"norm":"din16798","field":"zones[id=zone-office].occupants","before":"20","typed":"21","shown":"21","refused":true,"passed":false,"faults":["input #3 setField refused: dispatch-failed (user window=norm-din16798-room-table) — norm.editor.edit-unresolved: newO |
| din16798 | mobile | pass | 7 | page width 390, windows 1  |
| din16798 | overtaken | FAIL | 22 | [{"norm":"din16798","field":"norm-din16798-room-table/norm.din16798.play.room-table.field.zones[id=zone-office].occupants","held":"20","typed":"60","afterUndo":"60","next":"40","nextApplied":false,"lost":false,"passed":false,"faults":["input #3 setField refuse |
| din16798 | settle | pass | 33 | [] |
| din16798 | themes | pass | 17 | light rgb(247, 243, 227) dark rgb(0, 17, 23) |
| din16798 | unsafe din16798-1.draught.zone-office | OLD | 69 | old DR 12.2 of 15 %, met / expected open, asks for lower air speed / shown ? 81 % Draught rate (ISO 7730)Zone: Open office · DIN EN 16798-1:2022-03 Table NA.4 §DR · 12.215 / 15.000 changed ? 81 % Draught rate (ISO 7730)Zone: Open office · DIN EN 16798-1:2022-0 |
| din16798 | unsafe din16798-1.noise.zone-office | check | 69 | old met vs 35 dB(A) / expected Fail vs 30 dB(A) (cat. II) / shown - changed ⚠ Zone: Open office — 22 checks · u 94 %✓0 ⚠18 ✗0 ∅4 ¦ ? 94 % Indoor building-services noiseZone: Open office · DIN EN 16798-1:2022-03 Table NA.11 §L_Aeq,nT · 33.000 / 35.000 ¦ ? — ··· |
| din16798 | unsafe din16798-1.pmv.winter.zone-office | new | 69 | old PMV −0.28, met / expected open, PMV about −0.55 vs 0.5 / shown ✗ 104 % Summer PMV (ISO 7730) Zone: Open office · EN 16798-1 §7.2.2 §PMV · 0.521 / 0.500 ¦ ExplanationSummer PMV=0.521 at 0.50 clo; PMV < 0.5 ¦ Computed0.521 ¦ Limit0.500 changed ✗ Zone: Open o |
| din16798 | viewer names | FAIL | 17 | ["comfortCategory","floorAreaM2","q_design","q_fan"] |
| din18599 | catalogue | n/a | 14 | no catalogue choice on an element reached |
| din18599 | console (integers) | FAIL | 22 | ["input #2 setField refused: dispatch-failed (user window=norm-din18599-zone-tree) — norm.editor.edit-unresolved: newOccupants.expected an exact u32 integer, found Float(5.0)"] |
| din18599 | english | pass | 9 | no foreign chrome words |
| din18599 | files | pass | 62 | 2 commands |
| din18599 | german | pass | 8 | no foreign chrome words |
| din18599 | heights | pass | 34 | 600 900 1200 1600 2400 |
| din18599 | history | pass | 32 | value 560 (expected 560) ms {"open":1062,"edit step":1145,"draft":2165,"accept":343,"undo":783,"redo":688}  |
| din18599 | integers | FAIL | 22 | [{"norm":"din18599","field":"zone-living.occupants","before":"4","typed":"5","shown":"5","refused":true,"passed":false,"faults":["input #2 setField refused: dispatch-failed (user window=norm-din18599-zone-tree) — norm.editor.edit-unresolved: newOccupants.expec |
| din18599 | mobile | pass | 9 | page width 390, windows 1  |
| din18599 | overtaken | pass | 41 | 1 ok |
| din18599 | settle | pass | 49 | [] |
| din18599 | themes | pass | 17 | light rgb(247, 243, 227) dark rgb(0, 17, 23) |
| din18599 | unsafe Q_P | check | 92 | old 561, no note / expected 2601, named / shown - changed ⚠ Heated gross volume V_e — 20 checks · u 70 %✓0 ⚠6 ✗0 ∅14 ¦ ? 1.0 % Primary energy screeningHeating energy carrier · GModG §§15, 20 §Q_P · 118.092 kWh / 11360.218 kWh ¦ ✓ — ············ Heating overall |
| din18599 | unsafe Q_P | check | 92 | old 754, no note / expected 2645, named / shown - changed ⚠ Heated gross volume V_e — 20 checks · u 70 %✓0 ⚠6 ✗0 ∅14 ¦ ? 24 % Primary energy screeningHeating energy carrier · GModG §§15, 20 §Q_P · 1175.868 kWh / 4934.553 kWh ¦ ✓ — ············ Domestic hot-wat |
| din18599 | unsafe Q_P (primary energy) | check | 92 | old 561 kWh/a, no note / expected 2644, entry named / shown - changed ? 4.9 % Primary energy screeningHeating energy carrier · GModG §§15, 20 §Q_P · 561.471 kWh / 11360.218 kWh ¦ ✓ — ············ Heating overall system efficiencyGeneration efficiency · DIN V 1 |
| din18599 | zeros | pass | 30 | [{"norm":"din18599","field":"zone-living.lighting","shown":"12","followed":true,"refused":false,"lost":false,"passed":true,"faults":[]}] |
| din4108 | catalogue | n/a | 10 | no catalogue choice on an element reached |
| din4108 | english | pass | 9 | no foreign chrome words |
| din4108 | files | pass | 30 | 2 commands |
| din4108 | german | pass | 8 | no foreign chrome words |
| din4108 | heights | pass | 21 | 600 900 1200 1600 2400 |
| din4108 | history | pass | 31 | value 80 (expected 80) ms {"open":1050,"edit step":989,"draft":2179,"accept":492,"undo":642,"redo":534}  |
| din4108 | mobile | pass | 7 | page width 390, windows 1  |
| din4108 | overtaken | pass | 19 | 1 ok |
| din4108 | settle | pass | 32 | [] |
| din4108 | themes | pass | 16 | light rgb(247, 243, 227) dark rgb(0, 17, 23) |
| din4108 | unsafe Annex A condensation and drying (roof) | new | 87 | old 3.211 vs 1.0; drying 2.209 / expected 3.229 vs 0.5; drying 2.221 (row stays open) / shown ? 321 % Annex A condensation screeningEnvelope element · DIN 4108-3 5.2.2 §A.2.5 · 3.211 kg/m² / 1.000 kg/m² ¦ ? 145 % Annex A drying capacityEnvelope element · DIN 4 |
| din4108 | unsafe din4108-2.table3.floor-ground | new | 87 | old R_min 0.90, not failing / expected Fail: R 0.988 < 1.75 / shown ? 91 % Minimum thermal resistance (Table 3)Element floor-ground · DIN 4108-2 Table 3 §R_min · 0.988 m²K/W / 0.900 m²K/W changed ? 94 % Element U′ with thermal bridgesElement floor-ground · DIN |
| din4108 | unsafe din4108-4.lambda.wall-north.eps | new | 87 | old 0.57, met / expected open, "below the tabulated 0.035" / shown ? 57 % Design thermal conductivityLayer eps · DIN 4108-4 Table 1 §λ · 0.020 W/(m·K) / 0.035 W/(m·K) ¦ ? 100 % Design thermal conductivityLayer mineral-wool · DIN 4108-4 Table 1 §λ · 0.035 W/(m· |
| din4108 | viewer names | FAIL | 17 | ["thicknessM"] |
| en1990 | catalogue | n/a | 11 | no catalogue choice on an element reached |
| en1990 | english | pass | 10 | no foreign chrome words |
| en1990 | files | pass | 36 | 2 commands |
| en1990 | german | pass | 10 | no foreign chrome words |
| en1990 | heights | pass | 22 | 600 900 1200 1600 2400 |
| en1990 | history | pass | 40 | value 200 (expected 200) ms {"open":2036,"edit step":2496,"draft":2169,"accept":555,"undo":1180,"redo":1138}  |
| en1990 | mobile | pass | 9 | page width 390, windows 1  |
| en1990 | overtaken | pass | 22 | 1 ok |
| en1990 | settle | pass | 36 | [] |
| en1990 | themes | pass | 20 | light rgb(247, 243, 227) dark rgb(0, 17, 23) |
| en1990 | unsafe en1990.a14.deflection.beam-B1 | check | 507 | old 20 mm, 0.67 / expected 40 mm, 1.33, Fail / shown members[id=beam-B1].deflectionW1: field not found; members[id=beam-B1].deflectionW2: field not found; members[id=beam-B1].deflectionW3: field not found; members[id=beam-B1].deflectionLimitRatio: field not fo |
| en1990 | unsafe en1990.annex-c.beta | check | 507 | old open / expected Fail / shown - changed ⚠ Reliability class — 6 checks · u 100000000 %✓0 ⚠5 ✗0 ∅1 ¦ ? 100000000 % Target reliability index βReliability index · EN 1990 Annex B §Table B2 · -1.000 / 4.459 |
| en1990 | unsafe en1990.e12.analysis.beam-B1 | check | 507 | old info / expected Fail, 1.25 / shown members[id=beam-B1].memberAlphaCr: field not found; members[id=beam-B1].secondOrderAnalysis: field not found changed nothing |
| en1991 | catalogue | n/a | 24 | no catalogue choice on an element reached |
| en1991 | console (catalogue) | FAIL | 24 | ["interaction selection lost reason=validate-state-pruned dispatched=norm.en1991=entity:scope:1:6:floors9:office-l1 validated=norm.en1991=solid:scope:1:6:floors9:office-l1 readback=norm.en1991=solid:scope:1:6:floors9:office-l1 domains=norm.en1991:129","interac |
| en1991 | console (integers) | FAIL | 14 | ["input #3 hostEvent refused: dispatch-failed (user window=norm-en1991-properties) — norm.editor.edit-unresolved: newMixedTerrainUpwind.expected an exact u8 integer, found Float(3.0)"] |
| en1991 | console (unsafe) | FAIL | 41 | ["interaction selection lost reason=validate-state-pruned dispatched=norm.en1991=entity:scope:1:6:floors9:office-l1 validated=norm.en1991=solid:scope:1:6:floors9:office-l1 readback=norm.en1991=solid:scope:1:6:floors9:office-l1 domains=norm.en1991:129"] |
| en1991 | english | pass | 12 | no foreign chrome words |
| en1991 | files | pass | 40 | 2 commands |
| en1991 | german | pass | 11 | no foreign chrome words |
| en1991 | heights | pass | 35 | 600 900 1200 1600 2400 |
| en1991 | history | pass | 42 | value 600 (expected 600) ms {"open":2019,"edit step":2352,"draft":2322,"accept":685,"undo":1197,"redo":1133}  |
| en1991 | integers | FAIL | 14 | [{"norm":"en1991","field":"norm-inputs.mixedTerrainUpwind","before":"2","typed":"3","shown":"3","refused":true,"passed":false,"faults":["input #3 hostEvent refused: dispatch-failed (user window=norm-en1991-properties) — norm.editor.edit-unresolved: newMixedTer |
| en1991 | mobile | pass | 10 | page width 390, windows 1  |
| en1991 | overtaken | pass | 21 | 1 ok |
| en1991 | settle | pass | 36 | [] |
| en1991 | themes | pass | 24 | light rgb(247, 243, 227) dark rgb(0, 17, 23) |
| en1991 | unsafe en1991.1-1.concentrated.office-l1 | new | 41 | old Q_k 1.0 of 20 kN / expected Q_k 2.0 of 20 kN / shown ? 5.0 % Concentrated imposed load Q_kFloor office-l1 · EN 1991-1-1 Table 6.2 §6.3.1 · 1.000 kN / 20.000 kN ¦ ? — ············ Action assessment class and slenderness h_c/d_cSilo classification · EN 1991- |
| en1991 | unsafe imposed q_k, office-l1 | OLD | 41 | old 2.0 kN/m² / expected 3.0 kN/m² / shown ? 10 % Concentrated imposed load Q_kFloor office-l1 · EN 1991-1-1 Table 6.2 §6.3.1 · 2.000 kN / 20.000 kN changed ? 80 % Imposed characteristic floor load q_kFloor office-l1 · EN 1991-1-1 Table 6.1 / Eq. 6.1 §6.3.1 ·  |
| en1991 | unsafe same row | OLD | 41 | old 1.5 kN / expected 3.0 kN / shown ? 7.5 % Concentrated imposed load Q_kFloor office-l1 · EN 1991-1-1 Table 6.2 §6.3.1 · 1.500 kN / 20.000 kN changed ? 65 % Imposed characteristic floor load q_kFloor office-l1 · EN 1991-1-1 Table 6.1 / Eq. 6.1 §6.3.1 · 0.002 |
| en1992 | catalogue | pass | 25 | 1 ok |
| en1992 | console (catalogue) | FAIL | 25 | ["interaction selection lost reason=validate-state-pruned dispatched=norm.en1992=entity:scope:1:7:members7:beam-B1 validated=norm.en1992=member:scope:1:7:members7:beam-B1 readback=norm.en1992=member:scope:1:7:members7:beam-B1 domains=norm.en1992:316"] |
| en1992 | console (unsafe) | FAIL | 75 | ["interaction selection lost reason=validate-state-pruned dispatched=norm.en1992=entity:scope:1:7:members7:beam-B1 validated=norm.en1992=member:scope:1:7:members7:beam-B1 readback=norm.en1992=member:scope:1:7:members7:beam-B1 domains=norm.en1992:316"] |
| en1992 | english | pass | 16 | no foreign chrome words |
| en1992 | files | pass | 34 | 2 commands |
| en1992 | german | pass | 13 | no foreign chrome words |
| en1992 | heights | pass | 23 | 600 900 1200 1600 2400 |
| en1992 | history | pass | 43 | value 200 (expected 200) ms {"open":1794,"edit step":1601,"draft":2164,"accept":498,"undo":1445,"redo":1439}  |
| en1992 | labels after edit | check | 15 | no column header in the opening view |
| en1992 | mobile | pass | 13 | page width 390, windows 1  |
| en1992 | overtaken | pass | 24 | 1 ok |
| en1992 | settle | pass | 38 | [] |
| en1992 | themes | pass | 26 | light rgb(247, 243, 227) dark rgb(0, 17, 23) |
| en1992 | unsafe Beam B1: deflection; l/d | check | 75 | old 0.746; 1.008 / expected 0.998; 1.211 / shown - changed ✗ Office frame RC assessment — Beam B1 — 34 checks · u 122 %✓0 ⚠30 ✗4 ∅0 ¦ ✗ 122 % Torsion longitudinal steel in the tension chord (added to the bending steel) Office frame RC assessment — Beam B1 · EN |
| en1992 | unsafe Beam B1: l/d; deflection; crack width | check | 75 | old 0.806; 0.390; 0.282 / expected 0.904; 0.583; 0.325 (all open) / shown - changed nothing |
| en1992 | unsafe Beam B1: l/d; torsion steel, tension chord | OLD | 75 | old 0.999; 0.986, open / expected 1.071; 1.001, Fail / shown ? 99 % Torsion longitudinal steel in the tension chord (added to the bending steel)Office frame RC assessment — Beam B1 · EN 1992-1-1 §6.3.2(3), Eq. 6.28 §6.3.2(3), Eq. 6.28 · 0.986 / 1.000 changed ✗ |
| en1993 | catalogue | n/a | 14 | no other entry offered at norm-en1993-properties/norm-inputs.members[id=member-b1].sectionId |
| en1993 | console (catalogue) | FAIL | 14 | ["interaction selection lost reason=validate-state-pruned dispatched=norm.en1993=entity:scope:1:7:members9:member-b1 validated=norm.en1993=member:scope:1:7:members9:member-b1 readback=norm.en1993=member:scope:1:7:members9:member-b1 domains=norm.en1993:117"] |
| en1993 | console (overtaken) | FAIL | 25 | ["interaction selection lost reason=validate-state-pruned dispatched=norm.en1993=entity:scope:1:7:members9:member-b1 validated=norm.en1993=member:scope:1:7:members9:member-b1 readback=norm.en1993=member:scope:1:7:members9:member-b1 domains=norm.en1993:117"] |
| en1993 | console (unsafe) | FAIL | 77 | ["interaction selection lost reason=validate-state-pruned dispatched=norm.en1993=entity:scope:1:7:members9:member-b1 validated=norm.en1993=member:scope:1:7:members9:member-b1 readback=norm.en1993=member:scope:1:7:members9:member-b1 domains=norm.en1993:117"] |
| en1993 | english | pass | 10 | no foreign chrome words |
| en1993 | files | pass | 29 | 2 commands |
| en1993 | german | pass | 9 | no foreign chrome words |
| en1993 | heights | pass | 21 | 600 900 1200 1600 2400 |
| en1993 | history | n/a | 9 | no number field in the opening view |
| en1993 | mobile | pass | 9 | page width 390, windows 1  |
| en1993 | overtaken | pass | 25 | 1 ok |
| en1993 | settle | pass | 34 | [] |
| en1993 | themes | pass | 21 | light rgb(247, 243, 227) dark rgb(0, 17, 23) |
| en1993 | unsafe 6.3.1.nb and other stability rows | OLD | 77 | old computed with χ = 1.0 (input row failed) / expected rows open and name the length / shown ? 27 % Bridge member interactionBeam-column B1 · EN 1993-2 6 §6.2 · 0.267 / 1.000 ¦ ? 25 % Member buckling interaction 6.61/6.62, Annex ABeam-column B1 · EN 1993-1-1  |
| en1993 | unsafe effective width at the welded joint | check | 77 | old 0.973 / expected 1.012 fail / shown - changed nothing |
| en1993 | unsafe en1993.3-1.tower.tw-1 | check | 77 | old 0.0558 / expected 0.0787 / shown - changed nothing |
| en1993 | unsafe joint-w3 | check | 77 | old no row / expected 1.023 fail / shown by hand: the families-fail document is a test fixture, not a bundled example changed nothing |
| en1993 | unsafe plate checks of joint-j1 (likely …plateblock.joint-j1; id not verified) | check | 77 | old F_Ed 30 kN / expected F_Ed 75.5 kN / shown - changed nothing |
| en1994 | bridge 41 | pass | 26 | example loaded, 47 check rows, expected 41 |
| en1994 | catalogue | FAIL | 18 | [{"norm":"en1994","field":"norm-en1994-properties/norm-inputs.beams[id=beam-B1].steel.designation","choice":{"held":"HEB 300","chosen":"HEB 320"},"second":"norm-en1994-properties/norm-inputs.beams[id=beam-B1].spanM = 12000","followedChoice":false,"followedEdit |
| en1994 | console (catalogue) | FAIL | 18 | ["interaction selection lost reason=validate-state-pruned dispatched=norm.en1994=entity:scope:1:5:beams7:beam-B1 validated=norm.en1994=member:scope:1:5:beams7:beam-B1 readback=norm.en1994=member:scope:1:5:beams7:beam-B1 domains=norm.en1994:231","[actor] origin |
| en1994 | console (nested reach) | FAIL | 63 | ["interaction selection lost reason=validate-state-pruned dispatched=norm.en1994=entity:scope:1:5:beams7:beam-B1 validated=norm.en1994=member:scope:1:5:beams7:beam-B1 readback=norm.en1994=member:scope:1:5:beams7:beam-B1 domains=norm.en1994:231"] |
| en1994 | console (unsafe) | FAIL | 107 | ["interaction selection lost reason=validate-state-pruned dispatched=norm.en1994=entity:scope:1:5:slabs7:slab-S1 validated=norm.en1994=member:scope:1:5:slabs7:slab-S1 readback=norm.en1994=member:scope:1:5:slabs7:slab-S1 domains=norm.en1994:231","interaction se |
| en1994 | english | pass | 12 | no foreign chrome words |
| en1994 | files | pass | 33 | 2 commands |
| en1994 | german | pass | 9 | no foreign chrome words |
| en1994 | heights | pass | 22 | 600 900 1200 1600 2400 |
| en1994 | history | pass | 39 | value 1420 (expected 1420) ms {"open":1397,"edit step":2088,"draft":2175,"accept":523,"undo":1254,"redo":1301}  |
| en1994 | mobile | pass | 9 | page width 390, windows 1  |
| en1994 | nested reach | FAIL | 63 | not reached: beams[id=beam-B1].actions[id=Q-office].qAreaPa |
| en1994 | overtaken | pass | 23 | 1 ok |
| en1994 | settle | FAIL | 89 | [{"norm":"en1994","example":"Full showcase example","loaded":true,"left":["Evaluating…53 / 54"],"passed":false,"notices":[]}] |
| en1994 | themes | pass | 18 | light rgb(247, 243, 227) dark rgb(0, 17, 23) |
| en1994 | unsafe en1994.6.2.2.4.vm-sagging.beam-B1 | check | 107 | old 0.990 / expected 1.122, Fail / shown beams[id=beam-B1].actions[id=Q-office].qAreaPa: field not found changed ⚠ Action G-steel — 33 checks · u 100 %✓0 ⚠20 ✗0 ∅13 ¦ ? 100 % Material validity rangesComposite beam B1 · EN 1994-1-1 §3 §3 · 1.000 / 1.000 ¦ ? 94  |
| en1994 | unsafe en1994.7.4.crack.girder-G1 | OLD | 107 | old 0.922 / expected 1.039, Fail / shown ? 92 % SLS crack control and minimum reinforcementComposite beam G1 · EN 1994-1-1 §7.4 §7.4 · 0.922 / 1.000 changed nothing |
| en1994 | unsafe en1994.9.3.sheeting.slab-S1 | OLD | 107 | old 0.920 / expected 1.009, Fail / shown ? 92 % Sheeting as formwork at construction stageComposite slab S1 · EN 1994-1-1 §9.3 §9.3 · 0.920 / 1.000 changed nothing |
| en1995 | catalogue | pass | 18 | 1 ok |
| en1995 | console (catalogue) | FAIL | 18 | ["interaction selection lost reason=validate-state-pruned dispatched=norm.en1995=entity:scope:1:7:members7:beam-B1 validated=norm.en1995=member:scope:1:7:members7:beam-B1 readback=norm.en1995=member:scope:1:7:members7:beam-B1 domains=norm.en1995:43"] |
| en1995 | console (nested reach) | FAIL | 43 | ["interaction selection lost reason=validate-state-pruned dispatched=norm.en1995=entity:scope:1:7:members7:beam-B1 validated=norm.en1995=member:scope:1:7:members7:beam-B1 readback=norm.en1995=member:scope:1:7:members7:beam-B1 domains=norm.en1995:43","interacti |
| en1995 | console (unsafe) | FAIL | 82 | ["interaction selection lost reason=validate-state-pruned dispatched=norm.en1995=entity:scope:1:7:members7:beam-B1 validated=norm.en1995=member:scope:1:7:members7:beam-B1 readback=norm.en1995=member:scope:1:7:members7:beam-B1 domains=norm.en1995:43","interacti |
| en1995 | english | pass | 9 | no foreign chrome words |
| en1995 | files | pass | 32 | 2 commands |
| en1995 | german | pass | 9 | no foreign chrome words |
| en1995 | heights | pass | 20 | 600 900 1200 1600 2400 |
| en1995 | history | n/a | 8 | no number field in the opening view |
| en1995 | mobile | pass | 9 | page width 390, windows 1  |
| en1995 | nested reach | pass | 43 | 2 fields |
| en1995 | overtaken | pass | 20 | 1 ok |
| en1995 | settle | pass | 34 | [] |
| en1995 | themes | pass | 19 | light rgb(247, 243, 227) dark rgb(0, 17, 23) |
| en1995 | unsafe en1995.6.1.5.c90.beam-B1 | check | 82 | old 0.800, pass / expected 1.600, fail / shown - changed ✗ Main glulam floor beam B1 — 10 checks · u 166 %✓0 ⚠7 ✗1 ∅2 ¦ ✗ 166 % Compression perpendicular Main glulam floor beam B1 · EN 1995-1-1 §6.1.5 §6.1.5 · 4.479 MPa / 2.692 MPa ¦ Status✗ Fail ¦ Explanation |
| en1995 | unsafe en1995.7.2.winst.beam-B1, en1995.7.2.wfin.beam-B1 (shear deflection) | check | 82 | old 0.109 / 0.183 / expected 0.122 / 0.204 / shown - changed nothing |
| en1995 | unsafe en1995.8.2.2.johansen.conn-C1 | check | 82 | old -1.053, pass / expected 1.101, fail / shown - changed ✗ Bolt group at support — 4 checks · u 110 %✓0 ⚠3 ✗1 ∅0 ¦ ✗ 110 % Dowel-type connection (Johansen EYM) Bolt group at support · EN 1995-1-1 §8.2.2 §8.2.2 · 40.000 kN / 36.319 kN ¦ Status✗ Fail ¦ Explanat |
| en1996 | catalogue | pass | 18 | 1 ok |
| en1996 | console (catalogue) | FAIL | 18 | ["interaction selection lost reason=validate-state-pruned dispatched=norm.en1996=entity:scope:1:5:walls10:wall-north validated=norm.en1996=group:scope:1:5:walls10:wall-north readback=norm.en1996=group:scope:1:5:walls10:wall-north domains=norm.en1996:107"] |
| en1996 | console (history) | FAIL | 20 | ["input #3 hostEvent refused: dispatch-failed (user window=norm-en1996-properties) — norm.editor.edit-unresolved: newStoreys.expected an exact u32 integer, found Float(4.0)"] |
| en1996 | console (integers) | FAIL | 12 | ["input #3 hostEvent refused: dispatch-failed (user window=norm-en1996-properties) — norm.editor.edit-unresolved: newStoreys.expected an exact u32 integer, found Float(3.0)"] |
| en1996 | console (nested reach) | FAIL | 21 | ["interaction selection lost reason=validate-state-pruned dispatched=norm.en1996=entity:scope:1:5:walls10:wall-north validated=norm.en1996=group:scope:1:5:walls10:wall-north readback=norm.en1996=group:scope:1:5:walls10:wall-north domains=norm.en1996:107"] |
| en1996 | console (overtaken) | FAIL | 22 | ["input #3 hostEvent refused: dispatch-failed (user window=norm-en1996-properties) — norm.editor.edit-unresolved: newStoreys.expected an exact u32 integer, found Float(6.0)"] |
| en1996 | console (unsafe) | FAIL | 66 | ["interaction selection lost reason=validate-state-pruned dispatched=norm.en1996=entity:scope:1:5:walls10:wall-north validated=norm.en1996=group:scope:1:5:walls10:wall-north readback=norm.en1996=group:scope:1:5:walls10:wall-north domains=norm.en1996:107"] |
| en1996 | english | pass | 9 | no foreign chrome words |
| en1996 | files | pass | 34 | 2 commands |
| en1996 | german | pass | 9 | no foreign chrome words |
| en1996 | heights | pass | 21 | 600 900 1200 1600 2400 |
| en1996 | history | FAIL | 20 | history lists 0 edits of 3 |
| en1996 | integers | FAIL | 12 | [{"norm":"en1996","field":"norm-inputs.storeys","before":"2","typed":"3","shown":"3","refused":true,"passed":false,"faults":["input #3 hostEvent refused: dispatch-failed (user window=norm-en1996-properties) — norm.editor.edit-unresolved: newStoreys.expected an |
| en1996 | mobile | pass | 9 | page width 390, windows 1  |
| en1996 | nested reach | pass | 21 | 1 fields |
| en1996 | overtaken | FAIL | 22 | [{"norm":"en1996","field":"norm-en1996-properties/norm-inputs.storeys","held":"2","typed":"6","afterUndo":"6","next":"4","nextApplied":false,"lost":false,"passed":false,"faults":["input #3 hostEvent refused: dispatch-failed (user window=norm-en1996-properties) |
| en1996 | settle | pass | 35 | [] |
| en1996 | themes | pass | 18 | light rgb(247, 243, 227) dark rgb(0, 17, 23) |
| en1996 | unsafe en1996.5.5.1.slenderness.wall-north | OLD | 66 | old 63 % / expected 106 %, fail / shown ? 63 % Slenderness λ ≤ 27North load-bearing wall · EN 1996-1-1 §5.5.1 §5.5.1 · 17.074 / 27.000 ¦ ? 63 % Slenderness – λ = h_ef/t_ef ≤ 27North load-bearing wall · EN 1996-1-1 §5.5.1.4 §5.5.1.4 · 17.074 / 27.000 changed ✗  |
| en1996 | unsafe en1996.6.2.shear.wall-north.ulsinz | OLD | 66 | old 56 % / expected 165 %, fail / shown ? 56 % Shear / sliding V_Ed ≤ V_RdNorth load-bearing wall · EN 1996-1-1 §6.2 §6.2 · 6.600 kN / 11.770 kN changed ✗ North load-bearing wall — 78 checks · u 100000000 %✓0 ⚠41 ✗3 ∅34 ¦ ✗ 100000000 % Compression N_Ed ≤ Φ·Φ₂· |
| en1996 | unsafe en1996.7.2.eccentricity.wall-north.ulsinz | check | 66 | old rule not checked (value not stated) / expected 1.171, fail / shown - changed nothing |
| en1997 | catalogue | n/a | 10 | no catalogue choice on an element reached |
| en1997 | console (history) | FAIL | 20 | ["input #3 setField refused: dispatch-failed (user window=norm-en1997-properties) — norm.editor.edit-unresolved: newGeotechnicalCategory.expected an exact u8 integer, found Float(4.0)","input #5 setField refused: dispatch-failed (user window=norm-en1997-proper |
| en1997 | console (integers) | FAIL | 12 | ["input #4 hostEvent refused: dispatch-failed (user window=norm-en1997-soil-profile) — norm.editor.edit-unresolved: newGeotechnicalCategory.expected an exact u8 integer, found Float(3.0)"] |
| en1997 | console (overtaken) | FAIL | 22 | ["input #3 setField refused: dispatch-failed (user window=norm-en1997-soil-profile) — norm.editor.edit-unresolved: newGeotechnicalCategory.expected an exact u8 integer, found Float(6.0)","input #5 setField refused: dispatch-failed (user window=norm-en1997-soil |
| en1997 | english | pass | 10 | no foreign chrome words |
| en1997 | files | pass | 35 | 2 commands |
| en1997 | german | pass | 9 | no foreign chrome words |
| en1997 | heights | pass | 22 | 600 900 1200 1600 2400 |
| en1997 | history | FAIL | 20 | history lists 0 edits of 3 |
| en1997 | integers | FAIL | 12 | [{"norm":"en1997","field":"field.geotechnicalCategory","before":"2","typed":"3","shown":"3","refused":true,"passed":false,"faults":["input #4 hostEvent refused: dispatch-failed (user window=norm-en1997-soil-profile) — norm.editor.edit-unresolved: newGeotechnic |
| en1997 | mobile | pass | 9 | page width 390, windows 1  |
| en1997 | overtaken | FAIL | 22 | [{"norm":"en1997","field":"norm-en1997-soil-profile/norm.en1997.play.soil-profile.field.geotechnicalCategory","held":"2","typed":"6","afterUndo":"6","next":"4","nextApplied":false,"lost":false,"passed":false,"faults":["input #3 setField refused: dispatch-faile |
| en1997 | settle | pass | 34 | [] |
| en1997 | themes | pass | 22 | light rgb(247, 243, 227) dark rgb(0, 17, 23) |
| en1997 | unsafe en1997.6.5.bearing.footing-F1.lc-bsP | check | 69 | old 0.201 / expected 0.331 / shown - changed ✗ Slope slope-S1 — 10 checks · u 232 %✓0 ⚠9 ✗1 ∅0 ¦ ✗ 232 % Overall stability (Bishop slices / GEO-3), worst slip circle of the search Slope slope-S1 · EN 1997-1 11 §11.5 · 0.432 / 1.000 ¦ Status✗ Fail ¦ Explanation |
| en1997 | unsafe en1997.6.5.bearing.footing-F1.lc-bsP | check | 69 | old 0.174 / expected 1.129, fail / shown - changed ✓ — ············ Settlement from groundwater drawdown – Settlement from drawdownEmbedded wall ewall-E1 · EN 1997-1 10 §10 · 6.2 mm / 0.000 ¦ ⚠ Layer layer-sand — 4 checks · u 80 %✓1 ⚠3 ✗0 ∅0 ¦ ? 80 % φ′ vs CPT |
| en1997 | unsafe en1997.rw-12.embedment.ewall-E1; en1997.hyd-03.heave_prism.ewall-E1 | check | 69 | old 0.800; 0.199 / expected 0.854; 0.219 / shown - changed nothing |
| en1997 | viewer names | FAIL | 18 | ["geotechnicalCategory","groundwaterLevel","investigationDepth","c_u","soilType","depthTop","depthBottom","gammaPrime","phiPrimeDeg","cohesionEffective","cohesionUndrained","k_h"] |
| en1998 | catalogue | n/a | 10 | no catalogue choice on an element reached |
| en1998 | english | pass | 9 | no foreign chrome words |
| en1998 | files | pass | 37 | 2 commands |
| en1998 | german | pass | 9 | no foreign chrome words |
| en1998 | heights | pass | 22 | 600 900 1200 1600 2400 |
| en1998 | history | n/a | 9 | no number field in the opening view |
| en1998 | mobile | pass | 9 | page width 390, windows 1  |
| en1998 | overtaken | n/a | 10 | no number field reached |
| en1998 | settle | pass | 34 | [] |
| en1998 | themes | pass | 19 | light rgb(247, 243, 227) dark rgb(0, 17, 23) |
| en1998 | unsafe en1998.1.bldg-office.storey.s1.planRegularity | check | 71 | old pass / expected open (unverifiedBasis), asks for wall positions / shown - changed nothing |
| en1998 | unsafe en1998.1.bldg-office.sys-x.member.col-c1.steel.class | check | 71 | old pass, utilisation 0 / expected fail, names the field / shown - changed ⚠ Office RC frame — 75 checks · u 100 %✓14 ⚠46 ✗0 ∅15 ¦ ✓ 0.0 % Steel section class vs qcol-c1 · EN 1998-1 1 §6.5 · 0.000 / 1.000 |
| en1998 | unsafe en1998.1.bldg-office.t1Given | check | 71 | old accepted; S_d too small (value for this document not stated) / expected fail, missing C_t / shown - changed ✗ Office RC frame — 77 checks · u 145 %✓12 ⚠48 ✗4 ∅13 ¦ ✗ 145 % Storey shear V_i ≤ V_Rd,i s1 · EN 1998-1 1 §4.3.3.2.3 · 580.125 kN / 400.000 kN ¦ St |
| en1998 | viewer names | FAIL | 18 | ["a_g","m_eff","e_ai","a_vg"] |
| en1998 | zeros | pass | 19 | [{"norm":"en1998","field":"site.aGr","shown":"0.8","followed":true,"refused":false,"lost":false,"passed":true,"faults":[]}] |
| en1999 | catalogue | pass | 18 | 1 ok |
| en1999 | console (overtaken) | FAIL | 26 | ["interaction selection lost reason=validate-state-pruned dispatched=norm.en1999=entity:scope:1:8:sections8:sec-i120 validated=norm.en1999=member:scope:1:8:sections8:sec-i120 readback=norm.en1999=member:scope:1:8:sections8:sec-i120 domains=norm.en1999:149","gu |
| en1999 | console (unsafe) | FAIL | 45 | ["interaction selection lost reason=validate-state-pruned dispatched=norm.en1999=entity:scope:1:8:sections8:sec-i120 validated=norm.en1999=member:scope:1:8:sections8:sec-i120 readback=norm.en1999=member:scope:1:8:sections8:sec-i120 domains=norm.en1999:149"] |
| en1999 | english | pass | 9 | no foreign chrome words |
| en1999 | files | pass | 36 | 2 commands |
| en1999 | german | pass | 9 | no foreign chrome words |
| en1999 | heights | pass | 21 | 600 900 1200 1600 2400 |
| en1999 | history | n/a | 10 | no number field in the opening view |
| en1999 | mobile | pass | 9 | page width 390, windows 1  |
| en1999 | overtaken | FAIL | 26 | [{"norm":"en1999","field":"norm-en1999-properties/norm-inputs.sections[id=sec-i120].height","held":"140","typed":"1400","afterUndo":"1400","next":"150","nextApplied":false,"lost":false,"passed":false,"faults":[]}] |
| en1999 | settle | pass | 33 | [] |
| en1999 | themes | pass | 21 | light rgb(247, 243, 227) dark rgb(0, 17, 23) |
| en1999 | unsafe 6.2.5.m.purlin-1; 6.3.2.ltb.purlin-1; 6.3.3.int.purlin-1; 8.6.weld.support-weld | new | 45 | old 0.399; 0.415; 0.446; 0.253 / expected 0.429; 0.442; 0.506; 0.353 / shown ? 35 % Fatigue damage D = Σ n/N (Palmgren–Miner)Fatigue fat-1 · EN 1999-1-3 §7.1 §7.1 · 0.353 / 1.000 ¦ ? 45 % Pitch p1 ≤ min(14·t, 200 mm)Connection support-weld · EN 1999-1-1 §8.5 § |
| en1999 | unsafe 6.2.5.m.purlin-1; 6.3.3.int.purlin-1 | check | 45 | old bending 0.399; interaction 0.812 / expected 0.663; 1.003 (stated before the later HAZ fixes, may read higher) / shown - changed ⚠ Member purlin-1 — 24 checks · u 82 %✓0 ⚠21 ✗0 ∅3 ¦ ? 82 % Member interaction (6.59/6.60)Member purlin-1 · EN 1999-1-1 §6.3.3 § |
| en1999 | unsafe purlin-1 resistance rows | check | 45 | old strength of 25 mm used (value not stated) / expected no strength, row fails / shown - changed ⚠ Member purlin-1 — 24 checks · u 38 %✓0 ⚠21 ✗0 ∅3 ¦ ? 38 % SLS deflection (characteristic)Member purlin-1 · EN 1999-1-1 §7.2 §7.2 · 9.5 mm / 25.0 mm ¦ ? 22 % Com |
| iso16757 | catalogue | n/a | 8 | no catalogue choice on an element reached |
| iso16757 | console (files) | FAIL | 95 | ["[actor] original-turn.semantic InvariantViolated: box session requires its original source and recipient","undeclared refusal actor.poll.failed: original-turn.native-return-refused: semantic: InvariantViolated: box session requires its original source and re |
| iso16757 | english | pass | 6 | no foreign chrome words |
| iso16757 | files | FAIL | 95 | [{"norm":"iso16757","command":"Download STEP geometry","file":null,"type":null,"size":0,"head":"","alive":false,"edited":"0.1 -> 0.137","bad":["undeclared refusal actor.poll.failed: original-turn.native-return-refused: semantic: InvariantViolated: box session  |
| iso16757 | german | pass | 6 | no foreign chrome words |
| iso16757 | heights | pass | 17 | 600 900 1200 1600 2400 |
| iso16757 | history | n/a | 6 | no number field in the opening view |
| iso16757 | mobile | pass | 6 | page width 390, windows 1  |
| iso16757 | overtaken | n/a | 7 | no number field reached |
| iso16757 | selection kept | pass | 12 | {"before":["sheet: Product: CV-50product-cv · 1 variant"],"after":["sheet: Product: CV-50product-cv · 1 variant"]} |
| iso16757 | settle | pass | 24 | [] |
| iso16757 | themes | pass | 15 | light rgb(247, 243, 227) dark rgb(0, 17, 23) |
| iso16757 | unsafe iso16757.1.4.2.selection.empty | check | 14 | old product selected / expected not selected / shown selection.constraints[id=constraint-dn].operator: field not found; variants[id=variant-50].propertyValues[prop-dn].value: field not found changed nothing |
| iso16757 | unsafe iso16757.1.5.3.max.series:series-cv.prop-dn | check | 14 | old no row / expected fail (400 > 300) / shown by hand: new entry catalogue.productSeries[id=series-cv].sharedPropertyValues.prop-dn=400 changed nothing |
| iso16757 | unsafe iso16757.2.5.3.1.overall.geom-valve-50 | check | 14 | old pass / expected fail (0.25 m > 0.2 m) / shown by hand: add space overall to geom-valve-50, x 0 to 0.2 m, y and z enclosing the body (one new entity); …variants[id=variant-50].propertyValues[prop-width].value=250 changed nothing |
| vdi3805 | catalogue | n/a | 7 | no catalogue choice on an element reached |
| vdi3805 | console (catalogue) | FAIL | 7 | ["retained surface render fault, scoped to that surface: 1:norm-vdi3805-attributes [reconciler g27]: Credits { usage: SurfaceReconcileUsage { nodes: 129, items: 2319, bytes: 4536284 }, limits: SurfaceReconcileLimits { max_nodes: 128, max_items: 4097, max_bytes |
| vdi3805 | console (files) | FAIL | 20 | ["retained surface render fault, scoped to that surface: 1:norm-vdi3805-attributes [reconciler g27]: Credits { usage: SurfaceReconcileUsage { nodes: 129, items: 2319, bytes: 4536284 }, limits: SurfaceReconcileLimits { max_nodes: 128, max_items: 4097, max_bytes |
| vdi3805 | console (heights) | FAIL | 21 | ["retained surface render fault, scoped to that surface: 1:norm-vdi3805-attributes [reconciler g37]: Credits { usage: SurfaceReconcileUsage { nodes: 129, items: 2319, bytes: 4536284 }, limits: SurfaceReconcileLimits { max_nodes: 128, max_items: 4097, max_bytes |
| vdi3805 | console (overtaken) | FAIL | 9 | ["retained surface render fault, scoped to that surface: 1:norm-vdi3805-attributes [reconciler g27]: Credits { usage: SurfaceReconcileUsage { nodes: 129, items: 2319, bytes: 4536284 }, limits: SurfaceReconcileLimits { max_nodes: 128, max_items: 4097, max_bytes |
| vdi3805 | console (selection kept) | FAIL | 20 | ["input #4 setField refused: dispatch-failed (user window=norm-vdi3805-attributes) — norm.editor.edit-unresolved: configuration.attributes.dn.expected an exact u16 integer, found Float(100.0)"] |
| vdi3805 | console (settle) | FAIL | 22 | ["retained surface render fault, scoped to that surface: 1:norm-vdi3805-attributes [reconciler g27]: Credits { usage: SurfaceReconcileUsage { nodes: 129, items: 2319, bytes: 4536284 }, limits: SurfaceReconcileLimits { max_nodes: 128, max_items: 4097, max_bytes |
| vdi3805 | console (unsafe) | FAIL | 36 | ["retained surface render fault, scoped to that surface: 1:norm-vdi3805-attributes [reconciler g27]: Credits { usage: SurfaceReconcileUsage { nodes: 129, items: 2319, bytes: 4536284 }, limits: SurfaceReconcileLimits { max_nodes: 128, max_items: 4097, max_bytes |
| vdi3805 | english | pass | 9 | no foreign chrome words |
| vdi3805 | files | pass | 20 | 2 commands |
| vdi3805 | german | pass | 9 | no foreign chrome words |
| vdi3805 | heights | FAIL | 21 | ["1600px: could not be drawn.Credits { usage: SurfaceReconcileUsage { nodes: 129, items: 2319, bytes: 4536284 }, limits: SurfaceReconcileLimits { ma","2400px: could not be drawn.Credits { usage: SurfaceReconcileUsage { nodes: 129, items: 2319, bytes: 4536284 } |
| vdi3805 | history | n/a | 9 | no number field in the opening view |
| vdi3805 | mobile | pass | 8 | page width 390, windows 1  |
| vdi3805 | overtaken | n/a | 9 | no number field reached |
| vdi3805 | selection kept | pass | 20 | {"before":["attributes: Variant: ACT-01Actuator"],"after":["attributes: Variant: ACT-01Actuator"]} |
| vdi3805 | settle | pass | 22 | [] |
| vdi3805 | themes | pass | 18 | light rgb(247, 243, 227) dark rgb(0, 17, 23) |
| vdi3805 | unsafe vdi3805.1.accessories.VLV-50-001 | check | 36 | old pass, 1.0 / expected fail, 2.0 / shown products[id=VLV-50-001].accessories[0].accessoryId: field not found changed nothing |
| vdi3805 | unsafe vdi3805.1.identity.VLV-50-001 | check | 36 | old pass, 1.0 / expected fail, 1.2 / shown products[id=VLV-50-001].records[family=100].fields[4]: field not found changed nothing |
| vdi3805 | unsafe vdi3805.2.curve.units.VLV-50-001.curve-kvs | check | 36 | old open, 1.0 / expected fail, 1.2 / shown curves[id=curve-kvs].yUnit.siFactor: field not found changed nothing |
