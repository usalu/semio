//! 📐️ ISO 16757-2 geometry graph, solids, ports, spaces, placement.

use semio_s_artifact_norm_iso16757_checks_common::{Section, ALL_FACETS, assess, assess_minimum, copy, fail, inform, na, pass, q_dim, q_len, q_vol, keys, subject, controlled_ordinal};
use semio_s_plugin_norm_compliance::{CheckReport, CheckResult, CheckStatus, LocalizedCopy, Remedy, RemedyBound, SubjectRef};
use semio_s_artifact_norm_iso16757_model::part_2::{GeometryCatalogue, GeometryNode, GeometryObject, SpaceKind};
use semio_s_artifact_norm_iso16757_model::part_2::solid::{bounding_box_within, solid_volume_within, within_model, Effort, SolidError, MAX_CATALOGUE_NODES, MAX_COORDINATE_M, MAX_SHAPE_DEPTH, MAX_SHAPE_NODES};
use semio_s_artifact_norm_iso16757_model::part_2::space_envelopes::{contains_box, envelope_volume};
use semio_s_artifact_norm_iso16757_checks_common::entries::{named, open};
use semio_s_artifact_norm_iso16757_model::part_2::words as part_2_words;
use semio_s_artifact_norm_iso16757_checks_common::part_libraries::part_2 as helpers;
use semio_s_artifact_norm_iso16757_checks_common::words::{entry, place_note};
use semio_s_artifact_norm_iso16757_model::Iso16757Snapshot;
use std::collections::{BTreeSet, HashSet};

#[path = "📦️overall-space/🦀️.rs"]
mod overall_space;
use overall_space::check_overall_space;
use semio_s_artifact_norm_iso16757_model::part_2::bound_dimensions::{bound_differences, difference_note, geometry_users, BoundDifference};

/// 🔗️ An explanation followed by the note about bound dimensions, if there is one.
fn with_note(explanation: LocalizedCopy, note: &LocalizedCopy) -> LocalizedCopy {
    if note.en.is_empty() { explanation } else { copy(format!("{} {}", explanation.en, note.en), format!("{} {}", explanation.de, note.de)) }
}

/// 📏️ The dimensions of each Part 2 primitive; each is greater than 0.
const PRIMITIVE_DIMENSIONS: &[(&str, &[&str])] = &[("box", &["width", "height", "depth"]), ("cylinder", &["radius", "height"]), ("sphere", &["radius"])];

/// 📏️ The label of a dimension of a primitive.
fn dimension_label(name: &str, kind: &str) -> LocalizedCopy {
    let ((dimension, abmessung), (body, body_de)) = (part_2_words::dimension(name).unwrap_or((name, name)), part_2_words::primitive(kind).unwrap_or((kind, kind)));
    copy(format!("Dimension '{dimension}' of a {body}"), format!("Maß '{abmessung}' eines Körpers '{body_de}'"))
}

/// 📏️ The German word of a dimension, its key where there is none.
fn dimension_word(name: &str) -> &str {
    part_2_words::dimension(name).map_or(name, |(_, de)| de)
}

/// 🕳️ The dimensions of the primitives of one shape that are not entered, referenced shapes apart.
fn blank_dimensions(id: &str, shape: &GeometryNode) -> Vec<SubjectRef> {
    let mut blank = Vec::new();
    let mut pending = vec![(format!("geometry.objects.{id}.shape"), shape)];
    while let Some((path, node)) = pending.pop() {
        match node {
            GeometryNode::Primitive { kind, parameters } => {
                let expected = PRIMITIVE_DIMENSIONS.iter().find(|(name, _)| name == kind).map_or(&[][..], |(_, dimensions)| *dimensions);
                blank.extend(expected.iter().filter(|name| parameters.get(**name) == Some(&0.0)).map(|name| SubjectRef::new(id, format!("{path}.parameters.{name}"), dimension_label(name, kind))));
            }
            GeometryNode::Transform { child, .. } => pending.push((format!("{path}.child"), &**child)),
            GeometryNode::Boolean { children, .. } => pending.extend(children.iter().enumerate().rev().map(|(index, child)| (format!("{path}.children[{index}]"), child))),
            GeometryNode::Reference { .. } => {}
        }
    }
    blank
}

/// ➖️ The entered negative dimensions of the primitives of one shape with their values, referenced shapes apart.
fn negative_dimensions(id: &str, shape: &GeometryNode) -> Vec<(SubjectRef, f64)> {
    let mut found = Vec::new();
    let mut pending = vec![(format!("geometry.objects.{id}.shape"), shape)];
    while let Some((path, node)) = pending.pop() {
        match node {
            GeometryNode::Primitive { kind, parameters } => found.extend(parameters.iter().filter(|(_, value)| **value < 0.0).map(|(name, value)| (SubjectRef::new(id, format!("{path}.parameters.{name}"), dimension_label(name, kind)), *value))),
            GeometryNode::Transform { child, .. } => pending.push((format!("{path}.child"), &**child)),
            GeometryNode::Boolean { children, .. } => pending.extend(children.iter().enumerate().rev().map(|(index, child)| (format!("{path}.children[{index}]"), child))),
            GeometryNode::Reference { .. } => {}
        }
    }
    found
}

/// 🧮️ The sections of Part 2 in report order.
pub const SECTIONS: &[Section] = &[
    Section { id: "ports-primitives-spaces", reads: ALL_FACETS, run: |d, r| check_ports_primitives_and_spaces(d, r) },
    Section { id: "geometry-objects", reads: ALL_FACETS, run: |d, r| check_geometry_objects(d, r) },
];

