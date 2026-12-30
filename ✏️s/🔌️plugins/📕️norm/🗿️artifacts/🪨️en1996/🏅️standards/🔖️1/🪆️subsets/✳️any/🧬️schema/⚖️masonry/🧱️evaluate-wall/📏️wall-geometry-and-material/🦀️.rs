//! 📏️ Wall geometry and material phases: the wall paths, the slenderness and the material conformance of the wall evaluation. See [`super`].

use super::*;

/// 🔖️ Registry ids (`ndp.en1996.*`) the checks of this evaluator rest on, by data flow: the slenderness cites the restraint factor and the limit, the stiffening wall rule only for walls held on three or four sides and the 0.3 floor of ρ₃ only on three sides; the material conformance cites its own rules and the bed-joint cells it read; the bond overlap cites the execution rule; the geometric fit of openings and members rests on no parameter.
const OVERLAP: &[&str] = &["ndp.en1996.m70.execution"];
const CONFORMANCE: &[&str] = &["ndp.en1996.m01.conformance"];

/// 🔖️ The registry ids behind the slenderness of one wall.
fn slenderness_ndps(wall: &MasonryWall) -> Vec<&'static str> {
    let mut ids = vec!["ndp.en1996.m10.rho2", "ndp.en1996.m11.limit"];
    if wall.support_sides >= 3 {
        ids.push("ndp.en1996.m10.stiffener");
    }
    if wall.support_sides == 3 {
        ids.push("ndp.en1996.m11.beta-floor");
    }
    ids
}

/// 🗺 The wall field paths and the derived geometry the wall evaluation phases share.
pub(super) struct WallBasics {
    pub(super) path_t: String,
    pub(super) path_support: String,
    pub(super) path_fb: String,
    pub(super) path_mortar: String,
    pub(super) path_mortar_f: String,
    pub(super) path_unit_h: String,
    pub(super) lambda: f64,
    pub(super) a: f64,
    pub(super) t: f64,
}

/// 📏 Resolves the wall field paths, the slenderness, the area and the thickness.
pub(super) fn wall_paths_and_basics(annex: AnnexChoice, wall: &MasonryWall) -> WallBasics {
    WallBasics {
        path_t: wall_path(wall, "thicknessM"),
        path_support: wall_path(wall, "supportSides"),
        path_fb: wall_path(wall, "fBPa"),
        path_mortar: wall_path(wall, "mortarClass"),
        path_mortar_f: wall_path(wall, "mortarStrengthPa"),
        path_unit_h: wall_path(wall, "unitHeightM"),
        lambda: slenderness(annex, wall),
        a: area_m2(wall),
        t: wall.thickness_m,
    }
}

/// 📐 Slenderness limit h_ef/t_ef of load-bearing walls (registry row `ndp.en1996.limit.slenderness`, unverified).
pub(super) fn slenderness_limit() -> f64 {
    normative_limit(&["slenderness"])
}

