//! 🌋️ EN 1998 snapshot — complete scoped seismic subject (buildings + parts 2–6).

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

use framework_schema::ArtifactSchema;
use semio_s_plugin_norm_compliance::AnnexChoice;
pub use semio_s_plugin_norm_compliance::design_case;
pub use semio_s_plugin_norm_compliance::StatedZero;
pub use semio_s_plugin_norm_compliance::design_case::{CaseNumber, CaseRow, CaseText};

//#region 🔖️Snapshot
/// 📸️ Persisted EN 1998 project snapshot.
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, ArtifactSchema, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
#[dsl(id = "norm.en1998", layout = "lines")]
#[artifact_schema(id = "s.norm-eurocode-ground.en1998")]
pub struct En1998Snapshot {
    #[state(artifact)]
    pub annex: AnnexChoice,
    #[state(artifact)]
    pub site: En1998Site,
    #[dsl(table)]
    #[state(artifact)]
    pub buildings: Vec<En1998Building>,
    #[dsl(table)]
    #[state(artifact)]
    pub bridges: Vec<En1998Bridge>,
    #[dsl(table)]
    #[state(artifact)]
    pub assessments: Vec<En1998Assessment>,
    #[dsl(table)]
    #[state(artifact)]
    pub silos: Vec<En1998Silo>,
    #[dsl(table)]
    #[state(artifact)]
    pub tanks: Vec<En1998Tank>,
    #[dsl(table)]
    #[state(artifact)]
    pub foundations: Vec<En1998Foundation>,
    #[dsl(table)]
    #[state(artifact)]
    pub retaining_walls: Vec<En1998RetainingWall>,
    #[dsl(table)]
    #[state(artifact)]
    pub towers: Vec<En1998Tower>,
    #[dsl(table)]
    #[state(artifact)]
    pub soil_layers: Vec<En1998SoilLayer>,
    #[dsl(table)]
    #[state(artifact)]
    pub diaphragms: Vec<En1998Diaphragm>,
    #[dsl(table)]
    #[state(artifact)]
    pub accelerograms: Vec<En1998Accelerogram>,
    #[dsl(table)]
    #[state(artifact)]
    pub piers: Vec<En1998Pier>,
    #[dsl(table)]
    #[state(artifact)]
    pub bearings: Vec<En1998Bearing>,
    #[dsl(table)]
    #[state(artifact)]
    pub joints: Vec<En1998Joint>,
    #[dsl(table)]
    #[state(artifact)]
    pub placements: Vec<En1998Placement>,
    #[dsl(table)]
    #[state(artifact)]
    pub tie_beams: Vec<En1998TieBeam>,
    #[dsl(table)]
    #[state(artifact)]
    pub slopes: Vec<En1998Slope>,
    #[dsl(table)]
    #[state(artifact)]
    pub isolation_systems: Vec<En1998IsolationSystem>,
    #[dsl(table)]
    #[state(artifact)]
    pub pier_bases: Vec<En1998PierBase>,
    #[dsl(table)]
    #[state(artifact)]
    pub critical_regions: Vec<En1998CriticalRegion>,
    #[dsl(table)]
    #[state(artifact)]
    pub cases: Vec<CaseRow>,
    #[dsl(table)]
    #[state(artifact)]
    pub tank_shell_assessments: Vec<En1998TankShellAssessment>,
    #[state(artifact)]
    #[cfg_attr(any(test, feature = "test-support"), serde(default, skip_serializing_if = "Option::is_none"))]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub stated_zeros: Option<Vec<StatedZero>>,
}
//#endregion 🔖️Snapshot

#[path = "0️⃣️stated-zeros/🦀️.rs"]
mod stated_zeros;
pub use stated_zeros::zero_paths;

/// 🌱 Initial subject of a live evaluation session: the worked example.
impl Default for En1998Snapshot {
    fn default() -> Self {
        Self::example(semio_s_plugin_norm_compliance::AnnexChoice::En)
    }
}

impl En1998Snapshot {
    /// 📸️ Reference EN 1998 subject under the explicitly chosen annex; the annex is never defaulted.
    pub fn example(annex: semio_s_plugin_norm_compliance::AnnexChoice) -> Self {
        Self { annex, ..Self::compliant_de_office() }
    }

    /// 🔩️ The document with the joints of an example frame in its first building: `joint-1` at the first and `joint-2` at the second storey (ΣM_Rc ≥ 1.3 ΣM_Rb, or a weak column at `joint-1` when `weak_lower_joint`) and `joint-3` under the roof, which the top-storey exemption of EN 1998-1 4.4.2.3 leaves unchecked although its column is weaker than the beam.
    pub fn with_example_joints(mut self, weak_lower_joint: bool) -> Self {
        let building = &self.buildings[0];
        let role = |kind: MemberKind| building.members.iter().find(|m| m.role == kind).map(|m| m.id.clone()).unwrap_or_default();
        let (column, beam, top) = (role(MemberKind::Column), role(MemberKind::Beam), building.storeys.len().saturating_sub(1));
        let joint = |id: &str, storey: usize, x_m: f64, y_m: f64, column_moment_rd_nm: f64, beam_moment_rd_nm: f64| En1998Joint {
            id: id.into(),
            building_id: building.id.clone(),
            storey_id: building.storeys[storey].id.clone(),
            column_id: column.clone(),
            beam_id: beam.clone(),
            x_m,
            y_m,
            column_moment_rd_nm,
            beam_moment_rd_nm,
        };
        self.joints = vec![
            joint("joint-1", 0, 6.0, 4.0, if weak_lower_joint { 4.0e6 } else { 9.0e6 }, 4.0e6),
            joint("joint-2", 1, 12.0, 4.0, 7.5e6, 4.0e6),
            joint("joint-3", top, 12.0, 12.0, 3.5e6, 4.0e6),
        ];
        self
    }

