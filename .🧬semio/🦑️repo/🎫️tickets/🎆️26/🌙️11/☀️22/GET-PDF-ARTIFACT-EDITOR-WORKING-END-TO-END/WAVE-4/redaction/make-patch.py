import difflib, pathlib, sys

BASE = "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/"
MARKS = "snapshot.pages.iter().flat_map(|page| &page.annotations).any(|annotation| matches!(annotation.kind, PdfAnnotationKind::Redact { .. }))"
CODE = "stdio.pdf.save-declined-redaction"
EN = "Nothing was written. Areas are marked for redaction but not applied, so the marked content would still be in the file. Run \u201cApply Redactions\u201d, or delete the marks, then save again."
DE = "Es wurde nichts geschrieben. Bereiche sind zum Schw\u00e4rzen markiert, aber nicht angewendet, deshalb st\u00fcnde der markierte Inhalt noch in der Datei. F\u00fchren Sie \u201eSchw\u00e4rzungen anwenden\u201c aus oder l\u00f6schen Sie die Markierungen, und speichern Sie dann erneut."

def refusal(indent):
    return (f"{indent}if snapshot.pages.iter().flat_map(|page| &page.annotations).any(|annotation| matches!(annotation.kind, crate::standards::v1_7::subsets::base::schema::snapshot::PdfAnnotationKind::Redact {{ .. }})) {{\n"
            f"{indent}    return Err(semio_plugin::MediaError::Payload(semio_plugin::NATURAL_FILE_PORT.into(), \"{CODE}\".into()));\n{indent}}}\n")

def edit(path, pairs):
    old = pathlib.Path(BASE + path).read_text()
    new = old
    for anchor, text, count in pairs:
        assert new.count(anchor) == count, (path, anchor, new.count(anchor))
        new = new.replace(anchor, text)
    return "".join(difflib.unified_diff(old.splitlines(True), new.splitlines(True), "a/" + BASE + path, "b/" + BASE + path))

natural = "        crate::standards::v1_7::subsets::base::io::export::encode_pdf(snapshot).map_err(|error| semio_plugin::MediaError::Payload(semio_plugin::NATURAL_FILE_PORT.into(), error.to_string()))\n"
signed = "        if self.signature.is_some() && self.route != Route::Increment { return Ok(PlanDecision::ReferenceRequired(SaveCause::Signed)); }\n"
patch = edit("🦀️.rs", [(natural, refusal("        ") + natural, 1)])
patch += edit("🧰️kit/🧾️pdf17/🦀️.rs", [(natural, refusal("        ") + natural, 1)])
patch += edit("💾️native-save/🧱️program.rs", [
    ("schema::snapshot::{PdfSnapshot, signature::{self, PdfSignature}},", "schema::snapshot::{PdfAnnotationKind, PdfSnapshot, signature::{self, PdfSignature}},", 1),
    (signed, f"        if {MARKS} {{ return Ok(PlanDecision::ReferenceRequired(SaveCause::Redaction)); }}\n" + signed, 1)])
patch += edit("🧭️save-cause/🦀️.rs", [
    ("    RewriteOriginal,\n}", "    RewriteOriginal,\n    /// \u2b1b\ufe0f Areas are marked for redaction and not applied, so a saved file would still hold their content.\n    Redaction,\n}", 1),
    ("[&'static str; 20]", "[&'static str; 21]", 1),
    ('"stdio.pdf.save-rewrites-original",\n', f'"stdio.pdf.save-rewrites-original",\n        "{CODE}",\n', 1)])
patch += edit("📄️document/🚨️faults/🦀️.rs", [
    ("[PdfFault; 63]", "[PdfFault; 64]", 1),
    ("    SaveRewritesOriginal,\n    UnknownField,", "    SaveRewritesOriginal,\n    SaveDeclinedRedaction,\n    UnknownField,", 1),
    ("        PdfFault::SaveRewritesOriginal,\n", "        PdfFault::SaveRewritesOriginal,\n        PdfFault::SaveDeclinedRedaction,\n", 1),
    ('            PdfFault::SaveRewritesOriginal => "stdio.pdf.save-rewrites-original",\n', f'            PdfFault::SaveRewritesOriginal => "stdio.pdf.save-rewrites-original",\n            PdfFault::SaveDeclinedRedaction => "{CODE}",\n', 1),
    ('            PdfFault::SaveRewritesOriginal => "Nothing', f'            PdfFault::SaveDeclinedRedaction => "{EN}",\n            PdfFault::SaveRewritesOriginal => "Nothing', 1),
    ('            PdfFault::SaveRewritesOriginal => "Es wurde', f'            PdfFault::SaveDeclinedRedaction => "{DE}",\n            PdfFault::SaveRewritesOriginal => "Es wurde', 1)])
test = '''/// \u2b1b\ufe0f A Save never writes a file that still holds content marked for redaction.
#[test]
fn a_save_is_declined_while_redaction_marks_are_not_applied() {
    let snapshot = PdfSnapshot { pages: vec![crate::standards::v1_7::subsets::base::schema::snapshot::PdfPage::new(100.0, 100.0)], ..PdfSnapshot::default() };
    assert!(<crate::editor::pdf17::Pdf17Editor as semio_plugin::ArtifactEditor>::encode_natural_file(&snapshot).is_ok());
    let mut marked = snapshot.clone();
    marked.pages[0].annotations.push(PdfAnnotation::new([10.0, 10.0, 50.0, 30.0], crate::standards::v1_7::subsets::base::schema::snapshot::PdfAnnotationKind::Redact { quad_points: Vec::new(), interior_color: None, overlay_text: None, repeat: false, default_appearance: None, quadding: 0 }));
    let refused = <crate::editor::pdf17::Pdf17Editor as semio_plugin::ArtifactEditor>::encode_natural_file(&marked).expect_err("marked content must not be saved");
    assert!(refused.to_string().contains("stdio.pdf.save-declined-redaction"), "{refused}");
}

#[path = "\U0001f524\ufe0ffont-file/\U0001f980\ufe0f.rs"]
mod font_file;'''
anchor = '#[path = "\U0001f524\ufe0ffont-file/\U0001f980\ufe0f.rs"]\nmod font_file;'
patch += edit("🖼️page/🧪️tests/🔬️unit/🦀️.rs", [(anchor, test, 1)])
pathlib.Path(sys.argv[1]).write_text(patch)
