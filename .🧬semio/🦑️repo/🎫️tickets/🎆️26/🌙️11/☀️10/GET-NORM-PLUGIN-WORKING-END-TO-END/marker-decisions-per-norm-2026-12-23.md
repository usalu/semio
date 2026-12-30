# 🚩️ Inputs still to decide for the `.needed()` marker, per norm (23 December)

121 open decisions, to hand out after the first runs. Extracted from `build-pause-order-2026-12-22.md`, where the rules for deciding stand (`Marking the inputs`): 0 without meaning gets `.needed()`; a real value is ticked off with "0 is valid"; "none" is said in the label in both languages; a norm that already handles the 0 gets no marker.

## DIN 4108: 14 to decide

- [ ] `test_volume` Heated or cooled air volume (G26-01,G26-03,G26-04)
- [ ] `test_volume` Heated or cooled air volume (G26-02)
- [ ] `test_pressurisation` Measured airflow at +50 Pa
- [ ] `test_depressurisation` Measured airflow at −50 Pa
- [ ] `test_area` Envelope area of the tested subject (G26-02,G26-03,G26-04)
- [ ] `material_pressure` Measured pressure difference (Pa)
- [ ] `material_flow` Measured sample airflow (m³/h)
- [ ] `material_area` Measured sample area (m²)
- [ ] `mould_day_1` Day 1 above 80% surface humidity
- [ ] `mould_day_2` Day 2 above 80% surface humidity
- [ ] `mould_day_3` Day 3 above 80% surface humidity
- [ ] `mould_day_4` Day 4 above 80% surface humidity
- [ ] `mould_day_5` Day 5 above 80% surface humidity
- [ ] `joist_roof_absorptance` Short-wave absorptance of the waterproofing, from 0 to 1

## EN 1991: 10 to decide

- [ ] `p` Annual probability p
- [ ] `p_d_h` Probability of damage per hazard (E17.07)
- [ ] `p_h` Probability of the hazard (E17.07)
- [ ] `rail_fatigue_speed` Maximum permitted vehicle speed (E2.21.1)
- [ ] `rail_hslm_b_span` Span for Figure 6.14 (E2.22.1)
- [ ] `rail_aero_enclosed_length` Length of the track enclosure (E2.18.4)
- [ ] `bb_use_chi` Occupancy combustion efficiency χ for BB.1 (E12.03)
- [ ] `bb_occupant_failure` Occupant fire response failure probability p_2,1 (E12.03.1)
- [ ] `bb_brigade_project` Fire brigade failure p_2,2 for project-specific response (E12.03.1)
- [ ] `bb_project_failure` Independently substantiated annual target failure probability p_f (E12.03.1)

The label says what 0 means, need no marker: `alarm`, `heat_detection`, `offsite_brigade`, `onsite_brigade`, `safe_access`, `smoke_detection`, `sprinkler`, `terrain`, `water_supplies`, `coast`.

## EN 1992: 1 to decide

- [ ] `rho1` Share ρ_1 of lapped bars within 0.65 l_0

Yes/no inputs, 0 = no, need no marker: `air_entrained`, `approval`, `at_laps`, `beta_computed`, `box`, `brittle_partitions`, `circular`, `cracked`, `decompression`, `dense_reinforcement`, `direct_support`, `fatigue`, `full_discontinuity`, `grout`, `imposed_only`, `inclined`, `isolated`, `narrowing`, `nonlinear_creep_proven`, `precast`, `prestressed`, `prestressed_bonded`, `pure_tension`, `restraint`, `slab`, `special`, `splitting_reinforcement`, `tension_flange`, `thin_early_age`, `transient`, `welded`.

The label says what 0 means, need no marker: `tension_share`, `class`.

## EN 1993: 78 to decide

