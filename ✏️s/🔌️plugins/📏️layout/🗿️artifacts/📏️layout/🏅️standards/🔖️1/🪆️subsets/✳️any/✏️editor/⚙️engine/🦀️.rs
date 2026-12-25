//! ⚙️ Layout app engine — the app's own typed media I/O surface. Relocated from the deleted
//! artifact-tree `⚙️engine` (ticket 26/08/12/ENGINELESS-ARTIFACTS-AND-APP-STATE-MACHINES): an artifact
//! is a schema + io, never an engine. `layout_io()` returns `AppIo`, this app's typed media surface —
//! app-owned per the region → destination map's rule 4. The stateful rendering/scene/export engine
//! (`LayoutEngine` and everything built on it) lives in the `🎬️scene` sibling file, same split the old
//! engine used purely for size.

#![allow(clippy::result_large_err)]
#![allow(unexpected_cfgs)]
extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as schema;


#[path = "🔤️text-edit/🦀️.rs"]
pub mod text_edit;
#[path = "📍️frame-holding/🦀️.rs"]
pub mod frame_holding;
#[path = "🚩️text-fit/🦀️.rs"]
pub mod text_fit;

//#region 🔖️Io
/// 🔌️ Layout's typed media I/O surface (`AppDefinition.io`) — the implicit `document:in`/`document:out`
/// pair (keyed by the `2d.layout` artifact kind `create_layout_app` already declares) plus the two
/// WORKFLOWS-END-TO-END-TYPED-PORTS ports: `fields:in` (a `form.dictionary` this layout binds as a new
/// named data source — see `crate::LayoutSnapshot::data_fields`) and `layout:out`
/// (the current layout re-exported as `2d.layout` vector/SVG for a downstream consumer).
pub fn layout_io() -> semio_plugin::AppIo {
    semio_plugin::AppIo {
        artifact_schema: "layout.layout".into(),
        artifact_media_type: semio_plugin::MediaType { class: semio_plugin::MediaClass::TwoD, form: semio_plugin::MediaForm::Vector },
        ports: vec![
            semio_plugin::MediaPortSpec {
                id: "fields:in".into(),
                label: semio_plugin::LocalizedLabel::native("Fields", "Felder"),
                direction: semio_plugin::MediaPortDirection::In,
                media_type: semio_plugin::MediaType { class: semio_plugin::MediaClass::Data, form: semio_plugin::MediaForm::Value },
                kind_id: Some("form.dictionary".into()),
                required: false,
                multiplicity: semio_framework::PortMultiplicity::One,
            },
            semio_plugin::MediaPortSpec {
                id: "layout:out".into(),
                label: semio_plugin::LocalizedLabel::native("Layout", "Layout"),
                direction: semio_plugin::MediaPortDirection::Out,
                media_type: semio_plugin::MediaType { class: semio_plugin::MediaClass::TwoD, form: semio_plugin::MediaForm::Vector },
                kind_id: Some("2d.layout".into()),
                required: false,
                multiplicity: semio_framework::PortMultiplicity::Many,
            },
        ],
        export_formats: ["json", "svg", "png", "pdf", "step", "idml", "dxf", "dwg"].into_iter().map(str::to_string).collect(),
        import_formats: ["json", "svg", "pdf", "step", "idml", "dxf", "dwg"].into_iter().map(str::to_string).collect(),
        artifact: semio_plugin::ArtifactPresentation { id: "2d.layout".into(), name: "2D Layout".into(), dimension: "2d".into(), component_kind: "layout".into() },
    }
}
//#endregion 🔖️Io

//#region 🪢️TaxonomyMounts
#[path = "🎬️scene/🦀️.rs"]
pub mod scene;
//#endregion 🪢️TaxonomyMounts

#[path = "🖼️render-work/🦀️.rs"]
pub mod render_work;