/// 📐️ The geometry graph, solids, ports, spaces, surfaces and parameter bindings of every object and their roll-up.
fn check_geometry_objects(doc: &Iso16757Snapshot, report: &mut CheckReport) {
    let geometry = &doc.geometry;
    if geometry.objects.is_empty() {
        report.push(na(
            "iso16757.2.geometry",
            "2",
            "5",
            subject("geometry", "geometry", "Geometry catalogue", "Geometriekatalog"),
            copy("Geometry objects", "Geometrieobjekte"),
            copy("Geometry catalogue contains no objects.", "Geometriekatalog enthält keine Objekte."),
        ));
        return;
    }

    let mut graph_fail = 0u32;
    let mut volume_fail = 0u32;
    let mut port_fail = 0u32;
    let mut binding_fail = 0u32;
    let mut objects_ok = 0u32;
    let mut effort = Effort::catalogue();
    let users = geometry_users(doc);
    let mut differing: Vec<(Vec<BoundDifference>, LocalizedCopy)> = Vec::new();

    for (id, obj) in geometry.objects.iter() {
        check_geometry_graph_validity(geometry, id, obj, report, &mut graph_fail);
        let drawn = users.get(id.as_str()).map_or(&[][..], Vec::as_slice);
        let differences = bound_differences(doc, id, obj, drawn);
        let note = difference_note(&differences).map_or_else(|| copy("", ""), |(en, de)| copy(en, de));
        check_overall_space(doc, id, obj, drawn, &note, report, &mut effort);
        check_geometry_shape_and_volume(geometry, id, obj, &note, report, &mut effort, &mut graph_fail, &mut volume_fail, &mut objects_ok);
        check_geometry_ports_and_bindings(doc, id, obj, report, &mut port_fail, &mut binding_fail);
        differing.push((differences, note));
    }

    for (id, obj) in geometry.objects.iter() {
        for surface in &obj.surfaces {
            let dx = surface.bounds.max[0] - surface.bounds.min[0];
            let dy = surface.bounds.max[1] - surface.bounds.min[1];
            let dz = surface.bounds.max[2] - surface.bounds.min[2];
            let named = !surface.purpose.trim().is_empty();
            let extents = [dx, dy, dz];
            let ok = named && extents.iter().all(|extent| *extent >= 0.0) && extents.iter().filter(|extent| **extent > 0.0).count() >= 2;
            if ok {
                report.push(pass(
                    format!("iso16757.2.5.4.surface.{id}.{}", surface.id),
                    "2",
                    "5.4",
                    subject(&surface.id, format!("geometry.objects.{id}.surfaces[id={}]", surface.id), &surface.id, &surface.id),
                    copy("Semantic surface", "Semantische Fläche"),
                    copy(
                        format!("Surface '{}' on '{id}' declares purpose '{}' and extends along at least two axes.", surface.id, surface.purpose),
                        format!("Fläche '{}' an '{id}' deklariert Zweck '{}' und erstreckt sich über mindestens zwei Achsen.", surface.id, surface.purpose),
                    ),
                ));
            } else {
                report.push(fail(
                    format!("iso16757.2.5.4.surface.{id}.{}", surface.id),
                    "2",
                    "5.4",
                    subject(&surface.id, format!("geometry.objects.{id}.surfaces[id={}].{}", surface.id, if named { "bounds" } else { "purpose" }), &surface.id, &surface.id),
                    copy("Semantic surface", "Semantische Fläche"),
                    copy(
                        format!("Surface '{}' on '{id}' lacks a purpose or positive extents along at least two axes, or a lower bound exceeds the upper one.", surface.id),
                        format!("Fläche '{}' an '{id}' fehlen der Zweck oder positive Abmessungen in mindestens zwei Achsen, oder eine untere Grenze liegt über der oberen.", surface.id),
                    ),
                    vec![Remedy {
                        target: subject(&surface.id, format!("geometry.objects.{id}.surfaces[id={}].{}", surface.id, if named { "bounds" } else { "purpose" }), &surface.id, &surface.id),
                        current: q_dim(0.0),
                        required: q_dim(1.0),
                        bound: RemedyBound::OneOf,
                        options: if named { Vec::new() } else { vec!["installation".into(), "maintenance".into(), "connection".into()] },
                        action: copy(
                            format!("Set purpose of surface '{}' to a semantic role and give its bounds positive extents along two axes.", surface.id),
                            format!("Zweck der Fläche '{}' auf eine semantische Rolle setzen und den Grenzen positive Ausdehnungen in zwei Achsen geben.", surface.id),
                        ),
                        applicable: !named,
                    }],
                ));
            }
        }
    }

    for ((id, obj), (differences, note)) in geometry.objects.iter().zip(&differing) {
        if let Some(shape) = &obj.shape {
            match bounding_box_within(shape, geometry, &mut effort) {
                Ok(_) if !differences.is_empty() => {
                    let field = subject(id, format!("geometry.objects.{id}.parameterBindings.{}", differences[0].parameter), "Parameter binding", "Parameterbindung");
                    let name = named(&field);
                    report.push(assess(
                        format!("iso16757.2.6.2.substitute.{id}"),
                        "2",
                        "6.5",
                        field.clone(),
                        copy("Parameter substitution", "Parameterersetzung"),
                        copy(format!("{}: {} The row is neither passed nor failed.", name.en, note.en), format!("{}: {} Die Zeile gilt weder als erfüllt noch als nicht erfüllt.", name.de, note.de)),
                        CheckStatus::UnverifiedBasis,
                        q_dim(0.0),
                        q_dim(0.0),
                        vec![Remedy::advisory(field, copy("Enter the dimension the property gives, or bind the dimension to the property that means it.", "Das Maß eingeben, das die Eigenschaft ergibt, oder das Maß an die Eigenschaft binden, die es meint."))],
                    ));
                }
                Ok(_) => {
                    report.push(pass(
                        format!("iso16757.2.6.2.substitute.{id}"),
                        "2",
                        "6.5",
                        subject(id, format!("geometry.objects.{id}.parameterBindings"), id, id),
                        copy("Parameter substitution", "Parameterersetzung"),
                        copy(
                            format!("Parameter substitution for '{id}' yields an evaluable geometry graph."),
                            format!("Parameterersetzung für '{id}' liefert einen auswertbaren Geometriegraphen."),
                        ),
                    ));
                }
                Err(SolidError::OutsideModel) => report.push(outside_model(format!("iso16757.2.6.2.substitute.{id}"), "6.5", id, copy("Parameter substitution", "Parameterersetzung"))),
                Err(SolidError::UnknownKind) => report.push(uncomputed_primitive(format!("iso16757.2.6.2.substitute.{id}"), "6.5", subject(id, format!("geometry.objects.{id}.shape"), id, id), copy("Parameter substitution", "Parameterersetzung"))),
                Err(error) => {
                    let (en, de) = error.words();
                    report.push(fail(
                        format!("iso16757.2.6.2.substitute.{id}"),
                        "2",
                        "6.5",
                        subject(id, format!("geometry.objects.{id}.parameterBindings"), id, id),
                        copy("Parameter substitution", "Parameterersetzung"),
                        copy(
                            format!("Parameter substitution for '{id}' failed: {en}."),
                            format!("Parameterersetzung für '{id}' fehlgeschlagen: {de}."),
                        ),
                        vec![Remedy {
                            target: subject(id, format!("geometry.objects.{id}.parameterBindings"), id, id),
                            current: q_dim(0.0),
                            required: q_dim(1.0),
                            bound: RemedyBound::OneOf,
                            options: Vec::new(),
                            action: copy(
                                format!("Complete the parameter bindings of '{id}' with numbers, so that every dimension has a value."),
                                format!("Die Parameterbindungen von '{id}' mit Zahlen vervollständigen, damit jedes Maß einen Wert hat."),
                            ),
                            applicable: true,
                        }],
                    ));
                }
            }
        }
    }

    if graph_fail == 0 && volume_fail == 0 && port_fail == 0 && binding_fail == 0 {
            }
}