- [ ] `beta_b` Reduction factor βB (interlock shear transfer)
- [ ] `a_web` Web area ratio a = (A − 2 b tf)/A ≤ 0.5
- [ ] `m_f_rd` Flange moment resistance Mf,Rd
- [ ] `k_b` Bedding coefficient kb
- [ ] `hot_spot_angle` Weld toe angle for details 3 to 7 (C93-16)
- [ ] `lattice_beta` Joint width parameter β (C93-17)
- [ ] `lattice_gamma` Chord slenderness parameter γ (C93-17)
- [ ] `lattice_tau` Wall thickness ratio τ (C93-17)
- [ ] `lattice_angle` Brace angle θ (C93-17)
- [ ] `node_t0` Chord wall t₀ (C93-25)
- [ ] `node_ti` Brace wall tᵢ (C93-25)
- [ ] `node_chord_width` Chord width b₀ or diameter d₀ (C93-25)
- [ ] `node_chord_height` Rectangular chord depth h₀ (C93-25)
- [ ] `node_brace_width` Brace width bᵢ or diameter dᵢ (C93-25)
- [ ] `node_angle` Diagonal angle θ (C93-25)
- [ ] `node_gap` Gap g (C93-25)
- [ ] `node_overlap` Overlap ratio q/p (C93-25)
- [ ] `node_beta` Pinned model parameter β (C93-25)
- [ ] `node_gamma` Pinned model parameter γ (C93-25)
- [ ] `deck_open_thickness` Plate thickness (C93-19)
- [ ] `closed_web_thickness` Cross-girder web thickness (C93-21)
- [ ] `closed_splice_thickness` Splice plate thickness (C93-23)
- [ ] `closed_weld_rib_thickness` Rib wall thickness (C93-24)
- [ ] `closed_weld_throat` Weld throat thickness (C93-24)
- [ ] `closed_weld_gap` Root gap (C93-24)
- [ ] `closed_weld_root_face` Root face (C93-24)
- [ ] `hollow_wall` Wall thickness t (C93-26)
- [ ] `hollow_diameter` Tube diameter for detail 1 (C93-26)
- [ ] `hollow_slot_angle` Slot detail angle α (C93-26)
- [ ] `hollow_weld_dimension` Weld dimension for the reinforcement ratio (C93-26)
- [ ] `hollow_reinforcement` Weld reinforcement height (C93-26)
- [ ] `hollow_attachment_width` Attachment width along the stress (C93-26)
- [ ] `weld85_length` Dimension ℓ in the detail sketch, or cover length for detail 6 (C93-27)
- [ ] `weld85_plate` Loaded plate thickness t (C93-27)
- [ ] `weld85_cover` Cover-plate thickness tc (C93-27)
- [ ] `weld85_intermediate` Intermediate plate thickness (C93-27)
- [ ] `weld85_misalignment` Load-carrying plate misalignment (C93-27)
- [ ] `weld85_end_distance` Weld end distance from plate end (C93-27)
- [ ] `weld85_reinforcing_length` Reinforcing end-weld length (C93-27)
- [ ] `weld85_slope` Cover-plate end slope rise to run (C93-27)
- [ ] `weld85_penetration` Ring-flange butt-weld penetration fraction (C93-27)
- [ ] `weld85_root` Equivalent transverse weld throat stress range per Clause 5 (C93-27)
- [ ] `weld84_length` Attachment dimension L or ℓ shown for the selected detail (C93-28)
- [ ] `weld84_thickness` Longitudinal attachment thickness (C93-28)
- [ ] `weld84_height` Longitudinal attachment height (C93-28)
- [ ] `weld84_angle` Transition angle α of detail 2 (C93-28)
- [ ] `weld84_radius` Finished transition radius r (C93-28)
- [ ] `weld84_reinforced_length` Length of the full-penetration reinforcement at the gusset end (C93-28)
- [ ] `weld83_thickness` Assessed plate thickness t or thinner plate t1 (C93-29)
- [ ] `weld83_thicker` Thicker plate t2 for detail 17 (C93-29)
- [ ] `weld83_offset` Residual offset e for detail 17 (C93-29)
- [ ] `weld83_slope` Taper slope as rise divided by run (C93-29)
- [ ] `weld83_weld_width` Weld face width b (C93-29)
- [ ] `weld83_reinforcement` Height of weld convexity (C93-29)
- [ ] `weld83_end_distance` Backing weld end clearance (C93-29)
- [ ] `weld83_length` Dimension ℓ at the intersecting flange (C93-29)
- [ ] `weld83_radius` Radius r at the finished intersecting flange (C93-29)
- [ ] `weld82_gap` Gap g between intermittent weld segments (C93-30)
- [ ] `weld82_web_height` Web height h in the intermittent weld detail (C93-30)
- [ ] `weld82_cope_height` Cope-hole height (C93-30)
- [ ] `weld82_attachment_length` Attachment length L for a cope hole above 60 mm (C93-30)
- [ ] `weld82_attachment_thickness` Attachment thickness for a cope hole above 60 mm (C93-30)
- [ ] `weld82_attachment_height` Attachment height for a cope hole above 60 mm (C93-30)
- [ ] `weld82_wall` Hollow-section thickness t at the seam (C93-30)
- [ ] `detail81_diameter` Reference diameter d for bolt or hole detailing (C93-31)
- [ ] `detail81_end_parallel` Edge distance e1 parallel to the load (C93-31)
- [ ] `detail81_edge_transverse` Edge distance e2 transverse to the load (C93-31)
- [ ] `detail81_inertia` Second moment of area I about the bending axis (C93-31)
- [ ] `detail81_thickness` Section thickness t at the assessed depth (C93-31)
- [ ] `thermal_duration` Heating duration (C93-34)
- [ ] `thermal_x` Observation x (C93-34)
- [ ] `thermal_y` Observation y (C93-34)
- [ ] `restrained_rate` Heating rate in K/min (C93-35)
- [ ] `restrained_spring` Axial spring stiffness of the restraint (C93-35)
- [ ] `flux_bar_net` Constant inward design net heat flux (C93-36)
- [ ] `flux_bar_section` Design section factor (C93-36)
- [ ] `flux_bar_duration` Heating duration (C93-36)
- [ ] `flux_bar_spring` Axial spring stiffness of the restraint (C93-36)

