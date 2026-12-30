# EN 1998: storey shear with torsion factor, by hand

Outcome row `pass-06`: `en1998.1.bldg-office.sys-x.storeyForces.s2` of `seismic-rich-pass`. Worked out from the document and the formulas, without calling the program or the oracle. Clause texts and table values are from memory and the repository's registry, not compared with the print.

**Input.** Plan 24 m × 16 m, four storeys of 3.5 m, importance class III, S_aP,R = 1.5 m/s², ground B-R, concrete frame DCH with q = 4.5 · 1.3 = 5.85.

1. **Ground motion.** a_gR = 1.5 / 2.5 = 0.6 m/s²; γ_I = 1.2, so a_g = 0.72 m/s². S = 1.25, T_C = 0.25 s, T_D = 2.0 s.
2. **Seismic weights** G + φ ψ₂ Q with ψ₂ = 0.3, φ = 0.8 (roof 1.0): 2,746,800, 2,648,700, 2,550,600 and 2,354,400 N; sum 10,300,500 N.
3. **Period** (Rayleigh). The weights as horizontal loads give the shears 10,300,500, 7,553,700, 4,905,000, 2,354,400 N. Divided by the stiffnesses 180, 170, 160, 150 MN/m and added up: u = 0.057225, 0.101659, 0.132315, 0.148011 m. T₁ = 2π √(ΣW u² / (g ΣW u)) = 0.6926 s.
4. **Design spectrum.** T_C < T₁ < T_D: 0.72 · 1.25 · 2.5 / 5.85 · 0.25 / 0.6926 = 0.1388 m/s², below the lower bound 0.2 · 0.72 = **0.144 m/s²**, which governs.
5. **Base shear.** T₁ > 2 T_C, so λ = 1.0. F_b = 0.144 · 10,300,500 / 9.81 = 151,200 N.
6. **Shear of storey s2.** F₁ = F_b · W₁z₁ / ΣWz = 151,200 · 9,613,800 / 87,897,600 = 16,537.5 N. V₂ = 134,662.5 N.
7. **Second order.** P = 7,748,674 N, d_r = 0.009 m, h = 3.5 m: θ = P d_r / (V₂ h) = 0.14796, between 0.1 and 0.2, factor 1 / (1 − θ) = 1.17366. V₂ = 158,048 N.
8. **Torsion** (4.3.3.2.4(1)). Action in x, so L_e = 16 m across it. Centres of mass and stiffness both at y = 8 m, e₀ = 0, edge element x = 8 m: δ = 1 + 0.6 · 8 / 16 = **1.30**. The accidental eccentricity is inside the 0.6.
9. **Result.** V₂ = 1.30 · 158,048 = **205,462 N**. Over V_Rd = 1,000,000 N: **0.205462**.

The oracle gives 0.205462196, the same. The old row, 0.158047843, is step 7 without δ.

## With `en1998-rules.patch`: factor 1.2 for this plan

The centre of mass is at x = 13 m, the centre of stiffness at x = 12 m, so the plan is not symmetric and takes 1.2. Steps 1 to 7 stay.

8. **Torsion.** Across the action in x the offset is 0: δ = 1 + 1.2 · 8 / 16 = **1.60**.
9. **Result.** V₂ = 1.60 · 158,048 = **252,877 N**, over V_Rd **0.252877**. The oracle gives 0.252876549, the same.