/// 🧩️ An open row for a shape with a primitive this application does not compute.
fn uncomputed_primitive(id: String, section: &str, target: SubjectRef, title: LocalizedCopy) -> CheckResult {
    assess(
        id,
        "2",
        section,
        target.clone(),
        title,
        copy(
            "The shape has a primitive other than box, cylinder and sphere. ISO 16757-2 allows more, this application does not compute them, so the row is neither passed nor failed.",
            "Die Form hat ein anderes Primitiv als Quader, Zylinder und Kugel. ISO 16757-2 lässt weitere zu, diese Anwendung berechnet sie nicht, die Zeile gilt weder als erfüllt noch als nicht erfüllt.",
        ),
        CheckStatus::UnverifiedBasis,
        q_dim(0.0),
        q_dim(0.0),
        vec![Remedy::advisory(target, copy("Model the shape with boxes, cylinders or spheres to compute it.", "Die Form mit Quadern, Zylindern oder Kugeln modellieren, um sie zu berechnen."))],
    )
}

/// 🚧️ An open row for a shape beyond the limits this application resolves; ISO 16757-2 gives no such limits.
fn outside_model(id: String, section: &str, object: &str, title: LocalizedCopy) -> CheckResult {
    let target = subject(object, format!("geometry.objects.{object}.shape"), object, object);
    let kilometres = MAX_COORDINATE_M / 1000.0;
    assess(
        id,
        "2",
        section,
        target.clone(),
        title,
        copy(
            format!("The shape of '{object}' is outside the range of our model: more than {MAX_SHAPE_NODES} nodes with every reference resolved or {MAX_CATALOGUE_NODES} in the whole catalogue, more than {MAX_SHAPE_DEPTH} levels, a dimension or shift above {kilometres} km, or an overlap too complex to integrate. These limits belong to this application, not to ISO 16757-2, so the row is neither passed nor failed."),
            format!("Die Form von '{object}' liegt außerhalb des Bereichs unseres Modells: mehr als {MAX_SHAPE_NODES} Knoten mit allen aufgelösten Verweisen oder {MAX_CATALOGUE_NODES} im ganzen Katalog, mehr als {MAX_SHAPE_DEPTH} Ebenen, ein Maß oder eine Verschiebung über {kilometres} km oder eine zu aufwendige Überschneidung. Diese Grenzen gehören zu dieser Anwendung, nicht zu ISO 16757-2, die Zeile gilt weder als erfüllt noch als nicht erfüllt."),
        ),
        CheckStatus::UnverifiedBasis,
        q_dim(0.0),
        q_dim(0.0),
        vec![Remedy::advisory(target, copy("Simplify the shape or its references.", "Die Form oder ihre Verweise vereinfachen."))],
    )
}

/// 🧱️ Validates the geometry graph of one object and counts a failure.
fn check_geometry_graph_validity(
    geometry: &semio_s_artifact_norm_iso16757_model::part_2::GeometryCatalogue,
    id: &str,
    obj: &semio_s_artifact_norm_iso16757_model::part_2::GeometryObject,
    report: &mut CheckReport,
    graph_fail: &mut u32,
) {
    let mut visited = HashSet::new();
    let issues = helpers::validate_geometry_graph(obj, geometry, &mut visited);
    if !issues.is_empty() {
        *graph_fail += 1;
        for issue in issues {
            let ((code, at), (en, de)) = (issue.code(), issue.words());
            report.push(fail(
                format!("iso16757.2.6.1.graph.{id}.{code}.{at}"),
                "2",
                "6.1",
                subject(id, format!("geometry.objects.{id}"), id, id),
                copy("Geometry graph validity", "Gültigkeit des Geometriegraphen"),
                copy(
                    format!("The geometry graph of '{id}' is not valid: {en}."),
                    format!("Der Geometriegraph von '{id}' ist nicht gültig: {de}."),
                ),
                vec![Remedy {
                    target: subject(id, format!("geometry.objects.{id}.shape"), id, id),
                    current: q_dim(0.0),
                    required: q_dim(1.0),
                    options: Vec::new(),
                    bound: RemedyBound::OneOf,
                    action: copy(
                        format!("Point the reference in '{id}' to an existing geometry object or complete the parameter bindings."),
                        format!("Den Verweis in '{id}' auf ein vorhandenes Geometrieobjekt richten oder Parameterbindungen vervollständigen."),
                    ),
                    applicable: true,
                }],
            ));
        }
    }
}

