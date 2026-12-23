//! 📂️ IO operators: the step, stl, obj and dwg import and export operators. See [`super`].

use super::*;

/// 💾 Registers the step, stl, obj and dwg export and import operators.
pub(super) fn register_io(registry: &mut Registry, session: &Session) {
    register_typed(
        registry,
        operator_info("brep.io.exportStep", vec![geometry_channel("geometry", "brep.io.exportStep")], vec![out_step()], &["IO"]),
        Box::new(ExportStep(session.capture())),
        &["text"],
    );
    register_typed(
        registry,
        operator_info(
            "brep.io.exportStl",
            vec![geometry_channel("geometry", "brep.io.exportStl"), number_channel("deflection", "brep.io.exportStl", 0.1)],
            vec![out_stl()],
            &["IO"],
        ),
        Box::new(ExportStl(session.capture())),
        &["text"],
    );
    register_typed(
        registry,
        operator_info(
            "brep.io.exportObj",
            vec![geometry_channel("geometry", "brep.io.exportObj"), number_channel("deflection", "brep.io.exportObj", 0.1)],
            vec![out_obj()],
            &["IO"],
        ),
        Box::new(ExportObj(session.capture())),
        &["text"],
    );
    reg_geo(registry, "brep.io.importStep", vec![ChannelSpec::requires("data", &["brep.io.importStep"]).with_value_types(&["text"])], out_geometry("ImportedGeometry"), &["IO"], Box::new(ImportStep(session.capture())));
    reg_geo(
        registry,
        "brep.io.importStl",
        vec![ChannelSpec::requires("data", &["brep.io.importStl"]).with_value_types(&["text"]), number_channel("tolerance", "brep.io.importStl", 0.0)],
        out_geometry("ImportedGeometry"),
        &["IO"],
        Box::new(ImportStl(session.capture())),
    );
    reg_geo(
        registry,
        "brep.io.importObj",
        vec![ChannelSpec::requires("data", &["brep.io.importObj"]).with_value_types(&["text"]), number_channel("tolerance", "brep.io.importObj", 0.0)],
        out_geometry("ImportedGeometry"),
        &["IO"],
        Box::new(ImportObj(session.capture())),
    );
    register_typed(
        registry,
        operator_info(
            "brep.io.exportDwg",
            vec![geometry_channel("geometry", "brep.io.exportDwg"), number_channel("deflection", "brep.io.exportDwg", 0.1)],
            vec![ChannelSpec::named("D", "Dwg", "dwg", "DwgExport").with_value_types(&["text"])],
            &["IO"],
        ),
        Box::new(ExportDwg(session.capture())),
        &["text"],
    );
    reg_geo(
        registry,
        "brep.io.importDwg",
        vec![ChannelSpec::requires("data", &["brep.io.importDwg"]).with_value_types(&["text"]), number_channel("tolerance", "brep.io.importDwg", 0.0)],
        out_geometry("ImportedGeometry"),
        &["IO"],
        Box::new(ImportDwg(session.capture())),
    );
}
