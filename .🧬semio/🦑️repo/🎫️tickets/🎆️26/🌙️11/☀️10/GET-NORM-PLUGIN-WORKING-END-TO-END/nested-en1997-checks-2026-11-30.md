# EN 1997 checks: oracle-wiring and catalogue test fixes (2026-11-30)

Result: `semio-s-artifact-norm-en1997-checks-oracle-wiring` 3 passed, `semio-s-artifact-norm-en1997-checks-catalogue` 4 passed, 0 failed.

## Compile errors
1. oracle-wiring E0308: `ADAPTERS` held 20 adapters, declared 19. The 20 adapters match the 20 distinct checks in the `🔮️oracle-cases` fixtures, so the array length is now 20.
2. catalogue E0433: `DesignCase` is imported at the top of the demo-document test; the path `design_case::DesignCase` is now plain `DesignCase`.

## Runtime failures (root causes)
- Oracle gaps: adapters now also output `delta_e` (from SLS-02 s_c), `R_group` (PILE-06 eta * m * n * R_c), `R_a_h` (R_a cos theta) and `utilisation` (A_d / R_a). The `bsA` situation is not unity for anchors (R1 gamma_a = 1.1), so utilisation uses the characteristic R_a.
- Embedded wall, cantilever-friction: RW-07 uses the curved (log-spiral) passive coefficient `kp_curved`, the oracle uses planar Coulomb. Documented as two `KnownDifference` entries (K_ph, t); the oracle is unchanged.
- Geotechnics pile-dynamic da1c2: production correctly uses R4 for pile resistances in DA1 combination 2 (gamma_t 1.3). The oracle script mapped da1c2 to R1; fixed in `🔮️oracles/🌍️geotechnics/🐍️.py` and the three blessed values (gamma_t, r_c_d, compression) updated by arithmetic (no numpy here to re-bless). They equal our values exactly.
- Demo document: input vocabulary lacked scopes (GI-17 sigma/tau/p/q series and a `kind` choice, PILE-10 `rm`, HYD-02 `k`), so those demo cases reported unknown inputs. Scopes added, plus a GI-17 `kind` (shear, triaxial) choice. The committed demo fixture lacked SLOPE-06, SLS-05 and PILE-12; added, and GI-17 kind set to shear.
- The fixture is include_str'd into the catalogue crate whose cfg(test) closure is limited to 262144 bytes; the new rows exceeded it, so the fixture is now one case per line (53 KB to 31 KB).

## Files
- checks/🧪️tests/🎯️oracle-wiring/🦀️.rs
- checks/📇️catalogue/🧪️tests/📚️demo-document/🦀️.rs
- checks/📇️catalogue/📚️inputs/🦀️.rs
- 🔮️oracles/🌍️geotechnics/🐍️.py
- 🧪️tests/🧫️fixtures/🌍️geotechnics/🔣️.json
- 🧪️tests/🧫️fixtures/📇️catalogue/📚️demo-document/🔣️.json
