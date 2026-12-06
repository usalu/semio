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
- Oracle self-check: PASS (`uv run --frozen --all-groups python <oracle> --self-check`, pinned `sectionproperties`/`Pynite`/`scipy`); `crippling` residual 2.2e-16 against the hand literal 17727.4816 N.
- Rust formula, standalone `rustc` (ticket `🗑️generated/crippling.rs`, E = 70e9 as `na_de::E_PA`, same inputs as the unit test): 17727.481568 N, within 1e-3 of the literal: PASS. This checks the formula text only, not the workspace test.
- `.feature` `check-outcome-en1999-1` (`repo test-file`): run 1 and run 3 each FAILED on the 900 s running budget during a cold cargo build of the Rust subject, with no assertion output; the `--remote-only` run was refused (`no-idle-machine`). Infrastructure failures, not test failures. No verdict on the scenario itself.
- Rust unit test `web_crippling_resistance_matches_the_hand_computed_formula_of_6_1_7` (`repo test-file` on the compliance `🦀️.rs`): run 3 failed after 3057 s with exit 137 (SIGKILL under memory pressure, ~1580 s of that waiting for the scheduler). Relaunched natively (`🗑️generated/rust4.txt`); it was still queued with no output at report time. No verdict.
- Not changed: no registry values were invented, so the `.feature` row still compares the `unverifiedBasis`/0 outcome until a reviewer fills the registry.
