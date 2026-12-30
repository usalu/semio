//! 🔗️ Product link and geometry checks: the dangling accessory and component links, the link quantities and the geometry reference of one catalogue product. See [`super`].

use super::*;
use semio_s_artifact_norm_vdi3805_checks::{registry_limit, DIRECTION_TOLERANCE};

/// 🔗 Checks that every accessory and component link points at another declared product and that no product is, through its components, a part of itself.
pub(super) fn check_dangling_links(
    out: &mut Vec<CheckResult>,
    product_ids: &BTreeSet<String>,
    product: &semio_s_artifact_norm_vdi3805_model::CatalogueProduct,
    article: &str,
    looped: bool,
) {
    let accessories: Vec<&String> = product.accessories.iter().map(|link| &link.accessory_id).collect();
    let components: Vec<&String> = product.components.iter().map(|link| &link.component_id).collect();
    for (list, leaf, ids, title, name, target) in [
        ("accessories", ".accessoryId", accessories, copy("Product accessories", "Produktzubehör"), copy("accessories", "Zubehörteile"), copy("Accessory id", "Zubehör-ID")),
        ("components", ".componentId", components, copy("Product components", "Produktkomponenten"), copy("components", "Komponenten"), copy("Component id", "Komponenten-ID")),
    ] {
        let dangling: Vec<usize> = (0..ids.len()).filter(|index| ids[*index].trim().is_empty() || !product_ids.contains(ids[*index])).collect();
        let own: Vec<usize> = (0..ids.len()).filter(|index| ids[*index] == article && !dangling.contains(index)).collect();
        let roundabout = looped && list == "components" && own.is_empty();
        let faults = dangling.len() + own.len() + usize::from(roundabout);
        let check = CheckResult::assess(format!("vdi3805.1.{list}.{article}"), part_label(1), clause("1", "4.5"), subject_product(product), title)
            .annex(ANNEX)
            .minimum(Quantity::new(QuantityKind::Dimensionless, ids.len().saturating_sub(faults) as f64), Quantity::new(QuantityKind::Dimensionless, ids.len() as f64))
            .status(if faults == 0 { CheckStatus::Pass } else { CheckStatus::Fail });
        let check = if faults == 0 {
            check.explanation(if ids.is_empty() {
                copy(format!("No {} are entered (0 = none).", name.en), format!("Keine {} eingetragen (0 = keine).", name.de))
            } else {
                copy(format!("All {} are in the catalogue.", name.en), format!("Alle {} sind im Katalog.", name.de))
            })
        } else {
            let missing = listed(dangling.iter().map(|index| ids[*index]));
            let mut findings = Vec::new();
            if !dangling.is_empty() {
                findings.push(copy(format!("The {} {missing} are not in the catalogue.", name.en), format!("Die {} {missing} fehlen im Katalog.", name.de)));
            }
            if !own.is_empty() {
                findings.push(copy(format!("The product stands in the list of its own {}.", name.en), format!("Das Produkt steht in der Liste seiner eigenen {}.", name.de)));
            }
            if roundabout {
                findings.push(copy("The components of the product lead back to the product itself.", "Die Komponenten des Produkts führen auf das Produkt selbst zurück."));
            }
            let joined = |pick: fn(&LocalizedCopy) -> &String| findings.iter().map(|finding| pick(finding).as_str()).collect::<Vec<_>>().join(" ");
            let check = check.explanation(copy(joined(|finding| &finding.en), joined(|finding| &finding.de)));
            let removals = own.into_iter().map(|index| Remedy::remove(SubjectRef::new(article, product_path(article, &format!("{list}[{index}]")), target.clone()), copy("Remove the link of the product to itself.", "Verweis des Produkts auf sich selbst entfernen.")));
            let way_back = roundabout.then(|| Remedy::advisory(SubjectRef::new(article, product_path(article, list), target.clone()), copy("Remove the component link that leads back to this product.", "Komponentenverweis entfernen, der auf dieses Produkt zurückführt.")));
            let check = remedied(check, removals.chain(way_back));
            remedied(check, dangling.into_iter().map(|index| relink(article, product_path(article, &format!("{list}[{index}]")), leaf, other_products(product_ids, article), target.clone())))
        };
        out.push(check.build());
    }
}