    /// 🎪️ The full showcase: one document that populates every entity collection and runs every check family of the spec trace, decoded from the committed fixture `🧪️tests/🧫️fixtures/🎪️showcase/🔣️.json` (generated by the ticket script `🧰️scripts/showcase`).
    pub fn full_showcase() -> Self {
        semio_framework_pack_json::from_json_str(include_str!("../../🧪️tests/🧫️fixtures/🎪️showcase/🔣️.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("the committed showcase fixture decodes")
    }

    /// 🌍 Small very-low-seismicity document: the compliant office in zone 0, stated with its source, where only the rows of the zone exemption remain (the showcase cannot reach them because they switch the other building checks off).
    pub fn low_seismicity() -> Self {
        let mut s = Self::compliant_de_office();
        s.site.s_ap_r = 0.0;
        s.site.a_gr = 0.0;
        s.stated_zeros = Some(vec![StatedZero { path: "site.sApR".into(), reason: "Seismic zone map of DIN EN 1998-1/NA: the site lies in zone 0".into() }]);
        s
    }

    /// 🏢 Realistic compliant DE office (S_aP,R 1.5 m/s², B-R, RC DCH frame, 4 storeys).
    pub fn compliant_de_office() -> Self {
        Self {
            annex: semio_s_plugin_norm_compliance::AnnexChoice::De,
            site: En1998Site {
                s_ap_r: 1.5,
                a_gr: 0.6,
                de_ground_combo: DeGroundCombo::BR,
                en_ground_type: EnGroundType::A,
                en_spectrum_type: EnSpectrumType::Type1,
                importance_class: ImportanceClass::Ii,
                below_alluvium_v_s_m_s: 0.0,
                alluvium_v_s_m_s: 0.0,
                alluvium_thickness_m: 0.0,
                liquefiable_layer: false,
                soft_clay_pi: 0.0,
                soft_clay_thickness_m: 0.0,
                c_u_kpa: 0.0,
                n_spt: 0.0,
                v_s30_m_s: 0.0,
            },
            buildings: vec![En1998Building {
                id: "bldg-office".into(),
                name: "Office RC frame".into(),
                plan_width_m: 24.0,
                plan_length_m: 16.0,
                systems: vec![
                    En1998System {
                        id: "sys-x".into(),
                        direction: AnalysisDirection::X,
                        system_type: SystemType::Frame,
                        material: StructuralMaterial::Rc,
                        ductility_class: DuctilityClass::Dch,
                        q0: 4.5,
                        alpha_u_over_alpha_1: 1.3,
                        k_w: 1.0,
                        base_shear_resistance_n: 1_200_000.0,
                    },
                    En1998System {
                        id: "sys-y".into(),
                        direction: AnalysisDirection::Y,
                        system_type: SystemType::Frame,
                        material: StructuralMaterial::Rc,
                        ductility_class: DuctilityClass::Dch,
                        q0: 4.5,
                        alpha_u_over_alpha_1: 1.3,
                        k_w: 1.0,
                        base_shear_resistance_n: 1_200_000.0,
                    },
                ],
                storeys: vec![
                    En1998Storey { id: "s1".into(), height_m: 3.5, permanent_gk_n: 2334780.000000, correlated_occupancy: true, variables: vec![En1998VariableAction { id: "s1-q".into(), category: ImposedCategory::B, qk_n: 1716750.000000 }], stiffness_x: 180000000.0, stiffness_y: 180000000.0, centre_of_mass_x_m: 12.0, centre_of_mass_y_m: 8.0, centre_of_stiffness_x_m: 12.0, centre_of_stiffness_y_m: 8.0, drift_x_m: 0.008, drift_y_m: 0.008, shear_resistance_n: 400000.0 },
                    En1998Storey { id: "s2".into(), height_m: 3.5, permanent_gk_n: 2251395.000000, correlated_occupancy: true, variables: vec![En1998VariableAction { id: "s2-q".into(), category: ImposedCategory::B, qk_n: 1655437.500000 }], stiffness_x: 170000000.0, stiffness_y: 170000000.0, centre_of_mass_x_m: 12.0, centre_of_mass_y_m: 8.0, centre_of_stiffness_x_m: 12.0, centre_of_stiffness_y_m: 8.0, drift_x_m: 0.009, drift_y_m: 0.009, shear_resistance_n: 400000.0 },
                    En1998Storey { id: "s3".into(), height_m: 3.5, permanent_gk_n: 2168010.000000, correlated_occupancy: true, variables: vec![En1998VariableAction { id: "s3-q".into(), category: ImposedCategory::B, qk_n: 1594125.000000 }], stiffness_x: 160000000.0, stiffness_y: 160000000.0, centre_of_mass_x_m: 12.0, centre_of_mass_y_m: 8.0, centre_of_stiffness_x_m: 12.0, centre_of_stiffness_y_m: 8.0, drift_x_m: 0.01, drift_y_m: 0.01, shear_resistance_n: 400000.0 },
                    En1998Storey { id: "s4".into(), height_m: 3.5, permanent_gk_n: 2001240.000000, correlated_occupancy: true, variables: vec![En1998VariableAction { id: "s4-q".into(), category: ImposedCategory::B, qk_n: 1177200.000000 }], stiffness_x: 150000000.0, stiffness_y: 150000000.0, centre_of_mass_x_m: 12.0, centre_of_mass_y_m: 8.0, centre_of_stiffness_x_m: 12.0, centre_of_stiffness_y_m: 8.0, drift_x_m: 0.011, drift_y_m: 0.011, shear_resistance_n: 400000.0 },
                ],
                members: vec![
                    En1998Member { id: "col-c1".into(), material: StructuralMaterial::Rc, role: MemberKind::Column, detailing_compatible_with_q: true, min_dimension_m: 0.35, rho: 0.012, rho_prime: 0.0, omega_wd: 0.12, steel_section_class: 0, fastener_diameter_mm: 0.0, timber_thickness_mm: 0.0, wall_thickness_m: 0.0, wall_effective_height_m: 0.0, wall_length_m: 0.0, wall_direction_rad: 0.0, wall_storey_id: String::new(), wall_start_x_m: 0.0, wall_start_y_m: 0.0, wall_poisson_ratio: 0.25, effective_stiffness_basis: StiffnessBasis::Declared, effective_stiffness_ratio: 1.0 },
                    En1998Member { id: "beam-b1".into(), material: StructuralMaterial::Rc, role: MemberKind::Beam, detailing_compatible_with_q: true, min_dimension_m: 0.30, rho: 0.010, rho_prime: 0.005, omega_wd: 0.08, steel_section_class: 0, fastener_diameter_mm: 0.0, timber_thickness_mm: 0.0, wall_thickness_m: 0.0, wall_effective_height_m: 0.0, wall_length_m: 0.0, wall_direction_rad: 0.0, wall_storey_id: String::new(), wall_start_x_m: 0.0, wall_start_y_m: 0.0, wall_poisson_ratio: 0.25, effective_stiffness_basis: StiffnessBasis::Declared, effective_stiffness_ratio: 1.0 },
                ],
                plan_regular: true,
                elevation_regular: true,
                t1_method: T1Method::Ct,
                t1_given_s: 0.0,
                ct: 0.075,
                drift_limit_class: DriftLimitClass::Ductile,
                nu: 0.5,
                multiple_resisting_systems: false,
                claims_simple_masonry: false,
                masonry_wall_area_ratio: 0.0,
                accidental_eccentricity_ratio: 0.05,
                setback_ratio: 0.0,
                plan_envelope_gap_ratio: 0.0,
                joint_gap_m: 0.0,
                nonstructural_weight_n: 0.0,
                nonstructural_height_m: 0.0,
                nonstructural_period_s: 0.0,
                nonstructural_q: 2.0,
                nonstructural_resistance_n: 0.0,
                column_moment_sum_nm: 0.0,
                beam_moment_sum_nm: 0.0,
                overturning_base_x_m: 0.0,
                overturning_base_y_m: 0.0,
                tie_down_moment_nm: 0.0,
                storey_stiffness_basis: StiffnessBasis::Declared,
                storey_stiffness_ratio: 1.0,
                nonstructural_gamma_a: 1.0,
                analysis_method: AnalysisMethodChoice::Derived,
                structural_model: StructuralModel::Unstated,
            }],
            bridges: vec![],
            assessments: vec![],
            silos: vec![],
            tanks: vec![],
            foundations: vec![],
            retaining_walls: vec![],
            towers: vec![],
            soil_layers: vec![],
            diaphragms: vec![],
            accelerograms: vec![],
            piers: vec![],
            bearings: vec![],
            joints: vec![],
            tie_beams: vec![],
            slopes: vec![],
            placements: vec![],
            isolation_systems: vec![],
            pier_bases: vec![],
            critical_regions: vec![],
            tank_shell_assessments: vec![],
            cases: vec![],
            stated_zeros: None,
        }
    }

    /// ⚠️ Non-compliant multi-failure DE office (weak capacity, large drift, irregular).
    pub fn noncompliant_de_office() -> Self {
        let mut s = Self::compliant_de_office();
        let b = &mut s.buildings[0];
        b.id = "bldg-weak".into();
        b.name = "Weak RC frame".into();
        b.plan_regular = false;
        b.elevation_regular = false;
        b.multiple_resisting_systems = false;
        for sys in &mut b.systems {
            sys.base_shear_resistance_n = 80_000.0;
            sys.ductility_class = DuctilityClass::Dcm;
            sys.q0 = 3.0;
        }
        for st in &mut b.storeys {
            st.drift_x_m = 0.045;
            st.drift_y_m = 0.045;
            st.stiffness_x *= 0.25;
            st.stiffness_y *= 0.25;
        }
        for m in &mut b.members {
            m.detailing_compatible_with_q = false;
            m.min_dimension_m = 0.20;
            m.rho = 0.002;
            m.rho_prime = 0.0;
            m.omega_wd = 0.02;
        }
        for st in &mut b.storeys {
            st.shear_resistance_n = 50_000.0;
        }
        s.site.a_gr = 0.6;
        s
    }

    /// 🏗️ Compliant DE subject with populated EN 1998 parts 2–6 (for scope-aware leaf tests).
    pub fn compliant_de_multipart() -> Self {
        let mut s = Self::compliant_de_office();
        s.bridges = vec![En1998Bridge {
            id: "br-1".into(),
            period_ratio: 2.0,
            fundamental_period_s: 1.2,
            v_rd_n: 2.0e6,
            bearing_d_rd_m: 0.40,
            permanent_gk_n: 8.0e6,
            variables: vec![En1998VariableAction { id: "br-q1".into(), category: ImposedCategory::TrafficRoadSevere, qk_n: 1.5e6 }],
            pier_height_m: 0.0,
            pier_moment_rd_nm: 0.0,
            pier_shear_rd_n: 0.0,
            deck_length_m: 0.0,
            deck_ei_nm2: 0.0,
            importance_class: 2.0,
            vertical_period_s: 0.0,
            pier_cracked_inertia_ratio: 1.0,
            bearing_offset_displacement_m: 0.0,
        }];
        s.assessments = vec![En1998Assessment {
            id: "as-1".into(),
            knowledge_level: KnowledgeLevel::Kl2,
            limit_state: LimitState::Sd,
            supported_building_id: "bldg-office".into(),
            r_k_n: 5.0e5,
            gamma_el: 1.0,
            chord_rotation_demand_rad: 0.0,
            chord_rotation_yield_rad: 0.0,
            chord_rotation_ultimate_rad: 0.0,
            section_depth_m: 0.0,
            section_width_m: 0.0,
            effective_depth_m: 0.0,
            shear_span_m: 0.0,
            axial_force_n: 0.0,
            tension_steel_area_m2: 0.0,
            compression_steel_area_m2: 0.0,
            bar_diameter_mm: 0.0,
            steel_yield_mpa: 0.0,
            concrete_strength_mpa: 0.0,
            stirrup_leg_area_m2: 0.0,
            stirrup_spacing_m: 0.0,
            stirrup_yield_mpa: 0.0,
            core_width_m: 0.0,
            core_depth_m: 0.0,
            restrained_bar_count: 0.0,
            restrained_bar_spacing_m: 0.0,
            diagonal_reinforcement_ratio: 0.0,
            shear_cracking_before_yield: 0.0,
            shear_force_demand_n: 0.0,
            intermediate_steel_area_m2: 0.0,
            analysis_method: AnalysisMethodChoice::Derived,
            retrofit_chord_rotation_yield_rad: 0.0,
            retrofit_chord_rotation_ultimate_rad: 0.0,
            retrofit_capacity_source: String::new(),
        }];
        s.silos = vec![En1998Silo {
            id: "si-1".into(),
            height_m: 12.0,
            radius_m: 4.0,
            permanent_gk_n: 1.2e6,
            content_qk_n: 4.0e6,
            content_category: ImposedCategory::E,
            filling_ratio: 0.85,
            n_rd_n: 8.0e6,
            v_rd_n: 1.5e6,
            q_nominal: 1.2,
        }];
        s.tanks = vec![En1998Tank {
            id: "tk-1".into(),
            height_m: 10.0,
            radius_m: 5.0,
            permanent_gk_n: 8.0e5,
            content_qk_n: 5.0e6,
            content_category: ImposedCategory::E,
            filling_ratio: 0.90,
            v_rd_n: 3.0e6,
            shell_strength_mpa: 0.0,
            shell_thickness_m: 0.0,
        }];
        s.foundations = vec![En1998Foundation {
            id: "fd-1".into(),
            supported_building_id: "bldg-office".into(),
            area_m2: 200.0,
            p_rd_pa: 4.0e5,
            passive_resistance_n: 5.0e5,
            k_foundation: 8.0e5,
            k_soil: 3.0e5,
            liq_n1_60: 0.0,
            liq_fines_percent: 0.0,
            liq_depth_m: 0.0,
            liq_water_depth_m: 0.0,
            liq_unit_weight_n_m3: 0.0,
            liq_magnitude: 0.0,
            liq_layer_thickness_m: 0.0,
            footing_width_m: 0.0,
            bearing_axial_n: 0.0,
            bearing_shear_n: 0.0,
            bearing_moment_nm: 0.0,
            bearing_n_max_n: 0.0,
            soil_friction_angle_deg: 0.0,
            pile_diameter_m: 0.0,
            pile_length_m: 0.0,
            pile_modulus_pa: 0.0,
            pile_subgrade_modulus_n_m3: 0.0,
            pile_head_shear_n: 0.0,
            pile_head_fixed: 0.0,
            pile_interface_depth_m: 0.0,
            pile_upper_vs_m_s: 0.0,
            pile_lower_vs_m_s: 0.0,
            pile_moment_rd_nm: 0.0,
            base_friction_angle_deg: 0.0,
            base_pore_pressure_pa: 0.0,
            pile_axial_load_n: 0.0,
        }];
        s.retaining_walls = vec![En1998RetainingWall {
            id: "rw-1".into(),
            height_m: 4.5,
            phi_deg: 32.0,
            soil_gamma: 18000.0,
            r: 1.5,
            h_rd_n_per_m: 2.5e5,
            water_height_m: 0.0,
            saturated_gamma: 0.0,
            permeability_m_s: 0.0,
        }];
        s.towers = vec![En1998Tower {
            id: "tw-1".into(),
            height_m: 45.0,
            m_rd_nm: 8.0e6,
            is_chimney: false,
            q_nominal: 2.5,
            permanent_gk_n: 1.0e6,
            correlated_occupancy: true,
            variables: vec![En1998VariableAction { id: "tw-q1".into(), category: ImposedCategory::E, qk_n: 5.0e4 }],
            ei_nm2: 0.0,
            base_rotational_stiffness_nm: 0.0,
        }];
        s
    }

    /// 🌉🛢🗼 Compliant multi-part subject with the structure data of parts 2, 4 and 6: a bridge of 40 m on two piers and four bearings with a flexible deck, a tank with a shell, and a tower with a rotational foundation spring.
    pub fn compliant_de_structures() -> Self {
        let mut s = Self::compliant_de_multipart();
        s.bridges[0].deck_length_m = 40.0;
        s.bridges[0].deck_ei_nm2 = 5.0e11;
        s.bridges[0].vertical_period_s = 0.2;
        let pier = |id: &str, x_m: f64| En1998Pier { id: id.into(), bridge_id: "br-1".into(), x_m, height_m: 8.0, section_b_m: 2.0, section_h_m: 1.5, modulus_mpa: 30000.0, moment_rd_nm: 6.0e6, shear_rd_n: 1.5e6, reinforcement_ratio: 0.0, cover_m: 0.0, concrete_fck_mpa: 0.0, steel_fyk_mpa: 0.0, axial_load_n: 0.0, stiffness_basis: PierStiffnessBasis::Declared };
        let bearing = |id: &str, pier_id: &str, x_m: f64, stiffness_n_per_m: f64| En1998Bearing { id: id.into(), bridge_id: "br-1".into(), pier_id: pier_id.into(), device: BearingDevice::Elastomeric, x_m, stiffness_n_per_m, d_rd_m: 0.1, seat_length_m: 0.6, min_support_length_m: 0.4, offset_displacement_m: 0.0 };
        s.piers = vec![pier("pier-1", 10.0), pier("pier-2", 30.0)];
        s.bearings = vec![bearing("bear-a", "", 0.0, 2.0e7), bearing("bear-1", "pier-1", 0.0, 1.0e8), bearing("bear-2", "pier-2", 0.0, 1.0e8), bearing("bear-b", "", 40.0, 2.0e7)];
        s.tanks[0].shell_thickness_m = 0.01;
        s.tanks[0].shell_strength_mpa = 200.0;
        s.towers[0].ei_nm2 = 2.0e10;
        s.towers[0].base_rotational_stiffness_nm = 1.0e10;
        s
    }

    /// ⚠️ Non-compliant multi-part DE subject (weak capacities across parts 2–6).
    pub fn noncompliant_de_multipart() -> Self {
        let mut s = Self::noncompliant_de_office();
        s.bridges = vec![En1998Bridge {
            id: "br-weak".into(),
            period_ratio: 1.2,
            fundamental_period_s: 1.5,
            v_rd_n: 5.0e4,
            bearing_d_rd_m: 0.02,
            permanent_gk_n: 8.0e6,
            variables: vec![En1998VariableAction { id: "br-q1".into(), category: ImposedCategory::TrafficRoadSevere, qk_n: 1.5e6 }],
            pier_height_m: 0.0,
            pier_moment_rd_nm: 0.0,
            pier_shear_rd_n: 0.0,
            deck_length_m: 0.0,
            deck_ei_nm2: 0.0,
            importance_class: 2.0,
            vertical_period_s: 0.0,
            pier_cracked_inertia_ratio: 1.0,
            bearing_offset_displacement_m: 0.0,
        }];
        s.assessments = vec![En1998Assessment {
            id: "as-weak".into(),
            knowledge_level: KnowledgeLevel::Kl1,
            limit_state: LimitState::Nc,
            supported_building_id: "bldg-weak".into(),
            r_k_n: 2.0e4,
            gamma_el: 1.2,
            chord_rotation_demand_rad: 0.0,
            chord_rotation_yield_rad: 0.0,
            chord_rotation_ultimate_rad: 0.0,
            section_depth_m: 0.0,
            section_width_m: 0.0,
            effective_depth_m: 0.0,
            shear_span_m: 0.0,
            axial_force_n: 0.0,
            tension_steel_area_m2: 0.0,
            compression_steel_area_m2: 0.0,
            bar_diameter_mm: 0.0,
            steel_yield_mpa: 0.0,
            concrete_strength_mpa: 0.0,
            stirrup_leg_area_m2: 0.0,
            stirrup_spacing_m: 0.0,
            stirrup_yield_mpa: 0.0,
            core_width_m: 0.0,
            core_depth_m: 0.0,
            restrained_bar_count: 0.0,
            restrained_bar_spacing_m: 0.0,
            diagonal_reinforcement_ratio: 0.0,
            shear_cracking_before_yield: 0.0,
            shear_force_demand_n: 0.0,
            intermediate_steel_area_m2: 0.0,
            analysis_method: AnalysisMethodChoice::Derived,
            retrofit_chord_rotation_yield_rad: 0.0,
            retrofit_chord_rotation_ultimate_rad: 0.0,
            retrofit_capacity_source: String::new(),
        }];
        s.silos = vec![En1998Silo {
            id: "si-weak".into(),
            height_m: 14.0,
            radius_m: 3.5,
            permanent_gk_n: 1.2e6,
            content_qk_n: 5.0e6,
            content_category: ImposedCategory::E,
            filling_ratio: 1.0,
            n_rd_n: 5.0e4,
            v_rd_n: 4.0e4,
            q_nominal: 1.5,
        }];
        s.tanks = vec![En1998Tank {
            id: "tk-weak".into(),
            height_m: 12.0,
            radius_m: 4.0,
            permanent_gk_n: 8.0e5,
            content_qk_n: 6.0e6,
            content_category: ImposedCategory::E,
            filling_ratio: 1.0,
            v_rd_n: 5.0e4,
            shell_strength_mpa: 0.0,
            shell_thickness_m: 0.0,
        }];
        s.foundations = vec![En1998Foundation {
            id: "fd-weak".into(),
            supported_building_id: "bldg-weak".into(),
            area_m2: 40.0,
            p_rd_pa: 8.0e4,
            passive_resistance_n: 2.0e4,
            k_foundation: 2.0e5,
            k_soil: 1.0e5,
            liq_n1_60: 0.0,
            liq_fines_percent: 0.0,
            liq_depth_m: 0.0,
            liq_water_depth_m: 0.0,
            liq_unit_weight_n_m3: 0.0,
            liq_magnitude: 0.0,
            liq_layer_thickness_m: 0.0,
            footing_width_m: 0.0,
            bearing_axial_n: 0.0,
            bearing_shear_n: 0.0,
            bearing_moment_nm: 0.0,
            bearing_n_max_n: 0.0,
            soil_friction_angle_deg: 0.0,
            pile_diameter_m: 0.0,
            pile_length_m: 0.0,
            pile_modulus_pa: 0.0,
            pile_subgrade_modulus_n_m3: 0.0,
            pile_head_shear_n: 0.0,
            pile_head_fixed: 0.0,
            pile_interface_depth_m: 0.0,
            pile_upper_vs_m_s: 0.0,
            pile_lower_vs_m_s: 0.0,
            pile_moment_rd_nm: 0.0,
            base_friction_angle_deg: 0.0,
            base_pore_pressure_pa: 0.0,
            pile_axial_load_n: 0.0,
        }];
        s.retaining_walls = vec![En1998RetainingWall {
            id: "rw-weak".into(),
            height_m: 6.0,
            phi_deg: 25.0,
            soil_gamma: 19000.0,
            r: 1.0,
            h_rd_n_per_m: 2.0e4,
            water_height_m: 0.0,
            saturated_gamma: 0.0,
            permeability_m_s: 0.0,
        }];
        s.towers = vec![En1998Tower {
            id: "tw-weak".into(),
            height_m: 55.0,
            m_rd_nm: 1.0e5,
            is_chimney: true,
            q_nominal: 1.5,
            permanent_gk_n: 1.5e6,
            correlated_occupancy: true,
            variables: vec![],
            ei_nm2: 0.0,
            base_rotational_stiffness_nm: 0.0,
        }];
        s
    }

    /// 🏢 Compliant EN annex office (ground B, type 1) — exercises enGroundType / enSpectrumType.
    pub fn compliant_en_office() -> Self {
        let mut s = Self::compliant_de_office();
        s.annex = semio_s_plugin_norm_compliance::AnnexChoice::En;
        s.site.a_gr = 0.6;
        s.site.en_ground_type = EnGroundType::B;
        s.site.en_spectrum_type = EnSpectrumType::Type1;
        s
    }

    /// ⚠️ Failing EN annex office (soft spectrum / weak resistance).
    pub fn noncompliant_en_office() -> Self {
        let mut s = Self::noncompliant_de_office();
        s.annex = semio_s_plugin_norm_compliance::AnnexChoice::En;
        s.site.a_gr = 0.8;
        s.site.en_ground_type = EnGroundType::D;
        s.site.en_spectrum_type = EnSpectrumType::Type1;
        s
    }

    /// 🌀 Compliant DE office with plan-regular torsion path (small e₀).
    pub fn compliant_de_torsion_regular() -> Self {
        let mut s = Self::compliant_de_office();
        for st in &mut s.buildings[0].storeys {
            st.centre_of_mass_x_m = 12.0;
            st.centre_of_mass_y_m = 8.0;
            st.centre_of_stiffness_x_m = 12.0;
            st.centre_of_stiffness_y_m = 8.0;
            st.stiffness_x = 8.0e7;
            st.stiffness_y = 8.0e7;
        }
        s.buildings[0].accidental_eccentricity_ratio = 0.05;
        s.buildings[0].plan_regular = true;
        s
    }

    /// ⚠️ Failing DE office — large CM/CS eccentricity (torsion / plan-irregularity governed).
    pub fn noncompliant_de_torsion_irregular() -> Self {
        let mut s = Self::compliant_de_office();
        s.buildings[0].plan_regular = false;
        s.buildings[0].accidental_eccentricity_ratio = 0.12;
        for st in &mut s.buildings[0].storeys {
            st.centre_of_mass_x_m = 20.0;
            st.centre_of_mass_y_m = 14.0;
            st.centre_of_stiffness_x_m = 4.0;
            st.centre_of_stiffness_y_m = 3.0;
            st.stiffness_x = 5.0e6;
            st.stiffness_y = 5.0e6;
        }
        if let Some(top) = s.buildings[0].storeys.last_mut() {
            top.stiffness_x = 5.0e5;
            top.stiffness_y = 5.0e5;
        }
        s
    }

}

//#region 🍃️FacetLeaves
/// 🍃️ The five handcrafted leaves of the `snapshot` schema facet.
pub const SNAPSHOT_LEAVES: semio_framework_schema_registry::FacetLeaves = semio_framework_schema_registry::FacetLeaves { rust: concat!(include_str!("🦀️.rs"), include_str!("0️⃣️stated-zeros/🦀️.rs")), typescript: semio_s_artifact_norm_en1998_model_typescript::LEAF, graphql: semio_s_artifact_norm_en1998_model_graphql::LEAF, json_schema: semio_s_artifact_norm_en1998_model_json_schema::LEAF, proto: semio_s_artifact_norm_en1998_model_proto::LEAF };
//#endregion 🍃️FacetLeaves

use semio_s_plugin_norm_app_surface_live_core as app_surface;

/// 📥️ The file formats the en1998 inputs are imported from, each through a leaf of the norm exchange contract.
pub const EN1998_IMPORT_STDIO_KINDS: &[&str] = &["stdio.csv", "stdio.json", "stdio.tsv", "stdio.xlsx"];

/// 📤️ The file formats the en1998 inputs and verification report are exported to.
pub const EN1998_EXPORT_STDIO_KINDS: &[&str] = &["stdio.csv", "stdio.docx", "stdio.json", "stdio.pdf", "stdio.tsv", "stdio.xlsx"];

pub fn artifact_kind() -> semio_plugin::ArtifactKindSpec {
    semio_plugin::ArtifactKindSpec {
        export_stdio_kinds: EN1998_EXPORT_STDIO_KINDS.iter().map(|kind| kind.to_string()).collect(),
        import_stdio_kinds: EN1998_IMPORT_STDIO_KINDS.iter().map(|kind| kind.to_string()).collect(),
        ..app_surface::artifact_kind_spec("en1998", "EN 1998", EN1998_DOCUMENT_SCHEMA)
    }
}

/// 🪪️ This subset's canonical `(artifact_kind, standard, subset)` coordinate (ticket
/// 26/08/16/ARTIFACT-VIEWERS-AND-EDITORS-PER-SUBSET contract §1) — lives at the ARTIFACT level, not
/// under the sibling `editor` module, so a viewer file can read it without ever importing through it.
pub const EN1998_DIALECT: semio_plugin::app::Dialect = semio_plugin::app::Dialect { artifact_kind: "s.norm-eurocode-ground.en1998", standard: semio_plugin::app::StandardId("1"), subset: semio_plugin::app::SubsetId::ANY };

pub const EN1998_DOCUMENT_SCHEMA: &str = "semio.norm.en1998/v1";

/// 🪨 DE-NA ground/subsoil combination (DIN EN 1998-1/NA Table NA.4) — sole DE ground subject field.
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_dsl_record_derive::DslScalar, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub enum DeGroundCombo {
    #[dsl(key = "A-R")]
    #[value(rename = "A-R")]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename = "A-R"))]
    AR,
    #[dsl(key = "B-R")]
    #[value(rename = "B-R")]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename = "B-R"))]
    BR,
    #[dsl(key = "C-R")]
    #[value(rename = "C-R")]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename = "C-R"))]
    CR,
    #[dsl(key = "B-T")]
    #[value(rename = "B-T")]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename = "B-T"))]
    BT,
    #[dsl(key = "C-T")]
    #[value(rename = "C-T")]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename = "C-T"))]
    CT,
    #[dsl(key = "C-S")]
    #[value(rename = "C-S")]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename = "C-S"))]
    CS,
}

impl DeGroundCombo {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::AR => "A-R",
            Self::BR => "B-R",
            Self::CR => "C-R",
            Self::BT => "B-T",
            Self::CT => "C-T",
            Self::CS => "C-S",
        }
    }
}

