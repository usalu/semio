use semio_tender_pdf_proof::{decode_tender_pdf, TenderPdf};
use semio_tendering::{PdfEditableSource, PdfSnapshotSource, Tender};
use std::{fs, path::PathBuf};

fn main() {
    let mut args = std::env::args_os().skip(1);
    let source = fs::read(args.next().unwrap()).unwrap();
    let dir = PathBuf::from(args.next().unwrap());
    fs::create_dir_all(&dir).unwrap();
    let mut doc = Tender::decode(&source).unwrap();
    doc.title = "Änderung — façade".into();
    doc.items[1].description = "Long special description Zürich façade. ".repeat(250);
    let document = doc.encode().unwrap();
    let original = b"source\0bytes\xff";
    let captured = PdfSnapshotSource::admit(&doc, &document, Some("736f75726365006279746573ff"), || Ok(())).unwrap();
    fs::write(dir.join("document.json"), &document).unwrap();
    for (name, de, include) in [("en.pdf", false, true), ("de.pdf", true, false)] {
        let source = if include { Some(captured.editable()) } else { None };
        let mut writer = TenderPdf::prepare(&doc, de, source, 128, 16 * 1024 * 1024, || Ok(())).unwrap();
        let mut bytes = Vec::new();
        while let Some(chunk) = writer.next_chunk().unwrap() { bytes.extend_from_slice(&chunk); }
        assert_eq!(writer.extent(), bytes.len());
        let recovered = decode_tender_pdf(&bytes, || Ok(())).unwrap();
        if include {
            let recovered = recovered.unwrap();
            assert_eq!(recovered.tender, doc);
            assert_eq!(recovered.document, document);
            assert_eq!(recovered.original.unwrap(), original);
        } else { assert!(recovered.is_none()); }
        fs::write(dir.join(name), bytes).unwrap();
    }
    let mut refused = TenderPdf::prepare(&doc, false, None, 128, 1, || Ok(())).unwrap();
    assert!(refused.next_chunk().is_err());
    assert!(refused.next_chunk().is_err());
    let original_doc = Tender::decode(&source).unwrap();
    let wrong = PdfEditableSource::admit(&original_doc, &source, None).unwrap();
    assert!(TenderPdf::prepare(&doc, false, Some(wrong), 128, 16 * 1024 * 1024, || Ok(())).is_err());
    let mut checkpoints = 0;
    assert!(TenderPdf::prepare(&doc, false, None, 128, 16 * 1024 * 1024, || { checkpoints += 1; if checkpoints == 10 { Err("cancelled".into()) } else { Ok(()) } }).is_err());
}
