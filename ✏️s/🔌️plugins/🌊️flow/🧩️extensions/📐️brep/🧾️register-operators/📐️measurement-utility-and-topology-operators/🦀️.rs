//! 📐️ Measurement, utility and topology operators: the measure operators, the vertex, sew, heal and nurbs conversion utilities and the shell, compound, explode and label topology operators. See [`super`].

use super::*;

/// 📏 Registers the volume, area, length, center of mass, mass properties, bounding box, distance, closest point, classify and validate operators.
pub(super) fn register_measurements(registry: &mut Registry, session: &Session) {
    register_typed(
        registry,
        operator_info("brep.measure.volume", vec![geometry_channel("geometry", "brep.measure.volume")], vec![out_volume()], &["Measure"]),
        Box::new(Volume(session.capture())),
        &["number"],
    );
    register_typed(
        registry,
        operator_info("brep.measure.area", vec![geometry_channel("geometry", "brep.measure.area")], vec![out_area()], &["Measure"]),
        Box::new(Area(session.capture())),
        &["number"],
    );
    register_typed(
        registry,
        operator_info("brep.measure.length", vec![geometry_channel("geometry", "brep.measure.length")], vec![out_length()], &["Measure"]),
        Box::new(Length(session.capture())),
        &["number"],
    );
    register_typed(
        registry,
        operator_info("brep.measure.centerOfMass", vec![geometry_channel("geometry", "brep.measure.centerOfMass")], vec![out_center()], &["Measure"]),
        Box::new(CenterOfMass(session.capture())),
        &["point"],
    );
    register_typed(
        registry,
        operator_info(
            "brep.measure.massProperties",
            vec![geometry_channel("geometry", "brep.measure.massProperties")],
            vec![
                ChannelSpec::named("V", "Vol", "volume", "Volume").with_value_types(&["number"]),
                ChannelSpec::named("A", "Area", "area", "Area").with_value_types(&["number"]),
                ChannelSpec::named("P", "CoM", "centroid", "Centroid").with_value_types(&["point"]),
                ChannelSpec::named("XX", "Ixx", "ixx", "InertiaXX").with_value_types(&["number"]),
                ChannelSpec::named("YY", "Iyy", "iyy", "InertiaYY").with_value_types(&["number"]),
                ChannelSpec::named("ZZ", "Izz", "izz", "InertiaZZ").with_value_types(&["number"]),
                ChannelSpec::named("XY", "Ixy", "ixy", "InertiaXY").with_value_types(&["number"]),
                ChannelSpec::named("XZ", "Ixz", "ixz", "InertiaXZ").with_value_types(&["number"]),
                ChannelSpec::named("YZ", "Iyz", "iyz", "InertiaYZ").with_value_types(&["number"]),
                ChannelSpec::named("E", "Err", "errorEstimate", "ErrorEstimate").with_value_types(&["number"]),
            ],
            &["Measure"],
        ),
        Box::new(MassProperties(session.capture())),
        &["number", "point"],
    );
    reg_geo(registry, "brep.measure.boundingBox", vec![geometry_channel("geometry", "brep.measure.boundingBox")], out_box(), &["Measure"], Box::new(BoundingBox(session.capture())));
    register_typed(
        registry,
        operator_info(
            "brep.measure.distance",
            vec![geometry_channel("a", "brep.measure.distance"), geometry_channel("b", "brep.measure.distance")],
            vec![out_distance()],
            &["Measure"],
        ),
        Box::new(Distance(session.capture())),
        &["number"],
    );
    register_typed(
        registry,
        operator_info(
            "brep.measure.closestPoint",
            vec![geometry_channel("geometry", "brep.measure.closestPoint"), point_channel("point", "brep.measure.closestPoint").with_default(Value::Dictionary(point_dictionary([0.0, 0.0, 0.0])))],
            vec![out_point_result("ClosestPoint")],
            &["Measure"],
        ),
        Box::new(ClosestPoint(session.capture())),
        &["point"],
    );
    register_typed(
        registry,
        operator_info(
            "brep.measure.classify",
            vec![geometry_channel("solid", "brep.measure.classify"), point_channel("point", "brep.measure.classify").with_default(Value::Dictionary(point_dictionary([0.0, 0.0, 0.0])))],
            vec![out_classification()],
            &["Measure"],
        ),
        Box::new(ClassifyPoint(session.capture())),
        &["number"],
    );
    register_typed(
        registry,
        operator_info("brep.measure.validate", vec![geometry_channel("geometry", "brep.measure.validate")], vec![out_report()], &["Measure"]),
        Box::new(Validate(session.capture())),
        &["text"],
    );
}

/// 🧰 Registers the vertex, face from wire, sew, heal and convert to nurbs operators.
pub(super) fn register_utilities(registry: &mut Registry, session: &Session) {
    reg_geo(registry, "brep.util.vertex", vec![point_channel("point", "brep.util.vertex").with_default(Value::Dictionary(point_dictionary([0.0, 0.0, 0.0])))], out_vertex(), &["Utilities"], Box::new(Vertex(session.capture())));
    reg_geo(
        registry,
        "brep.util.faceFromWire",
        vec![geometry_channel("wire", "brep.util.faceFromWire")],
        out_face("FaceFromWire"),
        &["Utilities"],
        Box::new(FaceFromWire(session.capture())),
    );
    reg_geo(
        registry,
        "brep.util.sew",
        vec![list_channel("faces", "brep.util.sew"), number_channel("tolerance", "brep.util.sew", 0.001)],
        out_solid("SewnSolid"),
        &["Utilities"],
        Box::new(SewFaces(session.capture())),
    );
    reg_geo(
        registry,
        "brep.util.heal",
        vec![geometry_channel("geometry", "brep.util.heal"), number_channel("tolerance", "brep.util.heal", 0.001)],
        out_solid("HealedSolid"),
        &["Utilities"],
        Box::new(HealSolid(session.capture())),
    );
    reg_geo(
        registry,
        "brep.util.convertToNurbs",
        vec![geometry_channel("geometry", "brep.util.convertToNurbs")],
        out_geometry_result("NurbsGeometry"),
        &["Utilities"],
        Box::new(ConvertToNurbs(session.capture())),
    );
}

/// 🕸 Registers the shells, compound, explode and label operators.
pub(super) fn register_topology(registry: &mut Registry, session: &Session) {
    register_typed(
        registry,
        operator_info(
            "brep.topology.shells",
            vec![geometry_channel("solid", "brep.topology.shells")],
            vec![topology_output("S", "Shls", "shells", "geometry")],
            &["Topology"],
        ),
        Box::new(SolidShells(session.capture())),
        &["geometry", "list"],
    );
    reg_geo(registry, "brep.topology.compound", vec![list_channel("solids", "brep.topology.compound")], out_compound("Compound"), &["Topology"], Box::new(CompoundOf(session.capture())));
    register_typed(
        registry,
        operator_info(
            "brep.topology.explode",
            vec![geometry_channel("compound", "brep.topology.explode")],
            vec![topology_output("S", "Slds", "solids", "geometry")],
            &["Topology"],
        ),
        Box::new(Explode(session.capture())),
        &["geometry", "list"],
    );
    register_typed(
        registry,
        operator_info(
            "brep.topology.label",
            vec![geometry_channel("geometry", "brep.topology.label")],
            vec![ChannelSpec::named("L", "Lbl", "label", "PersistentLabel").with_value_types(&["text"])],
            &["Topology"],
        ),
        Box::new(GeometryLabel(session.capture())),
        &["text"],
    );
}