/// 🪧 Structural kind of a member row (EN 1998-1 5, 6, 7, 9): beam, column, wall or brace; the wall fields of a member apply to walls only.
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_dsl_record_derive::DslScalar, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub enum MemberKind {
    #[dsl(key = "beam")]
    #[value(rename = "beam")]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename = "beam"))]
    Beam,
    #[dsl(key = "column")]
    #[value(rename = "column")]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename = "column"))]
    Column,
    #[dsl(key = "wall")]
    #[value(rename = "wall")]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename = "wall"))]
    Wall,
    #[dsl(key = "brace")]
    #[value(rename = "brace")]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename = "brace"))]
    Brace,
}

impl MemberKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Beam => "beam",
            Self::Column => "column",
            Self::Wall => "wall",
            Self::Brace => "brace",
        }
    }
}

/// 🪨 Basis of an effective stiffness (EN 1998-1 4.3.1(6)): the simplified method with the cracked-stiffness factor of the registry, or a declared effective share from a more accurate analysis.
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_dsl_record_derive::DslScalar, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub enum StiffnessBasis {
    #[dsl(key = "simplified")]
    #[value(rename = "simplified")]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename = "simplified"))]
    Simplified,
    #[dsl(key = "declared")]
    #[value(rename = "declared")]
    #[cfg_attr(any(test, feature = "test-support"), serde(rename = "declared"))]
    Declared,
}