/// 🪵️ Checks the bounding box, volume, space and graph of one geometry object.
fn check_geometry_shape_and_volume(
    geometry: &semio_s_artifact_norm_iso16757_model::part_2::GeometryCatalogue,
    id: &str,
    obj: &semio_s_artifact_norm_iso16757_model::part_2::GeometryObject,
    note: &LocalizedCopy,
    report: &mut CheckReport,
    effort: &mut Effort,
    graph_fail: &mut u32,
    volume_fail: &mut u32,
    objects_ok: &mut u32,
) {
    match &obj.shape {
        Some(shape) => match bounding_box_within(shape, geometry, effort).and_then(|bbox| solid_volume_within(shape, geometry, effort).map(|volume| (bbox, volume.volume_m3))) {
            Ok((bbox, volume)) => {
                let dx = bbox.max[0] - bbox.min[0];
                let dy = bbox.max[1] - bbox.min[1];
                let dz = bbox.max[2] - bbox.min[2];
                let negative = negative_dimensions(id, shape);
                if !negative.is_empty() || volume <= 0.0 || dx <= 0.0 || dy <= 0.0 || dz <= 0.0 {
                    *volume_fail += 1;
                    report.push(assess(
                        format!("iso16757.2.7.1.volume.{id}"),
                        "2",
                        "5.1",
                        subject(id, format!("geometry.objects.{id}.shape"), id, id),
                        copy("Closed solid positive volume", "Geschlossener Körper mit positivem Volumen"),
                        copy(
                            format!("Geometry '{id}' solid volume is {volume:.6} m³ (extents {dx:.4}×{dy:.4}×{dz:.4} m). The volume and every dimension must be greater than 0."),
                            format!("Geometrie '{id}' hat Körpervolumen {} m³ (Abmessungen {}×{}×{} m). Das Volumen und jedes Maß müssen größer als 0 sein.", semio_s_plugin_norm_compliance::german_number(format_args!("{volume:.6}")), semio_s_plugin_norm_compliance::german_number(format_args!("{dx:.4}")), semio_s_plugin_norm_compliance::german_number(format_args!("{dy:.4}")), semio_s_plugin_norm_compliance::german_number(format_args!("{dz:.4}"))),
                        ),
                        CheckStatus::Fail,
                        q_vol(volume.max(0.0)),
                        q_vol(1e-9),
                        if let [(field, value)] = &negative[..] {
                            vec![Remedy::at_least(field.clone(), q_len(*value), q_len(-value), copy("Enter the dimension as a positive number.", "Das Maß als positive Zahl eingeben."))]
                        } else {
                            let target = negative.first().map_or_else(|| subject(id, format!("geometry.objects.{id}.shape"), id, id), |(field, _)| field.clone());
                            vec![Remedy::advisory(target, copy(format!("Enter every dimension of '{id}' greater than 0."), format!("Jedes Maß von '{id}' größer als 0 eingeben.")))]
                        },
                    ));
                } else {
                    let blank = blank_dimensions(id, shape);
                    if blank.is_empty() {
                        *objects_ok += 1;
                    }
                    report.push(if !blank.is_empty() { open(format!("iso16757.2.7.1.volume.{id}"), "2", "5.1", copy("Closed solid positive volume", "Geschlossener Körper mit positivem Volumen"), &blank) } else { assess(
                        format!("iso16757.2.7.1.volume.{id}"),
                        "2",
                        "5.1",
                        subject(id, format!("geometry.objects.{id}.shape"), id, id),
                        copy("Closed solid positive volume", "Geschlossener Körper mit positivem Volumen"),
                        with_note(copy(
                            format!("Geometry '{id}' solid volume is {volume:.6} m³."),
                            format!("Geometrie '{id}' hat Körpervolumen {} m³.", semio_s_plugin_norm_compliance::german_number(format_args!("{volume:.6}"))),
                        ), note),
                        CheckStatus::Pass,
                        q_vol(volume),
                        q_vol(volume),
                        Vec::new(),
                    ) });
                }

                if let Some(install) = obj.spaces.iter().find(|s| s.kind == SpaceKind::Installation) {
                    let gaps = |axis: usize| [bbox.min[axis] - install.bounds.min[axis], install.bounds.max[axis] - bbox.max[axis]];
                    let gap = (0..3).flat_map(gaps).fold(f64::INFINITY, f64::min);
                    report.push(inform(
                        format!("iso16757.2.5.3.5.clearance.{id}"),
                        "2",
                        "5.3.5",
                        subject(id, format!("geometry.objects.{id}.spaces[id={}].bounds", install.id), id, id),
                        copy("Installation clearance", "Einbaufreiraum"),
                        with_note(copy(
                            format!("Installation space '{}' leaves {gap:.3} m on the narrowest side of '{id}'; below 0 the product reaches beyond it. ISO 16757-2 §5.3.5 names the space without a value, so nothing is compared.", install.id),
                            format!("Der Montageraum '{}' lässt an der engsten Seite von '{id}' {} m frei; unter 0 ragt das Produkt darüber hinaus. ISO 16757-2 §5.3.5 nennt den Raum ohne Wert, es wird daher nichts verglichen.", install.id, semio_s_plugin_norm_compliance::german_number(format_args!("{gap:.3}"))),
                        ), note),
                        q_len(gap),
                    ));
                }
            }
            Err(SolidError::OutsideModel) => {
                *volume_fail += 1;
                report.push(outside_model(format!("iso16757.2.7.1.volume.{id}"), "5.1", id, copy("Closed solid positive volume", "Geschlossener Körper mit positivem Volumen")));
            }
            Err(SolidError::UnknownKind) => {
                *volume_fail += 1;
                report.push(uncomputed_primitive(format!("iso16757.2.7.1.bbox.{id}"), "6.1", subject(id, format!("geometry.objects.{id}.shape"), id, id), copy("Bounding box evaluation", "Berechnung des Begrenzungsquaders")));
            }
            Err(error) => {
                let (en, de) = error.words();
                *volume_fail += 1;
                report.push(fail(
                    format!("iso16757.2.7.1.bbox.{id}"),
                    "2",
                    "6.1",
                    subject(id, format!("geometry.objects.{id}.shape"), id, id),
                    copy("Bounding box evaluation", "Berechnung des Begrenzungsquaders"),
                    copy(format!("The bounding box of '{id}' cannot be computed: {en}."), format!("Der Begrenzungsquader von '{id}' ist nicht berechenbar: {de}.")),
                    vec![Remedy {
                        target: subject(id, format!("geometry.objects.{id}.shape"), id, id),
                        current: q_dim(0.0),
                        required: q_dim(1.0),
                        bound: RemedyBound::OneOf,
                        options: Vec::new(),
                        action: copy(
                            format!("Enter every dimension of the body of '{id}' (for a box the width, height and depth, each greater than 0)."),
                            format!("Jedes Maß des Körpers von '{id}' eingeben (beim Quader Breite, Höhe und Tiefe, jeweils größer als 0)."),
                        ),
                        applicable: true,
                    }],
                ));
            }
        },
        None => {
            report.push(fail(
                format!("iso16757.2.6.1.shape.{id}"),
                "2",
                "5.1",
                subject(id, format!("geometry.objects.{id}.shape"), id, id),
                copy("Geometry shape present", "Geometrieform vorhanden"),
                copy(format!("Geometry object '{id}' has no shape."), format!("Geometrieobjekt '{id}' hat keine Form."),),
                vec![Remedy {
                    target: subject(id, format!("geometry.objects.{id}.shape"), id, id),
                    current: q_dim(0.0),
                    required: q_dim(1.0),
                    bound: RemedyBound::OneOf,
                    options: Vec::new(),
                    action: copy(
                        format!("Give the geometry object '{id}' a shape, for example a box."),
                        format!("Der Geometrie '{id}' eine Form zuweisen, zum Beispiel einen Quader."),
                    ),
                    applicable: true,
                }],
            ));
            *graph_fail += 1;
        }
    }
}