Already handled by the norm's own catalogue when entered as 0: `p_plate`, `lambda_1`, `lambda_2`, `lambda_3`, `lambda_4`, `lambda_max`, `phi_2`, `delta_sigma_p`, `delta_sigma`, `delta_tau`, `m_ed`, `f_ed`, `fz_ed`, `v_ed`, `e_fi_d`, `k_sh`, `eps_m`, `eps_f`, `p_int`, `w_line`, `hot_spot_range`, `hot_spot_frequent`, `lattice_range`, `node_equiv_range`, `node_frequent_range`, `runway_range`, `runway_frequent`, `deck_open_range`, `deck_open_frequent_direct`, `deck_cross_direct`, `deck_cross_shear`, `deck_cross_equivalence`, `deck_cross_frequent_shear`, `deck_between_utilization`, `closed_range`, `closed_frequent`, `closed_weld_moment`, `closed_weld_frequent_moment`, `hollow_range`, `hollow_frequent`, `hollow_weld_shear`, `hollow_weld_frequent_shear`, `weld85_range`, `weld85_frequent`, `weld85_root_frequent`, `weld85_shear`, `weld85_shear_frequent`, `weld84_range`, `weld84_frequent`, `weld83_range`, `weld83_frequent`, `weld83_perpendicular_range`, `weld83_perpendicular_frequent`, `weld82_ends_utilization`, `weld82_range`, `weld82_frequent`, `detail81_first_moment`, `detail81_shear_force`, `detail81_frequent_force`, `detail81_range`, `detail81_frequent`.

The label says what 0 means, need no marker: `detail81_pitch_parallel`, `detail81_pitch_transverse`.

## EN 1994: 4 to decide

- [ ] `b_0` Mean rib width b0
- [ ] `s_s` Stiff bearing length ss
- [ ] `as_rebar` Reinforcement area As in the slab
- [ ] `fire_beam_deck_coverage` Fraction of top flange covered by profiled sheeting (C94-18)

Already handled by the norm's own catalogue when entered as 0: `p_ed`, `f_ed`, `n_intro`, `g_line`, `q_line`, `sigma_ed`, `ys`, `y_r`, `psi_vib`, `phi_t`, `eps_cs`, `fire_col_load_level`.

The label says what 0 means, need no marker: `h_p`, `fire_fill_ratio`.

## EN 1995: 3 to decide

- [ ] `point_share` Share of the point load in the peak moment (T-30)
- [ ] `psi_2` Combination factor ψ₂
- [ ] `loss` Prestress loss ratio

The label says what 0 means, need no marker: `fall_off`.

## EN 1997: 2 to decide

- [ ] `mobilisation` Mobilisation ratio of the passive resistance
- [ ] `nu` Poisson ratio ν

## EN 1998: 9 to decide

- [ ] `vs_min` Lower bound of vs,30 of the assumed ground type
- [ ] `n1_60` Corrected blow count (N1)60
- [ ] `fines_percent` Fines content FC in percent
- [ ] `head_shear` Inertial head shear V
- [ ] `z_check` Depth of the checked section below the pile head
- [ ] `f_storey` Storey force Fi
- [ ] `x_pos` Position x along the span
- [ ] `xi_percent` Experimentally justified equivalent modal damping in percent (C98-09)
- [ ] `t_1` Period of this mode (C98-09)