impl StiffnessBasis {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Simplified => "simplified",
            Self::Declared => "declared",
        }
    }
}

/// 🪨 EN 1998-1 ground type (Table 3.1) of the EN annex site.
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_dsl_record_derive::DslScalar, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub enum EnGroundType {
    A,
    B,
    C,
    D,
    E,
}

/// 📈 EN 1998-1 3.2.2.2 elastic response spectrum type.
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_dsl_record_derive::DslScalar, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub enum EnSpectrumType {
    Type1,
    Type2,
}

/// 🏛 Importance class I to IV of the building (EN 1998-1 4.2.5).
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_dsl_record_derive::DslScalar, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub enum ImportanceClass {
    I,
    Ii,
    Iii,
    Iv,
}

/// 🌚️ Seismic site parameters (DE plateau acceleration S_aP,R + DE-NA ground/subsoil, or EN a_gR and A–E spectrum).
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub struct En1998Site {
    /// 🌋️ DE annex plateau spectral response acceleration S_aP,R [m/s²] of subsoil A-R at T_NCR = 475 a (DIN EN 1998-1/NA:2023-11). Ignored under EN annex.
    #[dsl(unit = "m/s2")]
    pub s_ap_r: f64,
    /// 📏️ EN annex reference PGA a_gR [m/s²]. Ignored under DE annex, which uses `s_ap_r`.
    #[dsl(unit = "m/s2")]
    pub a_gr: f64,
    pub de_ground_combo: DeGroundCombo,
    /// 🏛️ EN annex ground type A–E (EN 1998-1 Table 3.1). Empty under DE annex.
    pub en_ground_type: EnGroundType,
    /// 📜️ EN annex spectrum type (`type1` | `type2`). Empty under DE annex.
    pub en_spectrum_type: EnSpectrumType,
    pub importance_class: ImportanceClass,
    pub v_s30_m_s: f64,
    pub n_spt: f64,
    pub c_u_kpa: f64,
    pub soft_clay_thickness_m: f64,
    pub soft_clay_pi: f64,
    /// 💧 Ground has deposits susceptible to liquefaction or sensitive clays: ground type S2 of EN 1998-1 Table 3.1, a yes/no criterion without a thickness.
    pub liquefiable_layer: bool,
    pub alluvium_thickness_m: f64,
    pub alluvium_v_s_m_s: f64,
    pub below_alluvium_v_s_m_s: f64,
}

