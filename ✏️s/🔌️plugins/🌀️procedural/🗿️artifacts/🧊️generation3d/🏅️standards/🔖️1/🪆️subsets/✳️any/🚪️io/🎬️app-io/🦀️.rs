//! 🎬️ Generation3d artifact IO declaration and geometry ports.
use semio_plugin::{MediaClass,MediaForm,MediaType};
use semio_ui_locale::LocalizedLabel;

pub async fn generation3d_io() -> semio_plugin::AppIo {
    semio_plugin::AppIo::from_artifact(
        "generation.3d",
        MediaType { class: MediaClass::ThreeD, form: MediaForm::Flow },
        semio_plugin::ArtifactPresentation { id: "3d.generation".into(), name: "3D Generation".into(), dimension: "3d".into(), component_kind: "generation3d".into() },
    )
    .await
    .with_ports([vec![
        semio_plugin::MediaPortSpec {
            id: "params:in".into(),
            label: LocalizedLabel::native("Parameters", "Parameter"),
            direction: semio_plugin::MediaPortDirection::In,
            media_type: MediaType { class: MediaClass::Data, form: MediaForm::Value },
            kind_id: None,
            required: false,
            multiplicity: semio_framework::PortMultiplicity::One,
        },
        semio_plugin::MediaPortSpec {
            id: "geometry:out".into(),
            label: LocalizedLabel::native("Geometry", "Geometrie"),
            direction: semio_plugin::MediaPortDirection::Out,
            media_type: MediaType { class: MediaClass::ThreeD, form: MediaForm::Mesh },
            kind_id: Some("3d.mesh".into()),
            required: false,
            multiplicity: semio_framework::PortMultiplicity::Many,
        },
    ], format_geometry_ports()].concat())
    .await
}
/// 🔌️ One `geometry:<id>` OUT port per row of the single `document_io` export table: the id, both labels and the stdio representation come from the row, never restated here.
fn format_geometry_ports() -> Vec<semio_plugin::MediaPortSpec> {
    crate::document_io::geometry_port_rows()
        .into_iter()
        .map(|row| semio_plugin::MediaPortSpec {
            id: crate::document_io::geometry_port_id(row),
            label: LocalizedLabel::native(row.label_en, row.label_de),
            direction: semio_plugin::MediaPortDirection::Out,
            media_type: MediaType { class: MediaClass::ThreeD, form: MediaForm::Mesh },
            kind_id: Some(row.kind_id.into()),
            required: false,
            multiplicity: semio_framework::PortMultiplicity::One,
        })
        .collect()
}
