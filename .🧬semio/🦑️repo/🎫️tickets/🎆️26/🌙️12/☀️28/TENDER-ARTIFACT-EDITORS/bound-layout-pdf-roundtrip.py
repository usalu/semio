from pathlib import Path
p=Path("✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any")
editor=p/"✏️editor"
engine=editor/"⚙️engine/📤️export"
io=p/"🚪️io/🔀️interchange"

def replace(file,a,b, n=1):
    s=file.read_text()
    assert s.count(a)==n,(file,a)
    file.write_text(s.replace(a,b))

replace(io/"🦀️.rs", "pub const MAX_INTERCHANGE_BYTES: usize = 8 << 20;", '''pub const MAX_INTERCHANGE_BYTES: usize = 8 << 20;
pub const PDF_EDITABLE_SOURCE_NAME: &str = "layout.layout.json";
pub const MAX_PDF_EDITABLE_SOURCE_BYTES: usize = 2 << 20;''')
f=io/"📕️pdf/🦀️.rs"
replace(f,'text == "layout.layout.json"','text == PDF_EDITABLE_SOURCE_NAME')
replace(f,'bytes == b"layout.layout.json"','bytes == PDF_EDITABLE_SOURCE_NAME.as_bytes()')
replace(f,'"layout.layout.json".len()','PDF_EDITABLE_SOURCE_NAME.len()')
replace(f,'"layout.layout.json".encode_utf16()','PDF_EDITABLE_SOURCE_NAME.encode_utf16()')
replace(f,'file.file_name == "layout.layout.json"','file.file_name == PDF_EDITABLE_SOURCE_NAME')
replace(f,'source.data.len() > 2 * 1024 * 1024','source.data.len() > MAX_PDF_EDITABLE_SOURCE_BYTES')
f=engine/"📕️pdf-png-and-package-encoding/🦀️.rs"
replace(f,'''const PDF_SOURCE_NAME: &str = "layout.layout.json";
const MAX_PDF_SOURCE_BYTES: usize = 2 * 1024 * 1024;''','''use semio_s_artifact_layout_layout_io::interchange::{PDF_EDITABLE_SOURCE_NAME, MAX_PDF_EDITABLE_SOURCE_BYTES};''')
replace(f,'PDF_SOURCE_NAME','PDF_EDITABLE_SOURCE_NAME',3)
replace(f,'MAX_PDF_SOURCE_BYTES','MAX_PDF_EDITABLE_SOURCE_BYTES')
f=engine/"🎯️options/🦀️.rs"
replace(f,'pub const LAYOUT_EXPORT_PDF_SOURCE_LIMIT: &str = "layout.export.pdf-source-size";','''pub const LAYOUT_EXPORT_PDF_SOURCE_LIMIT: &str = "layout.export.pdf-source-size";
pub const LAYOUT_EXPORT_PDF_REOPEN_LIMIT: &str = "layout.export.pdf-reopen-size";''')
replace(engine/"🦀️.rs","LAYOUT_EXPORT_PDF_SOURCE_LIMIT,","LAYOUT_EXPORT_PDF_SOURCE_LIMIT, LAYOUT_EXPORT_PDF_REOPEN_LIMIT,")
replace(engine/"✅️validate-plan-and-svg/🦀️.rs",'''        if !encoded&&self.output.len>self.png_cap&&self.binary_output(){return Err(output_fault(self.current_page()).into());}''','''        if !encoded && self.pdf_include_source && self.output.len > semio_s_artifact_layout_layout_io::interchange::MAX_INTERCHANGE_BYTES {
            return Err(Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new(LAYOUT_EXPORT_PDF_REOPEN_LIMIT), "The PDF with its editable Layout attachment exceeds 8 MiB.").into());
        }
        if !encoded&&self.output.len>self.png_cap&&self.binary_output(){return Err(output_fault(self.current_page()).into());}''')
replace(editor/"🕹️layout-play-app/🦀️.rs",'''        )].into_iter().chain(semio_s_artifact_layout_layout_editor_commands::faults::NOTICES''', '''        ), (
            semio_s_artifact_layout_layout_engine_export::LAYOUT_EXPORT_PDF_REOPEN_LIMIT,
            LocalizedLabel::native("The PDF with its editable Layout attachment exceeds 8 MiB.", "Die PDF-Datei mit ihrem bearbeitbaren Layout-Anhang ist größer als 8 MiB."),
        )].into_iter().chain(semio_s_artifact_layout_layout_editor_commands::faults::NOTICES''')