/// 🧭 Horizontal analysis direction of a lateral-force-resisting system (plan axis x or y).
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_dsl_record_derive::DslScalar, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub enum AnalysisDirection {
    X,
    Y,
}

/// 🏗 Structural type of a lateral-force-resisting system (EN 1998-1 5.1.2, 6.3.1, 7.2.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_dsl_record_derive::DslScalar, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub enum SystemType {
    Frame,
    Wall,
    Dual,
    Masonry,
}

/// 🧱 Structural material of a system or member.
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_dsl_record_derive::DslScalar, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub enum StructuralMaterial {
    Rc,
    Steel,
    Composite,
    Timber,
    Masonry,
}

/// 📐 Ductility class DCL, DCM or DCH (EN 1998-1 5.2.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_dsl_record_derive::DslScalar, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub enum DuctilityClass {
    Dcl,
    Dcm,
    Dch,
}

/// 🏗️ Lateral-force-resisting system for one horizontal direction.
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub struct En1998System {
    pub id: String,
    pub direction: AnalysisDirection,
    pub system_type: SystemType,
    pub material: StructuralMaterial,
    pub ductility_class: DuctilityClass,
    pub q0: f64,
    pub alpha_u_over_alpha_1: f64,
    pub k_w: f64,
    #[dsl(unit = "N")]
    pub base_shear_resistance_n: f64,
}

/// 📦 Imposed-load or content category of an EN 1990 Table A1.1 action (psi_2 row) or traffic category of a bridge (psi_2,1 of EN 1998-2 4.1.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_dsl_record_derive::DslScalar, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub enum ImposedCategory {
    A,
    B,
    C,
    D,
    E,
    F,
    G,
    H,
    Snow,
    Wind,
    /// 🚶 Normal traffic and footbridge load of a bridge.
    TrafficNormal,
    /// 🚚 Road bridge traffic under severe conditions (uniformly distributed load of Load Model 1).
    TrafficRoadSevere,
    /// 🚆 Railway bridge traffic.
    TrafficRail,
}

/// 🏋️ Variable action Q_k,i — category selects ψ₂ (EN 1990 DE NA); φ from EN 1998-1 Table 4.2.
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub struct En1998VariableAction {
    pub id: String,
    /// 🚦️ Imposed-load category (A–H / snow / wind) for ψ₂.
    pub category: ImposedCategory,
    #[dsl(unit = "N")]
    pub qk_n: f64,
}

/// 🔗 🔗 Foundation tie beam between two footings of the seismic design (EN 1998-5 5.4.1.2): the two foundations it joins, section, steel and the relative ground displacement it must follow.
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub struct En1998TieBeam {
    pub id: String,
    /// 🧱 Id of the first foundation (footing) the tie beam is attached to.
    pub foundation_a_id: String,
    /// 🧱 Id of the second foundation (footing) the tie beam is attached to.
    pub foundation_b_id: String,
    /// ↔️ Clear span [m] between the footings.
    #[dsl(unit = "m")]
    pub span: f64,
    /// ↔️ Section width [m].
    #[dsl(unit = "m")]
    pub width: f64,
    /// ↕️ Section depth [m].
    #[dsl(unit = "m")]
    pub depth: f64,
    /// 🔩 Tension steel area [m²] of the tie beam.
    #[dsl(unit = "m2")]
    pub steel_area: f64,
    /// 💪 Design yield strength f_yd [Pa] of the tie steel.
    #[dsl(unit = "Pa")]
    pub steel_design_strength: f64,
    /// ↔️ Design relative displacement [m] of the two footings the tie beam has to follow.
    #[dsl(unit = "m")]
    pub relative_displacement: f64,
    /// 🚧 Admissible relative displacement [m] of the tie beam (project value, the repository spec gives the term only elided).
    #[dsl(unit = "m")]
    pub displacement_limit: f64,
    /// 🧾 Source of the displacement limit: calculation, approval or standard with its clause; without it the limit proves nothing.
    pub displacement_limit_source: String,
}

/// ⛰️ ⛰️ Slope of the seismic design (EN 1998-5 4.1.3.3): geometry, the soil layer giving the unit weight, the shear strength, the topographic amplification and the circular slip surface of the pseudo-static stability check.
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub struct En1998Slope {
    pub id: String,
    /// 🪨 Id of the soil layer whose unit weight the slope soil takes.
    pub governing_layer_id: String,
    /// ↕️ Slope height [m] between toe and crest.
    #[dsl(unit = "m")]
    pub height: f64,
    /// 📐 Slope angle β [°] against the horizontal.
    #[dsl(unit = "deg")]
    pub angle: f64,
    /// 📐 Characteristic effective friction angle φ′ [°].
    #[dsl(unit = "deg")]
    pub friction_angle: f64,
    /// 🧱 Characteristic effective cohesion c′ [Pa].
    #[dsl(unit = "Pa")]
    pub cohesion: f64,
    /// ⛰️ Topographic amplification factor S_T (1.0 without amplification) multiplying S.
    pub topographic_amplification: f64,
    /// ↔️ Abscissa [m] of the slip circle centre (crest at x = 0, toe at x = h / tan β).
    #[dsl(unit = "m")]
    pub circle_centre_x: f64,
    /// ↕️ Ordinate [m] of the slip circle centre above the toe level.
    #[dsl(unit = "m")]
    pub circle_centre_z: f64,
    /// ⭕ Radius [m] of the slip circle.
    #[dsl(unit = "m")]
    pub circle_radius: f64,
}

/// 🏬 Storey — seismic mass from ΣG_k + Σψ_E,i·Q_k,i (EN 1998-1 §3.2.4 / EN 1990 6.12b).
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub struct En1998Storey {
    pub id: String,
    #[dsl(unit = "m")]
    pub height_m: f64,
    /// 🎮️ Characteristic permanent action ΣG_k [N] on the storey.
    #[dsl(unit = "N")]
    pub permanent_gk_n: f64,
    /// 🧑️ EN 1998-1 Table 4.2 correlated occupancies (φ = 0.8 storeys / 1.0 roof).
    pub correlated_occupancy: bool,
    #[dsl(table)]
    pub variables: Vec<En1998VariableAction>,
    pub stiffness_x: f64,
    pub stiffness_y: f64,
    #[dsl(unit = "m")]
    pub centre_of_mass_x_m: f64,
    #[dsl(unit = "m")]
    pub centre_of_mass_y_m: f64,
    #[dsl(unit = "m")]
    pub centre_of_stiffness_x_m: f64,
    #[dsl(unit = "m")]
    pub centre_of_stiffness_y_m: f64,
    #[dsl(unit = "m")]
    pub drift_x_m: f64,
    #[dsl(unit = "m")]
    pub drift_y_m: f64,
    /// 🪢️ Per-storey shear resistance V_Rd,i [N] for storey-force verification.
    #[dsl(unit = "N")]
    pub shear_resistance_n: f64,
}

