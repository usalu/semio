# EN 1999 web crippling (2026-12-04)

## Finding
- The stub at oracle `check-outcome/🐍️.py` (`crippling_rows`) is **EN 1999-1-4 §6.1.7** (cold-formed sheeting web crippling, `en1999.1-4.web-crippling.<load>`), not the EN 1999-1-1 transverse-force rule.
- That rule is `R_w,Rd = alpha t^2 sqrt(f_o E) (1 - c_r sqrt(r/t)) (c_a + sqrt(c_l s_s/t)) (c_phi + (phi/90)^2) / gamma_M1`; there is no l_y/k_F/chi_F there.
- The l_y / k_F / F_cr / chi_F rule the task describes is EN 1999-1-1 **§6.7.5** (`en1999.6.7.5.web.<load>`). Rust (`thin-wall::transverse_load_resistance`, `entity-checks::member_patch`) and the oracle (via `⚖️compliance/🐍️.py`) already implement it; nothing to add.
- Rust already computes the sheet crippling check (`thin-wall::web_crippling_resistance`, `entity-checks::sheet_patch`): with all ten registry rows `ndp.en1999.web-crippling.{end,interior}.{alpha,c-r,c-a,c-l,c-phi}` set it yields utilisation |F_Ed|/R_w,Rd with remedies; while any is null it emits `unverifiedBasis` (utilisation 0).
- The ten coefficient values are deliberately `null` in the registry (`ndp/🔣️.json`, "until a reviewer enters them"); I did not invent them, so no schema or registry change was made and no feature row with a numeric resistance is possible yet.

## Changes
- Oracle `🔮️oracles/🚦️check-outcome/🐍️.py`: `crippling_resistance` (independent formula) and `crippling_rows` now evaluate the resistance when the registry has all five coefficients (utilisation, status by the shared limit rule); the NotImplementedError is gone. Null coefficients keep the `unverifiedBasis`/0 row, matching Rust and the existing feature row `pass-v30-4`. `self_check` gained a fixed-value check (synthetic coefficients, hand value 17727.4816 N).
- Rust test `🧬️schema/🧪️tests/⚖️compliance/🧵️weld-runs-and-outlines/🦀️.rs`: `web_crippling_resistance_matches_the_hand_computed_formula_of_6_1_7`, same synthetic inputs and literal.
- Once a reviewer fills the registry, the existing `.feature` row (`en1999.1-4.web-crippling.patch-sheet`) will compare Rust vs Python numerically; update its expected status/utilisation then.

## Verdicts
- Static: oracle edit parsed (python3 imports fine); `--self-check` could not run here (`sectionproperties` not installed natively).
- `repo test-file` on `check-outcome-en1999-1/🥒️.feature` and the Rust test: not finished at report time (cargo build of the Rust subject still running on a loaded host, >7 min; log in `🗑️generated/feature.txt`, may still be writing). Not verified green.