/// 🔢 Checks the accessory and component quantities and the required accessories.
pub(super) fn check_link_quantities(
    out: &mut Vec<CheckResult>,
    product_ids: &BTreeSet<String>,
    product: &semio_s_artifact_norm_vdi3805_model::CatalogueProduct,
    article: &str,
) {
    for (i, link) in product.accessories.iter().enumerate() {
        let qty_ok = link.quantity >= 1;
        let mut q = CheckResult::assess(
            format!("vdi3805.1.accessories.quantity.{article}.{i}"),
            part_label(1),
            clause("1", "4.5"),
            subject_product(product),
            copy("Accessory quantity", "Zubehöranzahl"),
        )
        .annex(ANNEX)
        .minimum(Quantity::new(QuantityKind::Dimensionless, link.quantity as f64), Quantity::new(QuantityKind::Dimensionless, 1.0))
        .status(if qty_ok { CheckStatus::Pass } else { CheckStatus::Fail });
        if qty_ok {
            q = q.explanation(copy(format!("Accessory `{}` quantity {} ≥ 1.", link.accessory_id, link.quantity), format!("Zubehör `{}` Anzahl {} ≥ 1.", link.accessory_id, link.quantity)));
        } else {
            q = q
                .explanation(copy("Accessory quantity must be ≥ 1.", "Zubehöranzahl muss ≥ 1 sein."))
                .remedy(Remedy::at_least(
                    SubjectRef::new(article, product_path(article, &format!("accessories[{i}].quantity")), copy("Accessory quantity", "Zubehöranzahl")),
                    Quantity::new(QuantityKind::Dimensionless, link.quantity as f64),
                    Quantity::new(QuantityKind::Dimensionless, 1.0),
                    copy("Set the quantity to at least 1.", "Anzahl auf mindestens 1 setzen."),
                ));
        }
        out.push(q.build());
        let present = !link.accessory_id.trim().is_empty() && product_ids.contains(&link.accessory_id);
        let req_ok = !link.required || present;
        let mut rq = CheckResult::assess(
            format!("vdi3805.1.accessories.required.{article}.{i}"),
            part_label(1),
            clause("1", "4.5"),
            subject_product(product),
            copy("Required accessory present", "Erforderliches Zubehör vorhanden"),
        )
        .annex(ANNEX)
        .minimum(
            Quantity::new(QuantityKind::Dimensionless, if present { 1.0 } else { 0.0 }),
            Quantity::new(QuantityKind::Dimensionless, if link.required { 1.0 } else { 0.0 }),
        )
        .status(if req_ok { CheckStatus::Pass } else { CheckStatus::Fail });
        if req_ok {
            rq = rq.explanation(if present {
                copy(format!("The accessory `{}` is in the catalogue.", link.accessory_id), format!("Das Zubehör `{}` ist im Katalog.", link.accessory_id))
            } else {
                copy(format!("The accessory `{}` is optional and not in the catalogue.", link.accessory_id), format!("Das Zubehör `{}` ist optional und nicht im Katalog.", link.accessory_id))
            });
        } else {
            rq = rq
                .explanation(copy(
                    format!("Required accessory `{}` is missing from the catalogue.", link.accessory_id),
                    format!("Erforderliches Zubehör `{}` fehlt im Katalog.", link.accessory_id),
                ))
                .remedy(relink(article, product_path(article, &format!("accessories[{i}]")), ".accessoryId", other_products(product_ids, article), copy("Accessory id", "Zubehör-ID")));
        }
        out.push(rq.build());
    }
    for (i, link) in product.components.iter().enumerate() {
        let qty_ok = link.quantity >= 1;
        let mut q = CheckResult::assess(
            format!("vdi3805.1.components.quantity.{article}.{i}"),
            part_label(1),
            clause("1", "4.6"),
            subject_product(product),
            copy("Component quantity", "Komponentenanzahl"),
        )
        .annex(ANNEX)
        .minimum(Quantity::new(QuantityKind::Dimensionless, link.quantity as f64), Quantity::new(QuantityKind::Dimensionless, 1.0))
        .status(if qty_ok { CheckStatus::Pass } else { CheckStatus::Fail });
        if qty_ok {
            q = q.explanation(copy(format!("Component `{}` quantity {} ≥ 1.", link.component_id, link.quantity), format!("Komponente `{}` Anzahl {} ≥ 1.", link.component_id, link.quantity)));
        } else {
            q = q
                .explanation(copy("Component quantity must be ≥ 1.", "Komponentenanzahl muss ≥ 1 sein."))
                .remedy(Remedy::at_least(
                    SubjectRef::new(article, product_path(article, &format!("components[{i}].quantity")), copy("Component quantity", "Komponentenanzahl")),
                    Quantity::new(QuantityKind::Dimensionless, link.quantity as f64),
                    Quantity::new(QuantityKind::Dimensionless, 1.0),
                    copy("Set the quantity to at least 1.", "Anzahl auf mindestens 1 setzen."),
                ));
        }
        out.push(q.build());
    }
}