/// 🧱 Member summary where material ductility rules apply.
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub struct En1998Member {
    pub id: String,
    pub material: StructuralMaterial,
    pub role: MemberKind,
    pub detailing_compatible_with_q: bool,
    /// ↔️ RC column min cross-section dimension b [m] (§5.4.3 / §5.5.3).
    #[dsl(unit = "m")]
    pub min_dimension_m: f64,
    /// 🔍️ RC longitudinal reinforcement ratio ρ.
    pub rho: f64,
    /// 🗜️ RC compression reinforcement ratio ρ′ (beams).
    pub rho_prime: f64,
    /// ⚙️ RC confinement mechanical volumetric ratio ω_wd.
    pub omega_wd: f64,
    /// 🔩️ Steel cross-section class (1–4) for q-compatibility (§6.5 / §6.6).
    pub steel_section_class: u8,
    pub fastener_diameter_mm: f64,
    pub timber_thickness_mm: f64,
    pub wall_thickness_m: f64,
    pub wall_effective_height_m: f64,
    pub wall_length_m: f64,
    pub wall_direction_rad: f64,
    /// 🏬 Id of the storey row of the building the wall belongs to; empty = the wall counts in every storey. Validated against `buildings[].storeys[]`.
    pub wall_storey_id: String,
    /// 📍 Plan x [m] of the wall start point in the building plan (origin at the plan corner of `centreOfMassXM`); the wall runs from there along `wallDirectionRad` for `wallLengthM`.
    pub wall_start_x_m: f64,
    /// 📍 Plan y [m] of the wall start point in the building plan (origin at the plan corner of `centreOfMassYM`).
    pub wall_start_y_m: f64,
    /// 🧪 Poisson's ratio ν of the wall material; the wall plan takes its shear modulus as G = E / (2 (1 + ν)) (0.25 gives G = 0.4 E as in EN 1996-1-1 3.7.3, 0.2 gives G ≈ 0.417 E for concrete; both unverified here).
    pub wall_poisson_ratio: f64,
    /// 🪨 Stiffness basis of the gross wall stiffness (EN 1998-1 4.3.1(6)): the registry factor or the declared share below.
    pub effective_stiffness_basis: StiffnessBasis,
    /// 🔢 Declared effective share (0, 1] of the gross wall stiffness; used only when the basis is declared.
    pub effective_stiffness_ratio: f64,
}

/// ⏱️ Method for the fundamental period T₁ (EN 1998-1 4.3.3.2.2): simplified Ct·H^¾, Rayleigh, or a given period.
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_dsl_record_derive::DslScalar, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub enum T1Method {
    Ct,
    Rayleigh,
    Given,
}

impl T1Method {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Ct => "ct",
            Self::Rayleigh => "rayleigh",
            Self::Given => "given",
        }
    }
}

/// ↔️ Non-structural element class for the damage-limitation drift limit (EN 1998-1 4.4.3.2).
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_dsl_record_derive::DslScalar, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub enum DriftLimitClass {
    Brittle,
    Ductile,
    Isolated,
}

/// 🏢 Building subject for EN 1998-1.
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub struct En1998Building {
    pub id: String,
    pub name: String,
    /// 🗓️ Plan dimension Lx [m] for accidental eccentricity (§4.3.2).
    #[dsl(unit = "m")]
    pub plan_width_m: f64,
    /// 📋️ Plan dimension Ly [m] for accidental eccentricity (§4.3.2).
    #[dsl(unit = "m")]
    pub plan_length_m: f64,
    #[dsl(table)]
    pub systems: Vec<En1998System>,
    #[dsl(table)]
    pub storeys: Vec<En1998Storey>,
    #[dsl(table)]
    pub members: Vec<En1998Member>,
    pub plan_regular: bool,
    pub elevation_regular: bool,
    pub t1_method: T1Method,
    pub t1_given_s: f64,
    pub ct: f64,
    pub drift_limit_class: DriftLimitClass,
    pub nu: f64,
    pub multiple_resisting_systems: bool,
    pub claims_simple_masonry: bool,
    pub masonry_wall_area_ratio: f64,
    pub accidental_eccentricity_ratio: f64,
    pub setback_ratio: f64,
    pub plan_envelope_gap_ratio: f64,
    pub joint_gap_m: f64,
    pub nonstructural_weight_n: f64,
    pub nonstructural_height_m: f64,
    pub nonstructural_period_s: f64,
    pub nonstructural_q: f64,
    pub nonstructural_resistance_n: f64,
    pub column_moment_sum_nm: f64,
    pub beam_moment_sum_nm: f64,
    pub overturning_base_x_m: f64,
    pub overturning_base_y_m: f64,
    pub tie_down_moment_nm: f64,
    /// 🪨 Stiffness basis of the entered gross storey stiffnesses (EN 1998-1 4.3.1(6)): the registry factor or the declared share below.
    pub storey_stiffness_basis: StiffnessBasis,
    /// 🔢 Declared effective share (0, 1] of the entered gross storey stiffnesses; used only when the basis is declared (1 = entered values are already effective).
    pub storey_stiffness_ratio: f64,
    /// 🧯 Importance factor γ_a of the non-structural element (EN 1998-1 4.3.5.3, unverified): 1.0 in general, at least 1.5 for life-safety systems and hazardous contents.
    pub nonstructural_gamma_a: f64,
    /// 🧭 Analysis method behind the seismic action effects of the building (EN 1998-1 4.3.3): lateral force, modal response spectrum, nonlinear static (pushover) or nonlinear time history; `derived` leaves the method unstated.
    pub analysis_method: AnalysisMethodChoice,
    /// 🧊 Structural model behind the seismic action effects (EN 1998-1 4.2.3.1, Table 4.1): two planar models, one per direction, or a spatial model; `unstated` while nothing is stated.
    pub structural_model: StructuralModel,
}

/// 🌉 Bridge subject for EN 1998-2.
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub struct En1998Bridge {
    pub id: String,
    /// ⏱️ Isolation period ratio T_isol/T_fixed (EN 1998-2).
    pub period_ratio: f64,
    /// 🔁️ Fundamental period T [s] for displacement / shear (EN 1998-2 §4.2).
    #[dsl(unit = "s")]
    pub fundamental_period_s: f64,
    #[dsl(unit = "N")]
    pub v_rd_n: f64,
    #[dsl(unit = "m")]
    pub bearing_d_rd_m: f64,
    /// ⌨️ Characteristic permanent action ΣG_k [N] (deck + self-weight).
    #[dsl(unit = "N")]
    pub permanent_gk_n: f64,
    #[dsl(table)]
    pub variables: Vec<En1998VariableAction>,
    pub pier_height_m: f64,
    pub pier_moment_rd_nm: f64,
    pub pier_shear_rd_n: f64,
    pub deck_length_m: f64,
    pub deck_ei_nm2: f64,
    pub importance_class: f64,
    pub vertical_period_s: f64,
    pub pier_cracked_inertia_ratio: f64,
    /// ↔️ Bearing offset displacement d_G + 0.5·d_T [m] from permanent, long-term and half the thermal actions (EN 1998-2 2.3.6.3), added to the seismic displacement.
    #[dsl(unit = "m")]
    pub bearing_offset_displacement_m: f64,
}

/// 🎯 Limit state of an existing-building assessment (EN 1998-3 2.1): NC, SD or DL.
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_dsl_record_derive::DslScalar, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub enum LimitState {
    Nc,
    Sd,
    Dl,
}

/// 🔤 AnalysisMethodChoice.
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_dsl_record_derive::DslScalar, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub enum AnalysisMethodChoice {
    Derived,
    Lf,
    Mrs,
    Pushover,
    Nlth,
}

impl AnalysisMethodChoice {
    /// 🔤 Wire token of the variant.
    pub const fn token(self) -> &'static str {
        match self {
            Self::Derived => "derived",
            Self::Lf => "lf",
            Self::Mrs => "mrs",
            Self::Pushover => "pushover",
            Self::Nlth => "nlth",
        }
    }
}

/// 🧊 Structural model behind the seismic action effects of a building (EN 1998-1 4.2.3.1, Table 4.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_dsl_record_derive::DslScalar, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub enum StructuralModel {
    Planar,
    Spatial,
    Unstated,
}

impl StructuralModel {
    /// 🔤 Wire token of the variant.
    pub const fn token(self) -> &'static str {
        match self {
            Self::Planar => "planar",
            Self::Spatial => "spatial",
            Self::Unstated => "unstated",
        }
    }
}

/// 🔍 Knowledge level KL1 to KL3 of an existing building (EN 1998-3 3.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_dsl_record_derive::DslScalar, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub enum KnowledgeLevel {
    Kl1,
    Kl2,
    Kl3,
}