/// 🔩️ Checks the ports and the parameter bindings of one geometry object.
fn check_geometry_ports_and_bindings(
    doc: &Iso16757Snapshot,
    id: &str,
    obj: &semio_s_artifact_norm_iso16757_model::part_2::GeometryObject,
    report: &mut CheckReport,
    port_fail: &mut u32,
    binding_fail: &mut u32,
) {
    if obj.ports.is_empty() {
        *port_fail += 1;
        report.push(assess(
            format!("iso16757.2.5.4.ports.{id}"), "2", "5.5",
            subject(id, format!("geometry.objects.{id}.ports"), id, id),
            copy("Connection ports", "Anschlusspunkte"),
            copy("No ports are declared; whether this product needs ports is not established.", "Es sind keine Anschlüsse deklariert; ob dieses Produkt Anschlüsse benötigt, ist nicht nachgewiesen."),
            CheckStatus::UnverifiedBasis, q_dim(0.0), q_dim(0.0), Vec::new(),
        ));
    }

    for (param, binding) in obj.parameter_bindings.iter() {
        if binding.trim().is_empty() {
            *binding_fail += 1;
            report.push(fail(
                format!("iso16757.2.6.2.binding.{id}.{param}"),
                "2",
                "6.5",
                subject(id, format!("geometry.objects.{id}.parameterBindings.{param}"), id, id),
                copy("Geometry parameter binding", "Geometrie-Parameterbindung"),
                copy(
                    format!("Parameter binding '{param}' on '{id}' is empty."),
                    format!("Parameterbindung '{}' an '{id}' ist leer.", dimension_word(param)),
                ),
                vec![Remedy {
                    target: subject(id, format!("geometry.objects.{id}.parameterBindings.{param}"), id, id),
                    current: q_dim(0.0),
                    required: q_dim(1.0),
                    bound: RemedyBound::OneOf,
                    options: doc.catalogue.property_definitions.iter().map(|d| d.id.clone()).collect(),
                    action: copy(
                        format!("Bind '{param}' to a property definition of the catalogue."),
                        format!("'{}' an eine Eigenschaftsdefinition des Katalogs binden.", dimension_word(param)),
                    ),
                    applicable: true,
                }],
            ));
        } else if doc.catalogue.property_definitions.iter().all(|d| d.id != *binding) {
            *binding_fail += 1;
            report.push(fail(
                format!("iso16757.2.6.2.binding.{id}.{param}"),
                "2",
                "6.5",
                subject(id, format!("geometry.objects.{id}.parameterBindings.{param}"), id, id),
                copy("Geometry parameter binding", "Geometrie-Parameterbindung"),
                copy(
                    format!("Parameter '{param}' on '{id}' binds to unknown property '{binding}'."),
                    format!("Parameter '{}' an '{id}' bindet unbekannte Eigenschaft '{binding}'.", dimension_word(param)),
                ),
                vec![Remedy::one_of(
                    subject(id, format!("geometry.objects.{id}.parameterBindings.{param}"), id, id),
                    doc.catalogue.property_definitions.iter().map(|d| d.id.clone()).collect(),
                    copy(
                        format!("Bind '{param}' to an existing property definition."),
                        format!("'{}' an eine vorhandene Eigenschaftsdefinition binden.", dimension_word(param)),
                    ),
                )],
            ));
        }
    }
}

/// 📐️ Part 2 §5.3, §5.5 and §7.1 — space envelopes, ports, and primitive registry completeness.
fn check_ports_primitives_and_spaces(doc: &Iso16757Snapshot, report: &mut CheckReport) {
    for (id, obj) in doc.geometry.objects.iter() {
        check_object_id_and_spaces(report, id, obj);
        check_object_ports(report, id, obj);
    }
    for prim in &doc.geometry.primitive_registry {
        let expected = PRIMITIVE_DIMENSIONS.iter().find(|(k, _)| *k == prim.id.as_str()).map(|(_, p)| *p);
        match expected {
            Some(params) => {
                let ok = prim.parameters.iter().map(|s| s.as_str()).collect::<HashSet<_>>() == params.iter().copied().collect::<HashSet<_>>();
                if ok {
                    report.push(assess(
                        format!("iso16757.2.5.1.primitive.{}", prim.id),
                        "2",
                        "7.1",
                        subject(&prim.id, format!("geometry.primitiveRegistry[id={}].parameters", prim.id), &prim.id, &prim.id),
                        copy("Primitive parameter set", "Primitiv-Parametersatz"),
                        copy(
                            format!("Primitive '{}' declares the Part 2 parameters with the keys {}.", prim.id, keys(&prim.parameters)),
                            format!("Primitiv '{}' deklariert die Teil-2-Parameter mit den Schlüsseln {}.", prim.id, keys(&prim.parameters)),
                        ),
                        CheckStatus::Pass,
                        q_dim(1.0),
                        q_dim(1.0),
                        Vec::new(),
                    ));
                } else {
                    let absent: Vec<&str> = params.iter().copied().filter(|name| prim.parameters.iter().all(|entered| entered != name)).collect();
                    let wrong: Vec<usize> = (0..prim.parameters.len()).filter(|index| !params.contains(&prim.parameters[*index].as_str())).collect();
                    let remedy = match (absent.as_slice(), wrong.as_slice()) {
                        ([name], [index]) => Remedy::one_of(
                            subject(&prim.id, format!("geometry.primitiveRegistry[id={}].parameters[{index}]", prim.id), &prim.id, &prim.id),
                            vec![(*name).to_owned()],
                            copy(format!("Rename the parameter with the key `{}` to `{name}`.", prim.parameters[*index]), format!("Den Parameter mit dem Schlüssel `{}` in `{name}` umbenennen.", prim.parameters[*index])),
                        ),
                        _ => Remedy::advisory(
                            subject(&prim.id, format!("geometry.primitiveRegistry[id={}].parameters", prim.id), &prim.id, &prim.id),
                            copy(format!("Enter exactly the parameters with the keys {}.", keys(params)), format!("Genau die Parameter mit den Schlüsseln {} eingeben.", keys(params))),
                        ),
                    };
                    report.push(fail(
                        format!("iso16757.2.5.1.primitive.{}", prim.id),
                        "2",
                        "7.1",
                        subject(&prim.id, format!("geometry.primitiveRegistry[id={}].parameters", prim.id), &prim.id, &prim.id),
                        copy("Primitive parameter set", "Primitiv-Parametersatz"),
                        copy(
                            format!("Primitive '{}' has the parameters with the keys {} and must have {}.", prim.id, keys(&prim.parameters), keys(params)),
                            format!("Primitiv '{}' hat die Parameter mit den Schlüsseln {} und muss {} haben.", prim.id, keys(&prim.parameters), keys(params)),
                        ),
                        vec![remedy],
                    ));
                }
            }
            None => {
                report.push(assess(
                    format!("iso16757.2.5.1.primitive.{}", prim.id),
                    "2",
                    "7.1",
                    subject(&prim.id, format!("geometry.primitiveRegistry[id={}].id", prim.id), &prim.id, &prim.id),
                    copy("Primitive kind", "Primitivart"),
                    copy(
                        format!("This application computes box, cylinder and sphere, not '{}'. ISO 16757-2 allows more primitives, so the entry is neither passed nor failed.", prim.id),
                        format!("Diese Anwendung berechnet Quader, Zylinder und Kugel, nicht '{}'. ISO 16757-2 lässt weitere Primitive zu, der Eintrag gilt weder als erfüllt noch als nicht erfüllt.", prim.id),
                    ),
                    CheckStatus::UnverifiedBasis,
                    q_dim(0.0),
                    q_dim(0.0),
                    vec![Remedy::one_of(
                        subject(&prim.id, format!("geometry.primitiveRegistry[id={}].id", prim.id), &prim.id, &prim.id),
                        vec!["box".into(), "cylinder".into(), "sphere".into()],
                        copy("Use a primitive this application computes.", "Ein Primitiv verwenden, das diese Anwendung berechnet."),
                    )],
                ));
            }
        }
    }
}