/// 📦️ Widens every side of the bounding box to hold its own corners and all connections, the minima first.
fn bounding_box_remedies(id: &str, geometry: &semio_s_artifact_norm_vdi3805_model::ParametricGeometry) -> Vec<Remedy> {
    let bbox = &geometry.bbox;
    let sides = [("X", bbox.min_x, bbox.max_x), ("Y", bbox.min_y, bbox.max_y), ("Z", bbox.min_z, bbox.max_z)];
    let held = |axis: usize| [sides[axis].1, sides[axis].2].into_iter().chain(geometry.connections.iter().map(move |connection| connection.position[axis]));
    let write = |bound: &str, name: LocalizedCopy, axis: usize, current: f64, required: f64| Write { target: SubjectRef::new(id, format!("geometry[id={id}].bbox.{bound}{}", sides[axis].0), name), kind: QuantityKind::Length, current, required };
    let minima = (0..3).map(|axis| write("min", copy(format!("Minimum {}", sides[axis].0), format!("Minimum {}", sides[axis].0)), axis, sides[axis].1, held(axis).fold(f64::INFINITY, f64::min)));
    let maxima = (0..3).map(|axis| write("max", copy(format!("Maximum {}", sides[axis].0), format!("Maximum {}", sides[axis].0)), axis, sides[axis].2, held(axis).fold(f64::NEG_INFINITY, f64::max)));
    let writes = minima.chain(maxima).filter(|write| write.current != write.required).collect();
    joint(SubjectRef::new(id, format!("geometry[id={id}].bbox"), copy("Bounding box", "Begrenzungsrahmen")), writes, copy("Widen the bounding box to hold every connection.", "Begrenzungsrahmen so erweitern, dass er jeden Anschluss enthält."))
}

/// 🧊️ Whether the bounding box has no extent along `axis`, so that its maximum is still missing.
fn flat_side(bbox: &semio_s_artifact_norm_vdi3805_model::BoundingBox, axis: usize) -> bool {
    [bbox.max_x - bbox.min_x, bbox.max_y - bbox.min_y, bbox.max_z - bbox.min_z][axis] == 0.0
}

/// 🧊️ The maximum of the bounding box along `axis`.
fn flat_side_subject(id: &str, axis: usize) -> SubjectRef {
    let name = ["X", "Y", "Z"][axis];
    SubjectRef::new(id, format!("geometry[id={id}].bbox.max{name}"), copy(format!("Maximum {name} of the bounding box"), format!("Maximum {name} des Begrenzungsrahmens")))
}

/// 📏️ Whether a parameter is a size by its name, so that its 0 is a missing entry and not "none".
fn names_a_size(parameter: &str) -> bool {
    const SIZES: [&str; 16] = ["length", "width", "height", "depth", "diameter", "radius", "thickness", "size", "länge", "laenge", "breite", "höhe", "hoehe", "tiefe", "durchmesser", "dicke"];
    let name = parameter.to_lowercase();
    SIZES.iter().any(|size| name.contains(size))
}