/// 🔧 Retrofit assessment for EN 1998-3.
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub struct En1998Assessment {
    pub id: String,
    pub knowledge_level: KnowledgeLevel,
    /// 🎚️ EN 1998-3 limit state: nc | sd | dl (Table 2.1 + DE NA).
    pub limit_state: LimitState,
    /// 🪝️ Building id providing seismic demand (spectrum × mass model).
    pub supported_building_id: String,
    #[dsl(unit = "N")]
    pub r_k_n: f64,
    pub gamma_el: f64,
    pub chord_rotation_demand_rad: f64,
    pub chord_rotation_yield_rad: f64,
    pub chord_rotation_ultimate_rad: f64,
    pub section_depth_m: f64,
    pub section_width_m: f64,
    pub effective_depth_m: f64,
    pub shear_span_m: f64,
    pub axial_force_n: f64,
    pub tension_steel_area_m2: f64,
    pub compression_steel_area_m2: f64,
    pub bar_diameter_mm: f64,
    pub steel_yield_mpa: f64,
    pub concrete_strength_mpa: f64,
    pub stirrup_leg_area_m2: f64,
    pub stirrup_spacing_m: f64,
    pub stirrup_yield_mpa: f64,
    pub core_width_m: f64,
    pub core_depth_m: f64,
    pub restrained_bar_count: f64,
    pub restrained_bar_spacing_m: f64,
    pub diagonal_reinforcement_ratio: f64,
    pub shear_cracking_before_yield: f64,
    pub shear_force_demand_n: f64,
    /// 🧱 Area of the longitudinal reinforcement between the tension and the compression layer (side and web bars), counted with both end layers in the total longitudinal ratio rho_tot of the cyclic shear capacity (EN 1998-3 A.3.3); 0 = none.
    #[dsl(unit = "m2")]
    pub intermediate_steel_area_m2: f64,
    /// 🧭 Analysis method of the assessment (EN 1998-3 4.3): lateral force, modal response spectrum, nonlinear static (pushover) or nonlinear time history; gated by the knowledge level (Table 3.1); `derived` takes the method from the model (pushover when every storey has a shear resistance, else lateral force).
    pub analysis_method: AnalysisMethodChoice,
    /// 🔧 Yield chord rotation θ_y after the retrofit from a test, an approval or a separate calculation; it counts only with `retrofit_capacity_source`; 0 = none.
    pub retrofit_chord_rotation_yield_rad: f64,
    /// 🔧 Ultimate chord rotation θ_um after the retrofit from a test, an approval or a separate calculation; it counts only with `retrofit_capacity_source`; 0 = none.
    pub retrofit_chord_rotation_ultimate_rad: f64,
    /// 🧾 Source of the two chord rotations after the retrofit: test report, approval or calculation.
    pub retrofit_capacity_source: String,
}

/// 🫙 Silo for EN 1998-4.
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub struct En1998Silo {
    pub id: String,
    #[dsl(unit = "m")]
    pub height_m: f64,
    #[dsl(unit = "m")]
    pub radius_m: f64,
    /// ⛓️ Structure permanent action ΣG_k [N].
    #[dsl(unit = "N")]
    pub permanent_gk_n: f64,
    /// 📄️ Characteristic content action Q_k [N] at full fill.
    #[dsl(unit = "N")]
    pub content_qk_n: f64,
    /// 📦️ Content category for ψ₂ (typically E storage).
    pub content_category: ImposedCategory,
    /// 🪣️ Design filling ratio 0…1 (EN 1998-4).
    pub filling_ratio: f64,
    #[dsl(unit = "N")]
    pub n_rd_n: f64,
    #[dsl(unit = "N")]
    pub v_rd_n: f64,
    pub q_nominal: f64,
}

/// 🛢️ Tank for EN 1998-4.
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub struct En1998Tank {
    pub id: String,
    #[dsl(unit = "m")]
    pub height_m: f64,
    #[dsl(unit = "m")]
    pub radius_m: f64,
    /// 🕹️ Structure permanent action ΣG_k [N].
    #[dsl(unit = "N")]
    pub permanent_gk_n: f64,
    /// 🧾️ Characteristic content action Q_k [N] at full fill.
    #[dsl(unit = "N")]
    pub content_qk_n: f64,
    /// 📝️ Content category for ψ₂ (typically E storage / liquid).
    pub content_category: ImposedCategory,
    /// 🟦️ Design filling ratio 0…1 (EN 1998-4).
    pub filling_ratio: f64,
    #[dsl(unit = "N")]
    pub v_rd_n: f64,
    pub shell_strength_mpa: f64,
    pub shell_thickness_m: f64,
}

/// 🛢️ One documented constant-thickness steel tank wall course.
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub struct En1998TankShellSection {
    pub id: String,
    #[dsl(unit = "m")]
    pub bottom_m: f64,
    #[dsl(unit = "m")]
    pub top_m: f64,
    pub source: String,
    #[dsl(unit = "m")]
    pub radius_m: f64,
    #[dsl(unit = "m")]
    pub thickness_m: f64,
    #[dsl(unit = "Pa")]
    pub modulus_pa: f64,
    #[dsl(unit = "Pa")]
    pub yield_pa: f64,
    #[dsl(unit = "Pa")]
    pub min_pressure_pa: f64,
    #[dsl(unit = "Pa")]
    pub max_pressure_pa: f64,
    pub quality: String,
    #[dsl(unit = "Pa")]
    pub elastic_demand_pa: f64,
    #[dsl(unit = "Pa")]
    pub plastic_demand_pa: f64,
    pub elastic_coverage_source: String,
}

/// 📋️ A tank's documented steel shell section assessment.
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub struct En1998TankShellAssessment {
    pub id: String,
    pub tank_id: String,
    pub scope: String,
    #[dsl(unit = "m")]
    pub height_m: f64,
    pub roster_source: String,
    #[dsl(table)]
    pub sections: Vec<En1998TankShellSection>,
}

/// 🪨 Foundation for EN 1998-5.
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub struct En1998Foundation {
    pub id: String,
    /// 🤝️ Building id whose seismic base shear drives foundation demand (EN 1998-5 §5.3).
    pub supported_building_id: String,
    #[dsl(unit = "m2")]
    pub area_m2: f64,
    #[dsl(unit = "Pa")]
    pub p_rd_pa: f64,
    #[dsl(unit = "N")]
    pub passive_resistance_n: f64,
    pub k_foundation: f64,
    pub k_soil: f64,
    pub liq_n1_60: f64,
    pub liq_fines_percent: f64,
    pub liq_depth_m: f64,
    pub liq_water_depth_m: f64,
    pub liq_unit_weight_n_m3: f64,
    pub liq_magnitude: f64,
    pub liq_layer_thickness_m: f64,
    pub footing_width_m: f64,
    pub bearing_axial_n: f64,
    pub bearing_shear_n: f64,
    pub bearing_moment_nm: f64,
    pub bearing_n_max_n: f64,
    pub soil_friction_angle_deg: f64,
    pub pile_diameter_m: f64,
    pub pile_length_m: f64,
    pub pile_modulus_pa: f64,
    pub pile_subgrade_modulus_n_m3: f64,
    pub pile_head_shear_n: f64,
    pub pile_head_fixed: f64,
    pub pile_interface_depth_m: f64,
    pub pile_upper_vs_m_s: f64,
    pub pile_lower_vs_m_s: f64,
    pub pile_moment_rd_nm: f64,
    pub base_friction_angle_deg: f64,
    pub base_pore_pressure_pa: f64,
    /// ⬇️ Design axial force N_Ed [N] at the pile head; with the liquefied thickness it gives the buckling of the pile in liquefied soil (EN 1998-5 5.4.2).
    #[dsl(unit = "N")]
    pub pile_axial_load_n: f64,
}

/// 🧱 Retaining wall for EN 1998-5.
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub struct En1998RetainingWall {
    pub id: String,
    #[dsl(unit = "m")]
    pub height_m: f64,
    pub phi_deg: f64,
    pub soil_gamma: f64,
    pub r: f64,
    pub h_rd_n_per_m: f64,
    pub water_height_m: f64,
    pub saturated_gamma: f64,
    pub permeability_m_s: f64,
}

/// 🪨 Soil layer of a foundation ground profile for EN 1998-5 (layers of one foundation are ordered top to bottom by row position; see [EN 1998-5 Annex B](https://eur-lex.europa.eu/)).
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub struct En1998SoilLayer {
    pub id: String,
    pub foundation_id: String,
    #[dsl(unit = "m")]
    pub thickness_m: f64,
    pub unit_weight_n_m3: f64,
    pub shear_wave_velocity_m_s: f64,
    pub n1_60: f64,
    pub fines_percent: f64,
}

/// 🧱 Material of a floor diaphragm.
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_dsl_record_derive::DslScalar, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub enum DiaphragmMaterial {
    Concrete,
    Timber,
    SteelDeck,
}

/// 🧱 Horizontal diaphragm of one storey for EN 1998-1 4.4.2.5: in-plane shear and chord resistance against the transferred storey force (see [EN 1998-1](https://eur-lex.europa.eu/)).
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub struct En1998Diaphragm {
    pub id: String,
    pub building_id: String,
    pub storey_id: String,
    pub material: DiaphragmMaterial,
    #[dsl(unit = "m")]
    pub thickness_m: f64,
    pub span_m: f64,
    pub depth_m: f64,
    pub opening_width_m: f64,
    pub shear_strength_mpa: f64,
    pub chord_area_m2: f64,
    pub chord_strength_mpa: f64,
    pub gamma_d: f64,
}