/// 📐 Checks the slenderness of the wall.
pub(super) fn check_slenderness(
    annex: AnnexChoice,
    wall: &MasonryWall,
    out: &mut Vec<CheckResult>,
    path_t: &str,
    path_support: &str,
    lambda: f64,
    t: f64,
) {
    let (limit, reads) = semio_s_plugin_norm_compliance::record_ndp_reads(slenderness_limit);
    let (held, held_length) = governing_restraint(annex, wall);
    let (held_en, held_de) = if held == wall.support_sides {
        Default::default()
    } else {
        (
            format!("Only {held} held edges count over {held_length:.2} m, because the wall is long or an opening frees an edge (EN 1996-1-1 5.5.1.2). "),
            format!("Nur {held} gehaltene Ränder zählen auf {} m, weil die Wand lang ist oder eine Öffnung einen Rand frei macht (EN 1996-1-1 5.5.1.2). ", semio_s_plugin_norm_compliance::german_number(format_args!("{held_length:.2}"))),
        )
    };
    let mut b = CheckResult::assess(
        format!("en1996.5.5.1.slenderness.{}", wall.id),
        "EN 1996-1-1",
        clause("EN 1996-1-1", "§5.5.1", "5.5.1"),
        wall_subject(wall, path_t),
        loc(&format!("Slenderness λ ≤ {limit:.0}"), &format!("Schlankheit λ ≤ {limit:.0}")),
    )
    .utilization(Quantity::new(QuantityKind::Dimensionless, lambda), Quantity::new(QuantityKind::Dimensionless, limit))
    .annex(annex)
    .explanation(loc(
        &format!("{held_en}λ=h_ef/t_ef={lambda:.2} with ρ_n={:.3}, ρ₂={:.2}, ℓ_ef={:.3} m.{}", h_ef_m(annex, wall) / wall.height_m.max(1e-6), rho_2(annex, wall), effective_length_m(wall), if rho_2(annex, wall) < 1.0 { " The floors are taken as concrete; below timber floors ρ₂ is 1.0 (EN 1996-1-1 5.5.1.2(11))." } else { "" }),
        &format!("{held_de}λ=h_ef/t_ef={} mit ρ_n={}, ρ₂={}, ℓ_ef={} m.{}", semio_s_plugin_norm_compliance::german_number(format_args!("{lambda:.2}")), semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", h_ef_m(annex, wall) / wall.height_m.max(1e-6))), semio_s_plugin_norm_compliance::german_number(format_args!("{:.2}", rho_2(annex, wall))), semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", effective_length_m(wall))), if rho_2(annex, wall) < 1.0 { " Die Decken gelten als Betondecken; unter Holzdecken ist ρ₂ 1,0 (EN 1996-1-1 5.5.1.2(11))." } else { "" }),
    ));
    if lambda > limit {
        b = b.remedy(Remedy::at_least(
            wall_subject(wall, path_t),
            Quantity::length_m(t),
            Quantity::length_m(ceil_to(h_ef_m(annex, wall) / limit, 1e-3)),
            loc(&format!("Increase thickness so λ ≤ {limit:.0}."), &format!("Dicke erhöhen, damit λ ≤ {limit:.0}.")),
        ));
        if wall.support_sides < 4 && slenderness(annex, &MasonryWall { support_sides: 4, ..wall.clone() }) < lambda {
            b = b.remedy(Remedy::exactly(
                wall_subject(wall, path_support),
                Quantity::new(QuantityKind::Dimensionless, wall.support_sides as f64),
                Quantity::new(QuantityKind::Dimensionless, 4.0),
                loc("Increase to 4-sided support.", "Auf 4-seitige Halterung erhöhen."),
            ));
        }
    }
    out.push(b.ndps(&slenderness_ndps(wall)).ndps(&reads).build());
}