/// 📐 Checks the geometry bounding box, connections and parameters when a geometry reference is set.
pub(super) fn check_product_geometry(
    document: &Vdi3805Snapshot,
    out: &mut Vec<CheckResult>,
    product: &semio_s_artifact_norm_vdi3805_model::CatalogueProduct,
    article: &str,
) {
    if let Some(gref) = product.configuration.geometry_ref.as_ref() {
        if let Some(geom) = document.geometry.get(gref) {
            let bbox = &geom.bbox;
            let mut outside = Vec::new();
            for conn in &geom.connections {
                let [x, y, z] = conn.position;
                if x < bbox.min_x || x > bbox.max_x || y < bbox.min_y || y > bbox.max_y || z < bbox.min_z || z > bbox.max_z {
                    outside.push(conn.id.clone());
                }
            }
            let bbox_ok = outside.is_empty() && bbox.max_x >= bbox.min_x && bbox.max_y >= bbox.min_y && bbox.max_z >= bbox.min_z;
            let volume = ((bbox.max_x - bbox.min_x) * (bbox.max_y - bbox.min_y) * (bbox.max_z - bbox.min_z)).abs();
            let mut g = CheckResult::assess(
                format!("vdi3805.1.geometry.bbox.{article}"),
                part_label(1),
                clause("1", "5.2"),
                subject_product(product),
                copy("Geometry bounding box", "Geometrie-Begrenzungsrahmen"),
            )
            .annex(ANNEX)
            .minimum(Quantity::new(QuantityKind::Volume, if bbox_ok { volume.max(1e-12) } else { 0.0 }), Quantity::new(QuantityKind::Volume, 1e-12))
            .status(if bbox_ok { CheckStatus::Pass } else { CheckStatus::Fail });
            if bbox_ok {
                g = g.explanation(if geom.connections.is_empty() {
                    copy("The bounding box has a size. No connections are entered (0 = none).", "Der Begrenzungsrahmen hat eine Größe. Keine Anschlüsse eingetragen (0 = keine).")
                } else {
                    copy("All connections lie inside the bounding box.", "Alle Anschlüsse liegen im Begrenzungsrahmen.")
                });
            } else {
                g = g.explanation(if outside.is_empty() {
                    copy("A side of the bounding box has its minimum above its maximum.", "Eine Seite des Begrenzungsrahmens hat ihr Minimum über ihrem Maximum.")
                } else {
                    copy(format!("The connections {} lie outside the bounding box.", listed(&outside)), format!("Die Anschlüsse {} liegen außerhalb des Begrenzungsrahmens.", listed(&outside)))
                });
                g = remedied(g, bounding_box_remedies(gref, geom));
            }
            if bbox_ok {
                g = left_open(g, (0..3).filter(|axis| flat_side(bbox, *axis)).map(|axis| flat_side_subject(gref, axis)).collect());
            }
            out.push(g.build());
            let scale = geom.parameters.get("scale").copied().unwrap_or(0.0);
            let params_ok = scale > 0.0;
            let mut p = CheckResult::assess(
                format!("vdi3805.1.geometry.parameters.{article}"),
                part_label(1),
                clause("1", "5.2"),
                subject_product(product),
                copy("Geometry parameters", "Geometrieparameter"),
            )
            .annex(ANNEX)
            .minimum(Quantity::new(QuantityKind::Dimensionless, scale), Quantity::new(QuantityKind::Dimensionless, if params_ok { scale.min(1e-6) } else { 1e-6 }))
            .status(if params_ok { CheckStatus::Pass } else { CheckStatus::Fail });
            if params_ok {
                p = p.explanation(copy(format!("The scale of the geometry is {scale}."), format!("Der Maßstab der Geometrie ist {}.", semio_s_plugin_norm_compliance::german_number(scale))));
            } else {
                let target = SubjectRef::new(gref, format!("geometry[id={gref}].parameters.scale"), copy("Geometry scale", "Geometrie-Maßstab"));
                let action = copy("Set the scale of the geometry to 1.", "Maßstab der Geometrie auf 1 setzen.");
                p = p.explanation(copy("The scale of the geometry is missing or not positive.", "Der Maßstab der Geometrie fehlt oder ist nicht positiv.")).remedy(if geom.parameters.contains_key("scale") {
                    Remedy::exactly(target, Quantity::new(QuantityKind::Dimensionless, scale), Quantity::new(QuantityKind::Dimensionless, 1.0), action)
                } else {
                    Remedy::advisory(target, action)
                });
            }
            out.push(p.build());
            for (pk, pv) in geom.parameters.iter() {
                let mut pkc = CheckResult::assess(
                    format!("vdi3805.1.geometry.parameter.{article}.{pk}"),
                    part_label(1),
                    clause("1", "5.2"),
                    subject_product(product),
                    copy("Geometry parameter", "Geometrieparameter"),
                )
                .annex(ANNEX)
                .minimum(Quantity::new(QuantityKind::Dimensionless, *pv), Quantity::new(QuantityKind::Dimensionless, 0.0))
                .status(if pv.is_finite() && *pv >= 0.0 { CheckStatus::Pass } else { CheckStatus::Fail });
                if pv.is_finite() && *pv >= 0.0 {
                    let missing = *pv == 0.0 && (pk == "scale" || names_a_size(pk));
                    let none = if *pv == 0.0 && !missing { (" (0 = none)", " (0 = keiner)") } else { ("", "") };
                    pkc = pkc.explanation(copy(format!("The parameter `{pk}` is {pv}{}.", none.0), format!("Der Parameter `{pk}` ist {}{}.", semio_s_plugin_norm_compliance::german_number(pv), none.1)));
                    if missing {
                        let name = if pk == "scale" { copy("Geometry scale", "Geometrie-Maßstab") } else { copy(format!("Parameter `{pk}`"), format!("Parameter `{pk}`")) };
                        pkc = left_open(pkc, vec![SubjectRef::new(gref, format!("geometry[id={gref}].parameters.{pk}"), name)]);
                    }
                } else {
                    pkc = pkc
                        .explanation(copy(format!("The parameter `{pk}` must not be negative."), format!("Der Parameter `{pk}` darf nicht negativ sein.")))
                        .remedy(Remedy::at_least(
                            SubjectRef::new(gref, format!("geometry[id={gref}].parameters.{pk}"), copy("Geometry parameter", "Geometrieparameter")),
                            Quantity::new(QuantityKind::Dimensionless, *pv),
                            Quantity::new(QuantityKind::Dimensionless, 0.0),
                            copy("Set the parameter to at least 0.", "Parameter auf mindestens 0 setzen."),
                        ));
                }
                out.push(pkc.build());
            }
            let held: BTreeSet<&str> = geom.connections.iter().map(|other| other.id.as_str()).collect();
            let free: Vec<String> = CONNECTION_ID_CODES.iter().filter(|code| !held.contains(**code)).map(|code| (*code).to_owned()).collect();
            let at_origin = |conn: &semio_s_artifact_norm_vdi3805_model::ConnectionPoint| conn.position == [0.0; 3];
            let unplaced = geom.connections.iter().filter(|conn| at_origin(conn)).count() > 1;
            for (ci, conn) in geom.connections.iter().enumerate() {
                let dia = conn.diameter_mm.unwrap_or(0.0);
                let path = |leaf: &str| format!("geometry[id={gref}].connections[{ci}].{leaf}");
                let mut repairs = Vec::new();
                if !CONNECTION_ID_CODES.contains(&conn.id.as_str()) {
                    repairs.push(choice(SubjectRef::new(gref, path("id"), copy("Connection id", "Anschluss-ID")), free.clone(), copy("Choose an admitted connection id.", "Zugelassene Anschluss-ID wählen.")));
                }
                if !CONNECTION_MEDIUM_CODES.contains(&conn.medium.as_str()) {
                    repairs.push(Remedy::one_of(SubjectRef::new(gref, path("medium"), copy("Medium", "Medium")), codes(CONNECTION_MEDIUM_CODES), copy("Choose an admitted medium.", "Zugelassenes Medium wählen.")));
                }
                if !(dia >= 1.0) {
                    repairs.push(Remedy::at_least(
                        SubjectRef::new(gref, path("diameterMm"), copy("Connection diameter in mm", "Anschlussdurchmesser in mm")),
                        Quantity::new(QuantityKind::Dimensionless, dia),
                        Quantity::new(QuantityKind::Dimensionless, 1.0),
                        copy("Enter the diameter from the supplier data, at least 1 mm.", "Durchmesser aus den Herstellerdaten eintragen, mindestens 1 mm."),
                    ));
                }
                let mut cd = CheckResult::assess(
                    format!("vdi3805.1.geometry.connection.{article}.{ci}"),
                    part_label(1),
                    clause("1", "5.2"),
                    subject_product(product),
                    copy("Geometry connection", "Geometrieanschluss"),
                )
                .annex(ANNEX);
                let medium = semio_s_artifact_norm_vdi3805_checks::names::connection_medium_name(&conn.medium);
                cd = if repairs.is_empty() {
                    cd.minimum(Quantity::new(QuantityKind::Length, dia / 1000.0), Quantity::new(QuantityKind::Length, 0.001)).explanation(copy(
                        format!("Connection `{}`: medium {}, diameter {dia} mm.", conn.id, medium.en),
                        format!("Anschluss `{}`: Medium {}, Durchmesser {} mm.", conn.id, medium.de, semio_s_plugin_norm_compliance::german_number(dia)),
                    ))
                } else {
                    cd.minimum(Quantity::new(QuantityKind::Dimensionless, (3 - repairs.len()) as f64), Quantity::new(QuantityKind::Dimensionless, 3.0)).explanation(copy(
                        format!("The connection `{}` with the medium {} and a diameter of {dia} mm needs an admitted id, an admitted medium and at least 1 mm.", conn.id, medium.en),
                        format!("Der Anschluss `{}` mit dem Medium {} und einem Durchmesser von {} mm braucht eine zugelassene ID, ein zugelassenes Medium und mindestens 1 mm.", conn.id, medium.de, semio_s_plugin_norm_compliance::german_number(dia)),
                    ))
                };
                out.push(unsourced_unless(dia < 0.0, remedied(cd, repairs).build(), "the lists of connection ids and media or a smallest diameter", "die Listen der Anschluss-IDs und Medien oder einen kleinsten Durchmesser"));
                let [px, py, pz] = conn.position;
                for (slot, (axis, val, min_b, max_b)) in [
                    ("x", px, bbox.min_x, bbox.max_x),
                    ("y", py, bbox.min_y, bbox.max_y),
                    ("z", pz, bbox.min_z, bbox.max_z),
                ]
                .into_iter()
                .enumerate()
                {
                    let inside = val >= min_b && val <= max_b;
                    let span = (max_b - min_b).abs().max(1e-9);
                    let mut pos = CheckResult::assess(
                        format!("vdi3805.1.geometry.connection.position.{article}.{ci}.{axis}"),
                        part_label(1),
                        clause("1", "5.2"),
                        subject_product(product),
                        copy("Connection position", "Anschlussposition"),
                    )
                    .annex(ANNEX)
                    .minimum(Quantity::new(QuantityKind::Length, val), Quantity::new(QuantityKind::Length, min_b))
                    .utilization(Quantity::new(QuantityKind::Length, (val - min_b).abs()), Quantity::new(QuantityKind::Length, span))
                    .status(if inside { CheckStatus::Pass } else { CheckStatus::Fail });
                    if inside {
                        let origin = if val == 0.0 { (" (0 = at the origin)", " (0 = im Ursprung)") } else { ("", "") };
                        pos = pos.explanation(copy(
                            format!("Connection `{}`: {axis} = {val:.4} m{} lies within {min_b:.4} to {max_b:.4} m.", conn.id, origin.0),
                            format!("Anschluss `{}`: {axis} = {} m{} liegt zwischen {} und {} m.", conn.id, semio_s_plugin_norm_compliance::german_number(format_args!("{val:.4}")), origin.1, semio_s_plugin_norm_compliance::german_number(format_args!("{min_b:.4}")), semio_s_plugin_norm_compliance::german_number(format_args!("{max_b:.4}"))),
                        ));
                    } else {
                        pos = pos
                            .explanation(copy(
                                format!("Connection `{}`: {axis} = {val:.4} m lies outside {min_b:.4} to {max_b:.4} m.", conn.id),
                                format!("Anschluss `{}`: {axis} = {} m liegt außerhalb von {} bis {} m.", conn.id, semio_s_plugin_norm_compliance::german_number(format_args!("{val:.4}")), semio_s_plugin_norm_compliance::german_number(format_args!("{min_b:.4}")), semio_s_plugin_norm_compliance::german_number(format_args!("{max_b:.4}"))),
                            ))
                            .remedy(if min_b <= max_b {
                                Remedy::exactly(
                                    SubjectRef::new(gref, path(&format!("position[{slot}]")), copy("Connection position", "Anschlussposition")),
                                    Quantity::new(QuantityKind::Length, val),
                                    Quantity::new(QuantityKind::Length, val.max(min_b).min(max_b)),
                                    copy("Move the connection to the nearest side of the bounding box.", "Anschluss an die nächste Seite des Begrenzungsrahmens verschieben."),
                                )
                            } else {
                                Remedy::advisory(SubjectRef::new(gref, format!("geometry[id={gref}].bbox"), copy("Bounding box", "Begrenzungsrahmen")), copy("Correct the bounding box first.", "Zuerst den Begrenzungsrahmen berichtigen."))
                            });
                    }
                    if inside {
                        let entered = (unplaced && at_origin(conn)).then(|| SubjectRef::new(gref, path(&format!("position[{slot}]")), copy(format!("Position {axis} of one of the connections at the same point"), format!("Lage {axis} eines der Anschlüsse am selben Punkt"))));
                        pos = left_open(pos, flat_side(bbox, slot).then(|| flat_side_subject(gref, slot)).into_iter().chain(entered).collect());
                    }
                    out.push(pos.build());
                }
                let dir_norm = (conn.direction[0].powi(2) + conn.direction[1].powi(2) + conn.direction[2].powi(2)).sqrt();
                let tolerance = registry_limit(DIRECTION_TOLERANCE);
                let dir_ok = (dir_norm - 1.0).abs() < tolerance;
                let mut cp = CheckResult::assess(
                    format!("vdi3805.1.geometry.connection.direction.{article}.{ci}"),
                    part_label(1),
                    clause("1", "5.2"),
                    subject_product(product),
                    copy("Connection direction unit vector", "Anschlussrichtungs-Einheitsvektor"),
                )
                .annex(ANNEX)
                .minimum(Quantity::new(QuantityKind::Dimensionless, dir_norm), Quantity::new(QuantityKind::Dimensionless, 1.0 - tolerance))
                .status(if dir_ok { CheckStatus::Pass } else { CheckStatus::Fail });
                if dir_ok {
                    cp = cp.explanation(copy(format!("The direction of the connection `{}` has the length {dir_norm:.3}.", conn.id), format!("Die Richtung des Anschlusses `{}` hat die Länge {}.", conn.id, semio_s_plugin_norm_compliance::german_number(format_args!("{dir_norm:.3}")))));
                } else {
                    cp = cp.explanation(copy(format!("The direction of the connection `{}` has the length {dir_norm:.3} instead of 1.", conn.id), format!("Die Richtung des Anschlusses `{}` hat die Länge {} statt 1.", conn.id, semio_s_plugin_norm_compliance::german_number(format_args!("{dir_norm:.3}")))));
                    let writes = ["x", "y", "z"]
                        .into_iter()
                        .enumerate()
                        .map(|(slot, axis)| Write {
                            target: SubjectRef::new(gref, path(&format!("direction[{slot}]")), copy(format!("Direction {axis}"), format!("Richtung {axis}"))),
                            kind: QuantityKind::Dimensionless,
                            current: conn.direction[slot],
                            required: conn.direction[slot] / dir_norm,
                        })
                        .filter(|write| write.current != write.required)
                        .collect();
                    cp = remedied(cp, joint(SubjectRef::new(gref, path("direction"), copy("Connection direction", "Anschlussrichtung")), writes, copy("Scale the direction to the length 1.", "Richtung auf die Länge 1 skalieren.")));
                }
                out.push(rests_on_rows(false, cp.build(), &[DIRECTION_TOLERANCE]));
            }
        }
    }
}