/// 🪪️ The identifiers of one geometry object, its spaces, surfaces and ports that are not entered.
fn blank_object_ids(id: &str, obj: &GeometryObject) -> Vec<SubjectRef> {
    let own = [id, obj.id.as_str()].into_iter().find(|name| name.trim().is_empty()).map(|_| subject(id, format!("geometry.objects.{id}.id"), "Identifier of the geometry object", "Kennung des Geometrieobjekts"));
    let spaces = obj.spaces.iter().enumerate().map(|(index, space)| (format!("spaces[{index}]"), &space.id, ("a space", "eines Raums")));
    let surfaces = obj.surfaces.iter().enumerate().map(|(index, surface)| (format!("surfaces[{index}]"), &surface.id, ("a surface", "einer Fläche")));
    let ports = obj.ports.iter().enumerate().map(|(index, port)| (format!("ports[{index}]"), &port.id, ("a port", "eines Anschlusses")));
    let parts = spaces.chain(surfaces).chain(ports).filter(|(_, name, _)| name.trim().is_empty());
    own.into_iter().chain(parts.map(|(part, _, (en, de))| subject(id, format!("geometry.objects.{id}.{part}.id"), format!("Identifier of {en}"), format!("Kennung {de}")))).collect()
}

/// ⚙️ Checks the id of one geometry object and the ids and envelopes of its spaces.
fn check_object_id_and_spaces(report: &mut CheckReport, id: &String, obj: &semio_s_artifact_norm_iso16757_model::part_2::GeometryObject) {
    let blank = blank_object_ids(id, obj);
    let mismatched = obj.id != *id && !id.trim().is_empty() && !obj.id.trim().is_empty();
    if !mismatched && !blank.is_empty() {
        report.push(open(format!("iso16757.2.5.1.objectId.{id}"), "2", "5", copy("Geometry object id", "Geometrieobjekt-Id"), &blank));
    } else if mismatched {
        report.push(fail(
            format!("iso16757.2.5.1.objectId.{id}"),
            "2",
            "5",
            subject(id, format!("geometry.objects.{id}.id"), id, id),
            copy("Geometry object id", "Geometrieobjekt-Id"),
            copy(
                format!("The geometry object listed under '{id}' has the identifier '{}'. Both must be the same.", obj.id),
                format!("Der Schlüssel '{id}' im Geometriekatalog stimmt nicht mit der Kennung '{}' des Objekts überein.", obj.id),
            ),
            vec![Remedy {
                target: subject(id, format!("geometry.objects.{id}.id"), id, id),
                current: q_dim(0.0),
                required: q_dim(1.0),
                bound: RemedyBound::OneOf,
                options: vec![id.clone()],
                action: copy(format!("Set the identifier of the geometry object to '{id}'."), format!("Die Kennung des Geometrieobjekts auf '{id}' setzen.")),
                applicable: true,
            }],
        ));
    } else {
        report.push(assess(
            format!("iso16757.2.5.1.objectId.{id}"),
            "2",
            "5",
            subject(id, format!("geometry.objects.{id}.id"), id, id),
            copy("Geometry object id", "Geometrieobjekt-Id"),
            copy(
                format!("Geometry object '{id}' id matches its catalogue key."),
                format!("Geometrieobjekt '{id}' Id stimmt mit dem Katalogschlüssel überein."),
            ),
            CheckStatus::Pass,
            q_dim(1.0),
            q_dim(1.0),
            Vec::new(),
        ));
    }
    let mut space_ids = HashSet::new();
    for space in &obj.spaces {
        if !space_ids.insert(space.id.clone()) {
            report.push(fail(
                format!("iso16757.2.5.3.5.spaceId.{id}.{}", space.id),
                "2",
                "5.3",
                subject(id, format!("geometry.objects.{id}.spaces[id={}].id", space.id), id, id),
                copy("Space id uniqueness", "Raum-Id-Eindeutigkeit"),
                copy(
                    format!("Duplicate space id '{}' on geometry '{id}'.", space.id),
                    format!("Doppelte Raum-Id '{}' an Geometrie '{id}'.", space.id),
                ),
                vec![Remedy {
                    target: subject(id, format!("geometry.objects.{id}.spaces[id={}].id", space.id), id, id),
                    current: q_dim(0.0),
                    required: q_dim(1.0),
                    bound: RemedyBound::OneOf,
                    options: vec![format!("{}-b", space.id)],
                    action: copy("Rename the duplicate space id.", "Doppelte Raum-Id umbenennen."),
                    applicable: true,
                }],
            ));
        }
        let Some(vol) = envelope_volume(space.bounds.min, space.bounds.max) else {
            report.push(fail(
                format!("iso16757.2.5.3.5.spaceVolume.{id}.{}", space.id),
                "2",
                "5.3",
                subject(id, format!("geometry.objects.{id}.spaces[id={}].bounds.max", space.id), id, id),
                copy("Space envelope volume", "Raumhüllvolumen"),
                copy(
                    format!("Space '{}' on '{id}' needs finite bounds and positive extent along all three axes.", space.id),
                    format!("Raum '{}' an '{id}' benötigt endliche Grenzen und positive Ausdehnungen in allen drei Achsen.", space.id),
                ),
                vec![Remedy {
                    target: subject(id, format!("geometry.objects.{id}.spaces[id={}].bounds", space.id), id, id),
                    current: q_dim(0.0),
                    required: q_dim(1.0),
                    bound: RemedyBound::OneOf,
                    options: Vec::new(),
                    action: copy("Set finite minimum and maximum coordinates with positive extent along each axis.", "Endliche Minimal- und Maximalkoordinaten mit positiver Ausdehnung in jeder Achse festlegen."),
                    applicable: false,
                }],
            ));
            continue;
        };

        report.push(assess(
            format!("iso16757.2.5.3.5.spaceVolume.{id}.{}", space.id),
            "2",
            "5.3",
            subject(id, format!("geometry.objects.{id}.spaces[id={}].bounds.max", space.id), id, id),
            copy("Space envelope volume", "Raumhüllvolumen"),
            copy(
                format!("Space '{}' on '{id}' envelope volume is {vol:.6} m³.", space.id),
                format!("Raum '{}' an '{id}' Hüllvolumen ist {} m³.", space.id, semio_s_plugin_norm_compliance::german_number(format_args!("{vol:.6}"))),
            ),
            CheckStatus::Pass,
            q_vol(vol),
            q_vol(vol),
            Vec::new(),
        ));
    }
}

