# EN 1991: characteristic values against design limits (2026-12-22)

**Counts:** 24 groups of places read, 5 of them with a resistance or an allowed value. Characteristic value against a design resistance: **0**. Value factored twice: **0**. Other faults found on the way and fixed: **2** (tie force, elastic share of the impact deformation). Status changed: 1 check in the examples (`tie-internal`, `unverifiedBasis` to `fail` at 80 kN).

Not compiled yet: Rust edits wait for the coordinator's call. Python: check-outcome rows 236 of 236 agree with the oracle.

EN 1991 supplies actions. Nearly every check asks whether an *assumed* action covers the *required* one, both on the same level. Only the places marked R compare with a resistance.

## Places read

Paths are below `🧬️schema/💡️inferences`; the oracle is `🔮️oracles/🚦️check-outcome` (C), `🌪️hazard-families` (H) or `⚖️compliance` (K).

| Place | Checks | Level on both sides | Oracle |
|---|---|---|---|
| `🦀️.rs:276-315` | imposed, floor-force, concentrated, partitions, self-weight | characteristic | C |
| `🦀️.rs:334`, `540` | snow, wind | characteristic | C |
| `🦀️.rs:360-428` | gas-temperature, h-net, fire-load | fire design values, q_f,d with its δ factors on both sides | C |
| `🦀️.rs:442` | thermal | characteristic ΔT | C |
| `🛤️bridge-effects-checks:65` | thermal combination | reports γ_Q ΔT, γ_Q ψ_0 ΔT, ψ_1 ΔT, ψ_2 ΔT from `ActionFactors`; no limit, factors cited | C |
| `🦀️.rs:472`, `478` | impact, explosion | accidental A_d, no γ | C, H |
| `🌪️wave3-checks:191`, `229` | impact-force, gas-explosion | accidental A_d | C, H |
| `🦀️.rs:572-675`, `🧱️collection-checks:50` | LM1 to LM4, footway, lanes, group.selected | characteristic; the group uses its own reduced footway load | C, H |
| `🛤️bridge-effects-checks:14`, `35` | braking, centrifugal | characteristic, bounds of 4.4.1 | C |
| `🚂rail-silo:89` | rail-group-* | characteristic with the entered group factor; ψ values reported only, cited | C |
| `🚂rail-silo:128`, `160` | derailment line load, service vehicle | accidental; characteristic | C |
| `🧷️wave3-rows:29`, `66`, `136` | fatigue models, support collision, snow guard | fatigue load; accidental; characteristic | C |
| `🦀️.rs:715-776`, `🏭️crane-silo-checks:60`, `87` | crane forces, silo pressures, hoist test loads | characteristic with dynamic factor φ | C, H |
| `🚁hazard-checks:96`, `120`, `138` | stage-combination, falling-load, execution-imperfection | characteristic; energy balance; statics of the entered N | C |
| `🌪️wave3-checks:67`, `101` | special vehicle, bridge wind | characteristic; bearing reaction reported only | H |
| `🌪️wave3-checks:141`, `272` | dynamic element, thermal section | factors, velocities and ΔT ranges, no load | C, H |
| `🧱️collection-checks:79`, `117`, `171` | construction stages, roof surfaces, snow drift | characteristic loads and coefficients | C, H |
| `🚁hazard-checks:59`, `🚂rail-silo:69` | helicopter landing, dust explosion vent area | accidental | C |
| `🛤️bridge-effects-checks:89`, `🏭️crane-silo-checks:12`, `164` | footbridge, crane runway, rotating machine | reported values only, no limit | C |
| R `🚁hazard-checks:73`, catalogue E17.06 | tie-force | accidental: g_k + ψ q_k without γ, against the tie resistance | C, K |
| R `🚁hazard-checks:158` | derailment-force | the force is entered as a design value F_dx and not factored again | C |
| R catalogue E2.21 `steel_bridge` | rail fatigue | γ_Ff λ Φ₂ Δσ_71 against Δσ_C/γ_Mf; the input is labelled "without α or Φ₂", so nothing counts twice | K |
| R catalogue E17.08 | impact deformation | accidental energy balance against y_allowed | K (y_max was missing) |
| R catalogue E12.05, E12.07 | equivalent fire time, η_fi | design time against R; (G + ψQ)/(γ_G G + γ_Q Q), no limit | K |

Three points for the user of the inputs, no fault in the code:
- `execution-imperfection` returns H on the level of the entered N. The label does not say which level is meant.
- E12.07 reads γ_G and γ_Q from the registry but cites nothing. It has no limit, so its status is not affected.
- The remedy of `group.selected` for gr1a proposes the full footway load of 5 kN/m² although 3 kN/m² would be enough. Safe side.

