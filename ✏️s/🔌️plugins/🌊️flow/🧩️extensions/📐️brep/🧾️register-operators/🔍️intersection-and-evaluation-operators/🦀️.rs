//! 🔍️ Intersection and evaluation operators: the section, split and intersection operators and the curve and surface evaluation operators. See [`super`].

use super::*;

/// ✂ Registers the section, split, curve curve, curve surface and surface surface intersection operators.
pub(super) fn register_intersections(registry: &mut Registry, session: &Session) {
    register_typed(
        registry,
        operator_info(
            "brep.intersect.section",
            vec![geometry_channel("solid", "brep.intersect.section"), point_channel("planeOrigin", "brep.intersect.section").with_default(Value::Dictionary(point_dictionary([0.0, 0.0, 0.0]))), point_channel("planeNormal", "brep.intersect.section").with_default(Value::Dictionary(point_dictionary([0.0, 0.0, 1.0])))],
            vec![topology_output("F", "Fces", "faces", "geometry")],
            &["Intersect"],
        ),
        Box::new(Section(session.capture())),
        &["geometry", "list"],
    );
    register_typed(
        registry,
        operator_info(
            "brep.intersect.split",
            vec![geometry_channel("solid", "brep.intersect.split"), point_channel("planeOrigin", "brep.intersect.split").with_default(Value::Dictionary(point_dictionary([0.0, 0.0, 0.0]))), point_channel("planeNormal", "brep.intersect.split").with_default(Value::Dictionary(point_dictionary([0.0, 0.0, 1.0])))],
            vec![ChannelSpec::named("P", "Pos", "positive", "PositiveSolid").with_value_types(&["geometry"]), ChannelSpec::named("N", "Neg", "negative", "NegativeSolid").with_value_types(&["geometry"])],
            &["Intersect"],
        ),
        Box::new(Split(session.capture())),
        &["geometry"],
    );
    register_typed(
        registry,
        operator_info(
            "brep.intersect.curveCurve",
            vec![geometry_channel("a", "brep.intersect.curveCurve"), geometry_channel("b", "brep.intersect.curveCurve"), number_channel("tolerance", "brep.intersect.curveCurve", 0.001)],
            vec![topology_output("P", "Pts", "points", "point")],
            &["Intersect"],
        ),
        Box::new(CurveCurveIntersect(session.capture())),
        &["point", "list"],
    );
    register_typed(
        registry,
        operator_info(
            "brep.intersect.curveSurface",
            vec![geometry_channel("curve", "brep.intersect.curveSurface"), geometry_channel("surface", "brep.intersect.curveSurface"), number_channel("tolerance", "brep.intersect.curveSurface", 0.001)],
            vec![topology_output("P", "Pts", "points", "point")],
            &["Intersect"],
        ),
        Box::new(CurveSurfaceIntersect(session.capture())),
        &["point", "list"],
    );
    register_typed(
        registry,
        operator_info(
            "brep.intersect.surfaceSurface",
            vec![geometry_channel("a", "brep.intersect.surfaceSurface"), geometry_channel("b", "brep.intersect.surfaceSurface"), number_channel("tolerance", "brep.intersect.surfaceSurface", 0.001)],
            vec![topology_output("W", "Wres", "wires", "geometry")],
            &["Intersect"],
        ),
        Box::new(SurfaceSurfaceIntersect(session.capture())),
        &["geometry", "list"],
    );
}

/// 📍 Registers the curve and surface point, tangent, domain, curvature, normal and closest parameter operators.
pub(super) fn register_evaluations(registry: &mut Registry, session: &Session) {
    register_typed(
        registry,
        operator_info(
            "brep.eval.curvePoint",
            vec![geometry_channel("curve", "brep.eval.curvePoint"), number_channel("parameter", "brep.eval.curvePoint", 0.0)],
            vec![out_point("CurvePoint")],
            &["Evaluate"],
        ),
        Box::new(CurvePoint(session.capture())),
        &["point"],
    );
    register_typed(
        registry,
        operator_info(
            "brep.eval.curveTangent",
            vec![geometry_channel("curve", "brep.eval.curveTangent"), number_channel("parameter", "brep.eval.curveTangent", 0.0)],
            vec![ChannelSpec::named("T", "Tan", "tangent", "CurveTangent").with_value_types(&["vector"])],
            &["Evaluate"],
        ),
        Box::new(CurveTangent(session.capture())),
        &["vector"],
    );
    register_typed(
        registry,
        operator_info("brep.eval.curveDomain", vec![geometry_channel("curve", "brep.eval.curveDomain")], vec![out_span()], &["Evaluate"]),
        Box::new(CurveDomain(session.capture())),
        &["number"],
    );
    register_typed(
        registry,
        operator_info(
            "brep.eval.curveCurvature",
            vec![geometry_channel("curve", "brep.eval.curveCurvature"), number_channel("parameter", "brep.eval.curveCurvature", 0.0)],
            vec![out_curvature()],
            &["Evaluate"],
        ),
        Box::new(CurveCurvature(session.capture())),
        &["number"],
    );
    register_typed(
        registry,
        operator_info(
            "brep.eval.surfPoint",
            vec![geometry_channel("surface", "brep.eval.surfPoint"), number_channel("u", "brep.eval.surfPoint", 0.0), number_channel("v", "brep.eval.surfPoint", 0.0)],
            vec![out_point("SurfacePoint")],
            &["Evaluate"],
        ),
        Box::new(SurfacePoint(session.capture())),
        &["point"],
    );
    register_typed(
        registry,
        operator_info(
            "brep.eval.surfNormal",
            vec![geometry_channel("surface", "brep.eval.surfNormal"), number_channel("u", "brep.eval.surfNormal", 0.0), number_channel("v", "brep.eval.surfNormal", 0.0)],
            vec![out_normal("SurfaceNormal")],
            &["Evaluate"],
        ),
        Box::new(SurfaceNormal(session.capture())),
        &["vector"],
    );
    register_typed(
        registry,
        operator_info(
            "brep.eval.curveClosestParameter",
            vec![geometry_channel("curve", "brep.eval.curveClosestParameter"), point_channel("point", "brep.eval.curveClosestParameter").with_default(Value::Dictionary(point_dictionary([0.0, 0.0, 0.0])))],
            vec![ChannelSpec::named("T", "Prm", "parameter", "ClosestParameter").with_value_types(&["number"]), out_point_result("ClosestPoint"), ChannelSpec::named("D", "Dst", "distance", "AchievedDistance").with_value_types(&["number"])],
            &["Evaluate"],
        ),
        Box::new(CurveClosestParameter(session.capture())),
        &["number", "point"],
    );
    register_typed(
        registry,
        operator_info(
            "brep.eval.surfaceClosestUv",
            vec![geometry_channel("surface", "brep.eval.surfaceClosestUv"), point_channel("point", "brep.eval.surfaceClosestUv").with_default(Value::Dictionary(point_dictionary([0.0, 0.0, 0.0])))],
            vec![ChannelSpec::named("U", "U", "u", "ClosestU").with_value_types(&["number"]), ChannelSpec::named("V", "V", "v", "ClosestV").with_value_types(&["number"]), out_point_result("ClosestPoint"), ChannelSpec::named("D", "Dst", "distance", "AchievedDistance").with_value_types(&["number"])],
            &["Evaluate"],
        ),
        Box::new(SurfaceClosestUv(session.capture())),
        &["number", "point"],
    );
}