/// 🧲️ Checks the media, types and primitive parameters of the ports of one geometry object.
fn check_object_ports(report: &mut CheckReport, id: &str, obj: &semio_s_artifact_norm_iso16757_model::part_2::GeometryObject) {
    for port in &obj.ports {
        let medium = port.medium.trim();
        let port_type = port.port_type.trim();
        if medium.is_empty() {
            report.push(fail(
                format!("iso16757.2.6.1.portMedium.{id}.{}", port.id),
                "2",
                "5.5",
                subject(id, format!("geometry.objects.{id}.ports[id={}].medium", port.id), id, id),
                copy("Port medium", "Anschlussmedium"),
                copy(
                    format!("The medium of port '{}' must not be empty (Part 2 §5.5).", port.id),
                    format!("Das Medium des Anschlusses '{}' darf nicht leer sein (Teil 2 §5.5).", port.id),
                ),
                vec![Remedy::one_of(
                    subject(id, format!("geometry.objects.{id}.ports[id={}].medium", port.id), id, id),
                    ["water", "air", "oil", "steam", "glycol", "refrigerant", "other"].map(String::from).to_vec(),
                    copy("Set port medium to a declared MEP medium.", "Anschlussmedium auf ein deklariertes TGA-Medium setzen."),
                )],
            ));
        } else {
            let score = controlled_ordinal(medium, &["water", "air", "oil", "steam", "glycol", "refrigerant", "other"]);
            let (label, place) = (entry(semio_s_artifact_norm_iso16757_model::part_2::words::medium(medium), medium), place_note(score));
            report.push(assess(
                format!("iso16757.2.6.1.portMedium.{id}.{}", port.id),
                "2",
                "5.5",
                subject(id, format!("geometry.objects.{id}.ports[id={}].medium", port.id), id, id),
                copy("Port medium", "Anschlussmedium"),
                copy(
                    format!("The medium of port '{}' is {}.{}", port.id, label.en, place.en),
                    format!("Das Medium des Anschlusses '{}' ist {}.{}", port.id, label.de, place.de),
                ),
                CheckStatus::Pass,
                q_dim(score),
                q_dim(1.0),
                Vec::new(),
            ));
        }
        if port_type.is_empty() {
            report.push(fail(
                format!("iso16757.2.6.1.portType.{id}.{}", port.id),
                "2",
                "5.5",
                subject(id, format!("geometry.objects.{id}.ports[id={}].portType", port.id), id, id),
                copy("Port type", "Anschlussart"),
                copy(
                    format!("The type of port '{}' must not be empty (Part 2 §5.5).", port.id),
                    format!("Die Art des Anschlusses '{}' darf nicht leer sein (Teil 2 §5.5).", port.id),
                ),
                vec![Remedy::one_of(
                    subject(id, format!("geometry.objects.{id}.ports[id={}].portType", port.id), id, id),
                    vec!["inlet".into(), "outlet".into(), "inOutlet".into()],
                    copy("Choose the type of the port: inlet, outlet, or inlet and outlet.", "Die Art des Anschlusses wählen: Eintritt, Austritt oder Ein- und Austritt."),
                )],
            ));
        } else {
            let score = controlled_ordinal(port_type, &["inlet", "outlet", "inOutlet", "sensor", "other"]);
            let (label, place) = (entry(semio_s_artifact_norm_iso16757_model::part_2::words::port_type(port_type), port_type), place_note(score));
            report.push(assess(
                format!("iso16757.2.6.1.portType.{id}.{}", port.id),
                "2",
                "5.5",
                subject(id, format!("geometry.objects.{id}.ports[id={}].portType", port.id), id, id),
                copy("Port type", "Anschlussart"),
                copy(
                    format!("The type of port '{}' is {}.{}", port.id, label.en, place.en),
                    format!("Die Art des Anschlusses '{}' ist {}.{}", port.id, label.de, place.de),
                ),
                CheckStatus::Pass,
                q_dim(score),
                q_dim(1.0),
                Vec::new(),
            ));
        }
        let placed = subject(id, format!("geometry.objects.{id}.ports[id={}]", port.id), id, id);
        let (placement_id, placement_title) = (format!("iso16757.5.5.portPlacement.{id}.{}", port.id), copy("Port position and direction", "Anschlussposition und -richtung"));
        report.push(if port_placement_valid(port.position, port.direction) {
            let length = port.direction.iter().fold(0.0f64, |length, value| length.hypot(*value));
            assess_minimum(placement_id, "5", "5.5", placed, placement_title,
                copy(
                    format!("The recorded position is finite and the direction has the length {length}, which is greater than 0. Separate symbolic and shape placements are not established by this check."),
                    format!("Die erfasste Position ist endlich und die Richtung hat die Länge {}, also mehr als 0. Getrennte symbolische und Formpositionen werden durch diese Prüfung nicht nachgewiesen.", semio_s_plugin_norm_compliance::german_number(length)),
                ),
                q_dim(length), q_dim(0.0), Vec::new())
        } else {
            let explanation = copy("The port position must be finite and its direction finite and nonzero.", "Die Anschlussposition muss endlich und ihre Richtung endlich und ungleich null sein.");
            assess(placement_id, "5", "5.5", placed.clone(), placement_title, explanation.clone(), CheckStatus::Fail, q_dim(0.0), q_dim(1.0), vec![Remedy::advisory(placed, explanation)])
        });
        if port.medium.trim().is_empty() || port.port_type.trim().is_empty() {
            report.push(fail(
                format!("iso16757.2.6.1.portMeta.{id}.{}", port.id),
                "2",
                "5.5",
                subject(id, format!("geometry.objects.{id}.ports[id={}].medium", port.id), id, id),
                copy("Port medium and type", "Anschluss-Medium und -Art"),
                copy(
                    format!("Port '{}' needs a medium and a type.", port.id),
                    format!("Anschluss '{}' braucht ein Medium und eine Art.", port.id),
                ),
                {
                    let field = |name: &str, label: LocalizedCopy| SubjectRef::new(id, format!("geometry.objects.{id}.ports[id={}].{name}", port.id), label);
                    let medium = Remedy::advisory(field("medium", copy("Medium of the port", "Medium des Anschlusses")), copy("Enter the medium of the port.", "Das Medium des Anschlusses eingeben."));
                    let kind = Remedy::one_of(field("portType", copy("Type of the port", "Art des Anschlusses")), ["inlet", "outlet", "inOutlet"].map(str::to_owned).to_vec(), copy("Choose the type of the port.", "Die Art des Anschlusses wählen."));
                    [(&port.medium, medium), (&port.port_type, kind)].into_iter().filter(|(entered, _)| entered.trim().is_empty()).map(|(_, remedy)| remedy).collect()
                },
            ));
        } else {
            let origin = if port.position == [0.0; 3] { copy(" (0 = at the origin of the product)", " (0 = im Ursprung des Produkts)") } else { copy("", "") };
            if !within_model(&port.position) {
                let target = subject(id, format!("geometry.objects.{id}.ports[id={}].position", port.id), id, id);
                let kilometres = MAX_COORDINATE_M / 1000.0;
                report.push(assess(
                    format!("iso16757.2.6.1.portMeta.{id}.{}", port.id),
                    "2",
                    "5.5",
                    target.clone(),
                    copy("Port placement", "Anschlussplatzierung"),
                    copy(
                        format!("The position of port '{}' of '{id}' is outside the range of our model: a coordinate above {kilometres} km. This limit belongs to this application, not to ISO 16757-2.", port.id),
                        format!("Die Position des Anschlusses '{}' von '{id}' liegt außerhalb des Bereichs unseres Modells: eine Koordinate über {kilometres} km. Diese Grenze gehört zu dieser Anwendung, nicht zu ISO 16757-2.", port.id),
                    ),
                    CheckStatus::UnverifiedBasis,
                    q_dim(0.0),
                    q_dim(0.0),
                    vec![Remedy::advisory(target, copy("Enter the position in metres from the origin of the product.", "Die Position in Metern vom Ursprung des Produkts eintragen."))],
                ));
                continue;
            }
            let pos_n = port.position.iter().fold(0.0f64, |length, value| length.hypot(*value));
            report.push(assess(
                format!("iso16757.2.6.1.portMeta.{id}.{}", port.id),
                "2",
                "5.5",
                subject(id, format!("geometry.objects.{id}.ports[id={}].position", port.id), id, id),
                copy("Port placement", "Anschlussplatzierung"),
                copy(
                    format!("Port '{}' stands {pos_n:.4} m from the origin of its object{}.", port.id, origin.en),
                    format!("Anschluss '{}' liegt {} m vom Ursprung seines Objekts entfernt{}.", port.id, semio_s_plugin_norm_compliance::german_number(format_args!("{pos_n:.4}")), origin.de),
                ),
                CheckStatus::Pass,
                q_len(pos_n),
                q_len(pos_n),
                Vec::new(),
            ));
        }
    }
}