## Fault 1: the 75 kN of the horizontal ties was a cap, it is a minimum

The code took min(T, 75 kN), the oracle did the same, and the registry said "the reading must be confirmed". The spec has it as an open question too (line 720, "lesser of"). Two secondary sources that cite EN 1991-1-7 A.5 give 75 kN as the minimum: [Steel Buildings in Europe, MSB04](https://infoacier.be/images/Steel-Buildings-in-Europe/MSB04/59) and [IDEA StatiCa](https://www.ideastatica.com/support-center/support-center-knowledge-base/horizontal-tying). The print is not at hand, so the entry stays `unverified`.

Example: g_k = 5 kN/m², q_k = 3 kN/m², ψ = 0.3, s = 5 m, L = 6 m.
- Load: 5 + 0.3 · 3 = 5.9 kN/m²; 5.9 · 5 · 6 = 177 kN.
- Internal: 0.8 · 177 = 141.6 kN, greater than 75, so 141.6 kN. Against 80 kN: 1.77, fail. Old: 75/80 = 0.9375, no fail.
- Peripheral: 0.4 · 177 = 70.8 kN, less than 75, so 75 kN. Against 80 kN: 0.9375. Old: 0.885.

Changed: check, catalogue E17.06 (`T_p_cap`, `T_i_cap` are now `T_p_req`, `T_i_req`), diagram, spec trace, texts, both oracles, tests. The registry entry `1-7.tie-cap` is replaced by `1-7.tie-min` in `en1991-registry-tables.py`. The entry is in the registry.

New row `fail-v31-1` (`stages-en`, 1.77): the old code passes it. Row `fail-v30-20`: 3.54 to 3.75 (75/20).

Examples changed by hand, because their tie was too weak: `tie-internal` of the showcase 80 to 160 kN (141.6/160 = 0.885, subject, JSON and DSL text) and `provided_tie` of the E17.06 demo 80 to 160 kN (0.8 · 6.5 · 30 = 156 kN). In `compliance-report`, `tie-i` has 150 instead of 80 kN so that it still tests a tie that holds. The packed showcase asset must be regenerated in the Rust run.

## Fault 2: the impact deformation ignored the entered stiffness

E17.08 showed F_el with the entered k, but computed y_max with the vehicle default of 300 kN/m. With a softer k the result was too small, on the unsafe side.

m = 1500 kg, v = 15 m/s, k = 100 kN/m, F_pl = 1000 kN, y_el = 0.1 m:
- E = 0.5 · 1500 · 15² = 168 750 J; F_el = 15 · √(100 000 · 1500) = 183 712 N.
- y_max = (168 750 − 0.5 · 183 712 · 0.1)/1 000 000 + 0.1 = 0.25956 m.
- Old, with F = 318 198 N: 0.25284 m. For y_allowed = 0.255 m the old code passes, the right one fails (1.018).

The oracle had no y_max; it has one now, with a catalogue row and a Rust test.

## Uncertain values: "source not yet found" or "no norm value exists"

Assigned from the spec text and general knowledge of the standard, not from the print. "Not found" means the standard should contain a value or rule.

| Value | Category | Reason |
|---|---|---|
| Construction loads: machinery, concreting 3.0; scaffolding, formwork 1.0 | source not yet found | EN 1991-1-6 treats these loads (4.11); our single values per activity are not confirmed |
| Personnel 1.0, storage 0.2 | source not yet found | in the spec (E16.02), print missing |
| Densities natural stone, plaster, hardwood | source not yet found | Annex A has tables for such materials |
| Density soil fill 20 | source not yet found | probably a geotechnical value, origin unknown |
| Asphalt 23 against 24 in the spec | source not yet found | contradiction, print decides |
| One density where Annex A gives a range | own assumption | the standard gives the range, the choice within it is ours |
| EN C3 q_k = 4.0 | own assumption | value chosen within the range 3.0 to 5.0 |
| DE A2 Q_k = 1.0 | no norm value exists, to be confirmed | the spec shows a dash in Table 6.1DE |
| Footway 5 kN/m² | source not yet found | value known, clause uncertain |
| LM3 in DE | source not yet found | depends on the NA |
| Silo a_μ 1.15, a_K 1.2 | own assumption | Annex E gives factors per bulk solid; one value for all is our simplification |
| Ties, minimum 75 kN | source not yet found | two secondary sources, print missing |
| Blast fit (Mills) | no norm value exists | from the literature; no clause of EN 1991-1-7 known |