/// 🧱 Checks the material conformance of unit, mortar and bed joint.
pub(super) fn check_material_conformance(
    annex: AnnexChoice,
    wall: &MasonryWall,
    out: &mut Vec<CheckResult>,
    path_fb: &str,
    path_mortar_f: &str,
    _path_unit_h: &str,
) {
    let (c, reads) = semio_s_plugin_norm_compliance::record_ndp_reads(|| material_conformance(wall));
    let u = c.utilization();
    let class_fm = wall.mortar_class.f_m_mpa();
    let figures = [c.mortar, c.dimension.max(c.aspect), c.joint, c.strength].map(|figure| format!("{figure:.2}"));
    let text = |names: [&str; 4], figures: &[String; 4]| format!("{}.", names.iter().zip(figures).map(|(name, figure)| format!("{name} {figure}")).collect::<Vec<_>>().join("; "));
    let mut b = CheckResult::assess(
        format!("en1996.3.1.material.{}", wall.id),
        "EN 1996-1-1",
        clause("EN 1996-1-1", "§3.1", "3.1"),
        wall_subject(wall, path_mortar_f),
        loc("Unit/mortar conformance (DE NA)", "Stein/Mörtel-Konformität (DE NA)"),
    )
    .utilization(Quantity::new(QuantityKind::Dimensionless, u), Quantity::new(QuantityKind::Dimensionless, 1.0))
    .annex(annex)
    .explanation(loc(
        &text(["Mortar f_m deviation/15 % of class", "unit dimension/aspect", "bed joint", "unit strength"], &figures),
        &text(["Mörtel f_m Abweichung/15 % der Klasse", "Steinabmessung/Schlankheit", "Lagerfuge", "Steindruckfestigkeit"], &figures.each_ref().map(semio_s_plugin_norm_compliance::german_number)),
    ));
    if u > 1.0 {
        let path_joint = wall_path(wall, "bedJointThicknessM");
        let path_unit_w = wall_path(wall, "unitWidthM");
        let path_unit_h = wall_path(wall, "unitHeightM");
        let fb = wall.f_b_pa;
        if c.mortar > 1.0 {
            b = b.remedy(Remedy::exactly(
                wall_subject(wall, path_mortar_f),
                Quantity::new(QuantityKind::Stress, wall.mortar_strength_pa),
                Quantity::new(QuantityKind::Stress, class_fm * 1e6),
                loc("Align the mortar strength f_m with the mortar class.", "Mörtelfestigkeit f_m an die Mörtelklasse anpassen."),
            ));
        }
        if c.strength > 1.0 {
            b = b.remedy(if fb < c.fb_range.0 {
                Remedy::at_least(wall_subject(wall, path_fb), Quantity::new(QuantityKind::Stress, fb), Quantity::new(QuantityKind::Stress, c.fb_range.0), loc("Raise unit strength f_b into the admissible range.", "f_b in den zulässigen Bereich anheben."))
            } else {
                Remedy::at_most(wall_subject(wall, path_fb), Quantity::new(QuantityKind::Stress, fb), Quantity::new(QuantityKind::Stress, c.fb_range.1), loc("Lower unit strength f_b into the admissible range.", "f_b in den zulässigen Bereich senken."))
            });
        }
        if c.dimension > 1.0 {
            b = b.remedy(Remedy::at_least(
                wall_subject(wall, &path_unit_w),
                Quantity::length_m(wall.unit_width_m),
                Quantity::length_m(0.09),
                loc("Widen the unit to at least 90 mm.", "Stein auf mindestens 90 mm verbreitern."),
            ));
        }
        if c.aspect > 1.0 {
            b = b.remedy(Remedy::at_most(
                wall_subject(wall, &path_unit_h),
                Quantity::length_m(wall.unit_height_m),
                Quantity::length_m(floor_to(2.5 * wall.unit_width_m - 1e-3, 1e-3)),
                loc("Lower the unit so that h/w < 2.5 for group 2.", "Stein so niedriger wählen, dass h/b < 2,5 für Gruppe 2."),
            ));
        }
        if c.joint > 1.0 {
            let t_joint = wall.bed_joint_thickness_m;
            b = b.remedy(if t_joint > c.joint_range.1 {
                Remedy::at_most(wall_subject(wall, &path_joint), Quantity::length_m(t_joint), Quantity::length_m(c.joint_range.1), loc("Reduce the bed joint into the admissible range.", "Lagerfuge in den zulässigen Bereich verringern."))
            } else {
                Remedy::at_least(wall_subject(wall, &path_joint), Quantity::length_m(t_joint), Quantity::length_m(c.joint_range.0), loc("Increase the bed joint into the admissible range.", "Lagerfuge in den zulässigen Bereich vergrößern."))
            });
        }
    }
    out.push(b.ndps(CONFORMANCE).ndps(&reads).build());
}

