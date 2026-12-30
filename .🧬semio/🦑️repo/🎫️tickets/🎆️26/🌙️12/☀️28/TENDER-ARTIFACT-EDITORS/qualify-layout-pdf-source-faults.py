from pathlib import Path
p=Path("✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor")
e=p/"⚙️engine/📤️export"

def replace(file, a, b):
    s=file.read_text()
    assert s.count(a)==1, file
    file.write_text(s.replace(a,b))

replace(e/"🎯️options/🦀️.rs", 'pub const LAYOUT_EXPORT_PAGES_INVALID: &str = "layout.export.pages-invalid";', '''pub const LAYOUT_EXPORT_PAGES_INVALID: &str = "layout.export.pages-invalid";
pub const LAYOUT_EXPORT_PDF_SOURCE_DRAWING: &str = "layout.export.pdf-source-owned-drawing";
pub const LAYOUT_EXPORT_PDF_SOURCE_LIMIT: &str = "layout.export.pdf-source-size";''')
replace(e/"🦀️.rs", "LAYOUT_EXPORT_PAGES_INVALID,", "LAYOUT_EXPORT_PAGES_INVALID, LAYOUT_EXPORT_PDF_SOURCE_DRAWING, LAYOUT_EXPORT_PDF_SOURCE_LIMIT,")
f=e/"📕️pdf-png-and-package-encoding/🦀️.rs"
replace(f, 'Err("layout.export.pdf-source-owned-drawing".into())', 'Err(LAYOUT_EXPORT_PDF_SOURCE_DRAWING.into())')
replace(f, 'Err("layout.export.pdf-source-size".into())', 'Err(LAYOUT_EXPORT_PDF_SOURCE_LIMIT.into())')
replace(e/"✅️validate-plan-and-svg/🦀️.rs", '''            if error == PACKAGE_ORIGINAL_SOURCE_UNAVAILABLE {
                Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new(PACKAGE_ORIGINAL_SOURCE_UNAVAILABLE), "A linked original asset is unavailable for packaging.")
            } else {
                Fault::from(error)
            }''', '''            let message = match error.as_str() {
                PACKAGE_ORIGINAL_SOURCE_UNAVAILABLE => "A linked original asset is unavailable for packaging.",
                LAYOUT_EXPORT_PDF_SOURCE_DRAWING => "This Layout has Drawing children. Export a Layout package to carry them.",
                LAYOUT_EXPORT_PDF_SOURCE_LIMIT => "The editable Layout attachment exceeds 2 MiB.",
                _ => return Fault::from(error),
            };
            Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new(error), message)''')
replace(p/"🕹️layout-play-app/🦀️.rs", '''        )].into_iter().chain(semio_s_artifact_layout_layout_editor_commands::faults::NOTICES''', '''        ), (
            semio_s_artifact_layout_layout_engine_export::LAYOUT_EXPORT_PDF_SOURCE_DRAWING,
            LocalizedLabel::native("This Layout has Drawing children. Export a Layout package to carry them.", "Dieses Layout enthält Zeichnungen. Exportiere sie zusammen mit dem Layout als Layout-Paket."),
        ), (
            semio_s_artifact_layout_layout_engine_export::LAYOUT_EXPORT_PDF_SOURCE_LIMIT,
            LocalizedLabel::native("The editable Layout attachment exceeds 2 MiB.", "Der bearbeitbare Layout-Anhang ist größer als 2 MiB."),
        )].into_iter().chain(semio_s_artifact_layout_layout_editor_commands::faults::NOTICES''')