/// 📍️ Checks whether coordinates describe a finite position and a direction.
fn port_placement_valid(position: [f64; 3], direction: [f64; 3]) -> bool {
    position.iter().all(|value| value.is_finite())
        && direction.iter().all(|value| value.is_finite())
        && direction.iter().any(|value| *value != 0.0)
}

#[cfg(test)]
mod port_placement_tests {
    use super::port_placement_valid;

    #[test]
    fn report_checks_the_recorded_position_and_direction() {
        let mut document = super::Iso16757Snapshot::default();
        let object = document.geometry.objects.values_mut().find(|object| !object.ports.is_empty()).unwrap();
        object.ports[0].direction = [2.0, 0.0, 0.0];
        let mut report = super::CheckReport::default();
        super::check_object_ports(&mut report, "fixture", object);
        assert_eq!(report.checks.iter().find(|check| check.id.starts_with("iso16757.5.5.portPlacement.")).unwrap().status, super::CheckStatus::Pass);
        object.ports[0].position[0] = f64::INFINITY;
        let mut report = super::CheckReport::default();
        super::check_object_ports(&mut report, "fixture", object);
        assert_eq!(report.checks.iter().find(|check| check.id.starts_with("iso16757.5.5.portPlacement.")).unwrap().status, super::CheckStatus::Fail);
    }

    #[test]
    fn placement_cases() {
        for line in include_str!("port-placement.tsv").lines() {
            let fields: Vec<_> = line.split('\t').collect();
            let values: Vec<f64> = fields[1..7].iter().map(|value| value.parse().unwrap()).collect();
            assert_eq!(port_placement_valid([values[0], values[1], values[2]], [values[3], values[4], values[5]]), fields[7] == "true", "{}", fields[0]);
        }
    }
}