/// 📈 Accelerogram record of a time-history set for EN 1998-1 3.2.3.1 (ground acceleration samples in m/s² at the constant step dt, scaled by the scale factor) (see [EN 1998-1](https://eur-lex.europa.eu/)).
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub struct En1998Accelerogram {
    pub id: String,
    pub building_id: String,
    pub label: String,
    pub samples: String,
    pub dt_s: f64,
    pub scale_factor: f64,
}

/// 🧱 Basis of the effective stiffness EI_eff of a bridge pier (EN 1998-2 2.3.6.1, Annex C): the declared cracked share of the bridge, or M_y/phi_y computed from the pier section by the fibre kernel.
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_dsl_record_derive::DslScalar, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub enum PierStiffnessBasis {
    Declared,
    Computed,
}

/// 🏛 Bridge pier for EN 1998-2: position along the deck, height, rectangular section, elastic modulus and the plastic hinge and shear resistances of capacity design (see [EN 1998-1](https://eur-lex.europa.eu/)).
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub struct En1998Pier {
    pub id: String,
    pub bridge_id: String,
    #[dsl(unit = "m")]
    pub x_m: f64,
    #[dsl(unit = "m")]
    pub height_m: f64,
    pub section_b_m: f64,
    pub section_h_m: f64,
    pub modulus_mpa: f64,
    pub moment_rd_nm: f64,
    pub shear_rd_n: f64,
    /// 🔩 Total longitudinal reinforcement ratio A_s/(b h) of the pier section for EI_eff = M_y/phi_y (EN 1998-2 2.3.6.1, Annex C); 0 = not given.
    pub reinforcement_ratio: f64,
    /// 📏 Distance [m] from the section edge to the centre of the outer longitudinal bars, for EI_eff = M_y/phi_y (EN 1998-2 Annex C); 0 = not given.
    #[dsl(unit = "m")]
    pub cover_m: f64,
    /// 🧱 Characteristic cylinder strength f_ck [MPa] of the pier concrete (EN 1992-1-1 Table 3.1) for EI_eff = M_y/phi_y; 0 = not given.
    pub concrete_fck_mpa: f64,
    /// ⛓️ Characteristic yield strength f_yk [MPa] of the longitudinal reinforcement for EI_eff = M_y/phi_y; 0 = not given.
    pub steel_fyk_mpa: f64,
    /// ⬇️ Axial load [N] of the pier under the seismic combination (compression positive) at which EI_eff = M_y/phi_y is evaluated.
    #[dsl(unit = "N")]
    pub axial_load_n: f64,
    /// 🧱 Basis of the effective pier stiffness (EN 1998-2 2.3.6.1): declared share or computed M_y/phi_y.
    pub stiffness_basis: PierStiffnessBasis,
}

/// ⚙ Bearing device type of a bridge bearing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, semio_framework_dsl_record_derive::DslScalar, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub enum BearingDevice {
    Fixed,
    Elastomeric,
    Sliding,
    Isolator,
}

/// 🛞 Bridge bearing for EN 1998-2: device type, horizontal stiffness, displacement capacity and the seat available for the deck support (see [EN 1998-1](https://eur-lex.europa.eu/)).
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub struct En1998Bearing {
    pub id: String,
    pub bridge_id: String,
    pub pier_id: String,
    pub device: BearingDevice,
    #[dsl(unit = "m")]
    pub x_m: f64,
    pub stiffness_n_per_m: f64,
    #[dsl(unit = "m")]
    pub d_rd_m: f64,
    #[dsl(unit = "m")]
    pub seat_length_m: f64,
    #[dsl(unit = "m")]
    pub min_support_length_m: f64,
    /// ↔️ Offset displacement d_G + 0.5·d_T [m] from permanent, long-term and half the thermal actions (EN 1998-2 2.3.6.3 and 7.6.2), added to the seismic displacement.
    #[dsl(unit = "m")]
    pub offset_displacement_m: f64,
}

/// 🔩 Beam-column joint of a ductile frame for EN 1998-1 4.4.2.3 (strong column, weak beam): the building, storey and member rows it joins, its plan position and the design flexural resistances of the columns and of the beams framing into it (see [EN 1998-1](https://eur-lex.europa.eu/)).
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub struct En1998Joint {
    pub id: String,
    pub building_id: String,
    pub storey_id: String,
    pub column_id: String,
    pub beam_id: String,
    #[dsl(unit = "m")]
    pub x_m: f64,
    #[dsl(unit = "m")]
    pub y_m: f64,
    pub column_moment_rd_nm: f64,
    pub beam_moment_rd_nm: f64,
}

/// 🗼 Tower / mast / chimney for EN 1998-6.
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub struct En1998Tower {
    pub id: String,
    #[dsl(unit = "m")]
    pub height_m: f64,
    pub m_rd_nm: f64,
    pub is_chimney: bool,
    pub q_nominal: f64,
    /// 🎬️ Characteristic permanent action ΣG_k [N].
    #[dsl(unit = "N")]
    pub permanent_gk_n: f64,
    pub correlated_occupancy: bool,
    #[dsl(table)]
    pub variables: Vec<En1998VariableAction>,
    pub ei_nm2: f64,
    pub base_rotational_stiffness_nm: f64,
}

/// 📍️ Persisted pose of one scene entity (`id` is the entity id; SI: m, rad). Entities without a placement follow the documented default layout.
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub struct En1998Placement {
    pub id: String,
    /// ↔️ Origin x [m].
    pub x: f64,
    /// ↕️ Origin y [m].
    pub y: f64,
    /// ⬆️ Origin z [m].
    pub z: f64,
    /// 🧭️ Yaw about +Z [rad].
    pub yaw: f64,
}

#[path = "../../🚪️io/🪶️sqlite/🦀️.rs"]
pub mod sqlite;

#[path = "../../🚪️io/🪞️records/🦀️.rs"]
mod records;

impl EnGroundType {
    /// 🔤 Ground type letter A to E of EN 1998-1 Table 3.1.
    pub const fn letter(self) -> char {
        match self {
            Self::A => 'A',
            Self::B => 'B',
            Self::C => 'C',
            Self::D => 'D',
            Self::E => 'E',
        }
    }
}

impl LimitState {
    /// 🔤 Lower-case key `nc`, `sd` or `dl` of the limit state.
    pub const fn token(self) -> &'static str {
        match self {
            Self::Nc => "nc",
            Self::Sd => "sd",
            Self::Dl => "dl",
        }
    }
}

impl AnalysisDirection {
    /// 🔤 Lower-case key `x` or `y` of the plan direction.
    pub const fn token(self) -> &'static str {
        match self {
            Self::X => "x",
            Self::Y => "y",
        }
    }
}

/// 🛞 Seismic isolation system of a bridge or building: bilinear hysteresis (strength Q_d, post-yield stiffness K_d, yield displacement d_y) and the displacement capacity of the devices (EN 1998-2 7.6, EN 1998-1 10).
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub struct En1998IsolationSystem {
    pub id: String,
    pub bridge_id: String,
    pub building_id: String,
    pub strength_n: f64,
    pub stiffness_n_per_m: f64,
    pub yield_displacement_m: f64,
    pub capacity_m: f64,
    /// ↔️ Offset displacement d_G + 0.5·d_T [m] from permanent, long-term and half the thermal actions (EN 1998-2 2.3.6.3 and 7.6.2), added to the seismic displacement.
    pub offset_displacement_m: f64,
}

/// 🪨 Circular footing under a bridge pier for the soil-structure interaction of the pier base (EN 1998-2 5.8, EN 1998-5 Annex C): radius and the soil shear-wave velocity, unit weight and Poisson ratio.
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub struct En1998PierBase {
    pub id: String,
    pub bridge_id: String,
    pub pier_id: String,
    pub radius_m: f64,
    pub soil_vs_m_s: f64,
    pub soil_unit_weight_n_m3: f64,
    pub poisson_ratio: f64,
}

/// 🔩 Local ductility detailing of one critical region of an RC beam or column (EN 1998-1 5.4.3, 5.5.3): section, confined core, hoops and restrained bars.
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "test-support"), serde(rename_all = "camelCase"))]
#[value(rename_all = "camelCase")]
pub struct En1998CriticalRegion {
    pub id: String,
    pub building_id: String,
    pub member_id: String,
    pub section_width_m: f64,
    pub section_depth_m: f64,
    pub clear_length_m: f64,
    pub hooped_length_m: f64,
    pub core_width_m: f64,
    pub core_depth_m: f64,
    pub axial_force_n: f64,
    pub concrete_design_strength_mpa: f64,
    pub steel_design_yield_mpa: f64,
    pub hoop_design_yield_mpa: f64,
    pub longitudinal_steel_area_m2: f64,
    pub longitudinal_bar_diameter_m: f64,
    pub longitudinal_bar_max_diameter_m: f64,
    pub hoop_diameter_m: f64,
    pub hoop_spacing_m: f64,
    pub hoop_legs_x: f64,
    pub hoop_legs_y: f64,
    pub restrained_bar_count: f64,
    pub restrained_bar_spacing_m: f64,
}