/// 🧱 Checks the running-bond overlap l_u/2 ≥ max(0.4 h_u, 45 mm) and the entered geometry: a unit no wider than the wall, every opening within the wall height and every member within the wall length.
pub(super) fn check_unit_and_opening_fit(annex: AnnexChoice, wall: &MasonryWall, out: &mut Vec<CheckResult>) {
    let t = wall.thickness_m;
    let (overlap_need, reads) = semio_s_plugin_norm_compliance::record_ndp_reads(|| (normative_limit(&["overlap", "ratio"]) * wall.unit_height_m).max(normative_limit(&["overlap", "min"])));
    let overlap_u = overlap_need / (wall.unit_length_m / 2.0).max(1e-9);
    let path_w = wall_path(wall, "unitWidthM");
    let path_l = wall_path(wall, "unitLengthM");
    let mut b = CheckResult::assess(
        format!("en1996.8.1.5.unit-fit.{}", wall.id),
        "EN 1996-1-1",
        clause("EN 1996-1-1", "§8.1.5", "8.1.5"),
        wall_subject(wall, &path_l),
        loc("Units overlap in the running bond", "Steine überbinden im Läuferverband"),
    )
    .utilization(Quantity::new(QuantityKind::Dimensionless, overlap_u), Quantity::new(QuantityKind::Dimensionless, 1.0))
    .annex(annex)
    .explanation(loc(
        &format!("overlap need {overlap_need:.3} m over l_u/2={:.3} m ⇒ {overlap_u:.3}.", wall.unit_length_m / 2.0),
        &format!("Überbindung erforderlich {} m bei l_u/2={} m ⇒ {}.", semio_s_plugin_norm_compliance::german_number(format_args!("{overlap_need:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", wall.unit_length_m / 2.0)), semio_s_plugin_norm_compliance::german_number(format_args!("{overlap_u:.3}"))),
    ));
    if overlap_u > 1.0 {
        b = b.remedy(Remedy::at_least(wall_subject(wall, &path_l), Quantity::length_m(wall.unit_length_m), Quantity::length_m(ceil_to(2.0 * overlap_need, 1e-3)), loc("Use a longer unit for the running-bond overlap.", "Längeren Stein für die Überbindung wählen.")));
    }
    out.push(b.ndps(OVERLAP).ndps(&reads).build());
    if wall.unit_width_m > t + LENGTH_SLACK_M {
        out.push(
            CheckResult::assess(format!("en1996.input.unitWidthM.{}", wall.id), "EN 1996-1-1", clause("EN 1996-1-1", "§8.1", "8.1"), wall_subject(wall, &path_w), loc("Unit is no wider than the wall", "Stein ist nicht breiter als die Wand"))
                .evidence_only(CheckStatus::Fail)
                .annex(annex)
                .explanation(loc(&format!("The unit width of {:.3} m exceeds the wall thickness {t:.3} m.", wall.unit_width_m), &format!("Die Steinbreite von {} m ist größer als die Wanddicke {} m.", semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", wall.unit_width_m)), semio_s_plugin_norm_compliance::german_number(format_args!("{t:.3}")))))
                .remedy(Remedy::at_most(wall_subject(wall, &path_w), Quantity::length_m(wall.unit_width_m), Quantity::length_m(t), loc("Use a unit no wider than the wall.", "Stein höchstens so breit wie die Wand wählen.")))
                .build(),
        );
    }
    for o in &wall.openings {
        let path_sill = format!("walls[id={}].openings[id={}].sillHeightM", wall.id, o.id);
        let path_h = format!("walls[id={}].openings[id={}].heightM", wall.id, o.id);
        let top = o.sill_height_m + o.height_m;
        let fits = top <= wall.height_m + LENGTH_SLACK_M;
        let row = CheckResult::assess(
            format!("en1996.5.4.opening.{}.{}", wall.id, o.id),
            "EN 1996-1-1",
            clause("EN 1996-1-1", "§5.4", "5.4"),
            wall_subject(wall, &path_sill),
            loc("Opening fits the wall height", "Öffnung passt in die Wandhöhe"),
        );
        let mut bo = entered(row, Quantity::length_m(top), fits).annex(annex).explanation(loc(&format!("sill + height = {top:.3} m of {:.3} m.", wall.height_m), &format!("Brüstung + Höhe = {} m von {} m.", semio_s_plugin_norm_compliance::german_number(format_args!("{top:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", wall.height_m)))));
        if !fits {
            bo = bo
                .remedy(Remedy::at_most(wall_subject(wall, &path_sill), Quantity::length_m(o.sill_height_m), Quantity::length_m(floor_to((wall.height_m - o.height_m).max(0.0), 1e-3)), loc("Lower the sill.", "Brüstung absenken.")))
                .remedy(Remedy::at_most(wall_subject(wall, &path_h), Quantity::length_m(o.height_m), Quantity::length_m(floor_to((wall.height_m - o.sill_height_m).max(0.0), 1e-3)), loc("Reduce the opening height.", "Öffnungshöhe verringern.")));
        }
        out.push(bo.build());
    }
    let extents = wall
        .openings
        .iter()
        .map(|o| ("openings", o.id.as_str(), o.position_m, o.position_m, o.width_m))
        .chain(wall.piers.iter().map(|p| ("piers", p.id.as_str(), p.position_m, p.position_m, p.width_m)))
        .chain(wall.lintels.iter().map(|x| ("lintels", x.id.as_str(), x.position_m, x.position_m - x.bearing_length_m, x.span_m + 2.0 * x.bearing_length_m)))
        .chain(wall.confined.iter().map(|c| ("confined", c.id.as_str(), c.position_m, c.position_m - 0.5 * c.width_m, c.width_m)));
    for (coll, id, pos, start, width) in extents {
        let path = format!("walls[id={}].{coll}[id={id}].positionM", wall.id);
        let end = start + width;
        let (before, beyond) = (start < -LENGTH_SLACK_M, end > wall.length_m + LENGTH_SLACK_M);
        let row = CheckResult::assess(
            format!("en1996.5.4.extent.{}.{coll}.{id}", wall.id),
            "EN 1996-1-1",
            clause("EN 1996-1-1", "§5.4", "5.4"),
            wall_subject(wall, &path),
            loc("Member lies within the wall length", "Bauteil liegt innerhalb der Wandlänge"),
        );
        let mut be = entered(row, Quantity::length_m(end), !before && !beyond).annex(annex).explanation(loc(&format!("x from {start:.3} m to {end:.3} m of l = {:.3} m.", wall.length_m), &format!("x von {} m bis {} m bei l = {} m.", semio_s_plugin_norm_compliance::german_number(format_args!("{start:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{end:.3}")), semio_s_plugin_norm_compliance::german_number(format_args!("{:.3}", wall.length_m)))));
        if before {
            be = be.remedy(Remedy::at_least(wall_subject(wall, &path), Quantity::length_m(pos), Quantity::length_m(pos - start), loc("Move the member into the wall.", "Bauteil in die Wand verschieben.")));
        } else if beyond {
            be = be.remedy(Remedy::at_most(wall_subject(wall, &path), Quantity::length_m(pos), Quantity::length_m(floor_to((pos - (end - wall.length_m)).max(0.0), 1e-3)), loc("Move the member into the wall.", "Bauteil in die Wand verschieben.")));
        }
        out.push(be.build());
    }
    check_load_places(annex, wall, out);
}

/// 📍️ Names every concentrated load that does not stand on the wall: its bearing beyond a wall end is an input error, a load above an opening stays open, because the masonry below it that the check counts is not there.
fn check_load_places(annex: AnnexChoice, wall: &MasonryWall, out: &mut Vec<CheckResult>) {
    let number = |value: f64| semio_s_plugin_norm_compliance::german_number(format_args!("{value:.3}"));
    for lc in &wall.load_cases {
        for c in &lc.concentrated {
            let (start, end) = (c.position_m - 0.5 * c.bearing_length_m, c.position_m + 0.5 * c.bearing_length_m);
            let outside = start < -LENGTH_SLACK_M || end > wall.length_m + LENGTH_SLACK_M;
            let above = wall.openings.iter().find(|o| end > o.position_m + LENGTH_SLACK_M && start < o.position_m + o.width_m - LENGTH_SLACK_M);
            let (status, reason, action) = match above {
                _ if outside => (
                    CheckStatus::Fail,
                    loc(&format!("The load bears from x = {start:.3} m to {end:.3} m, but the wall ends at 0 and {:.3} m.", wall.length_m), &format!("Die Last liegt von x = {} m bis {} m auf, die Wand endet aber bei 0 und {} m.", number(start), number(end), number(wall.length_m))),
                    loc("Move the load onto the wall.", "Die Last auf die Wand verschieben."),
                ),
                Some(o) if c.force_n > 0.0 => (
                    CheckStatus::UnverifiedBasis,
                    loc(&format!("The load bears from x = {start:.3} m to {end:.3} m above opening {}: the lintel carries it to the sides, and no check verifies the lintel or the masonry beside it for this load.", o.id), &format!("Die Last liegt von x = {} m bis {} m über Öffnung {}: Der Sturz trägt sie zur Seite, und kein Nachweis erfasst Sturz und Mauerwerk daneben unter dieser Last.", number(start), number(end), o.id)),
                    loc("Move the load beside the opening, or verify the lintel and its bearings separately.", "Die Last neben die Öffnung verschieben oder Sturz und Auflager gesondert nachweisen."),
                ),
                _ => continue,
            };
            let subject = wall_subject(wall, &concentrated_path(wall, lc, &c.id, "positionM"));
            out.push(CheckResult::assess(format!("en1996.6.1.3.place.{}.{}.{}", wall.id, lc.id, c.id), "EN 1996-1-1", clause("EN 1996-1-1", "§6.1.3", "6.1.3"), subject.clone(), loc("Concentrated load stands on the wall", "Einzellast steht auf der Wand")).evidence_only(status).annex(annex).explanation(reason).remedy(Remedy::advisory(subject, action)).build());
        }
    }
}
