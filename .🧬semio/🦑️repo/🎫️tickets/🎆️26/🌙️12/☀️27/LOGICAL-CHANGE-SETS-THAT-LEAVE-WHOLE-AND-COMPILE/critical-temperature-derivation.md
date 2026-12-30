# Why the critical temperature test expects 1.27864 (EN 1993-1-2)

Case C93-13: E_fi,d = 200 kN, R_fi,d,0 = 600 kN, k_sh = 1, A_m/V = 200 1/m, 30 min ISO 834, ε_m = 0.7, ε_f = 1. Calculated apart from the program (own short script, 29 December).

1. Degree of utilisation: μ₀ = 200 / 600 = 0.333333.
2. Critical temperature (4.22): θ_cr = 39.19 · ln(1 / (0.9674 · μ₀^3.833) − 1) + 482 = **647.7608 °C**.
3. Steel temperature (4.25), from 20 °C, α_c = 25 W/m²K, ρ = 7850 kg/m³, c_a by 3.4.1.2, steps of 5 s, gas temperature at the start of the step: θ_a(30 min) = **828.2548 °C**. With steps of 0.1 s: 828.17 °C, so the step size hardly matters.
4. Ratio: 828.2548 / 647.7608 = **1.27864**. In kelvin it would be 1101.4048 / 920.9108 = 1.19600, the old expectation.

**Why °C:** the reason stands at `celsius_ratio` in norm's `quantities-clauses-and-text`: a ratio of kelvin values draws every result towards 1. The standard asks only for θ_a ≤ θ_cr; that verdict (not fulfilled) is the same in both units. The ratio is a figure of the report, not of the standard.

The old expectation came from g1-m14 (24 December), the change to °C from g1-m08. The test had not been changed with it.
