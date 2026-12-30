//! 🧪️ The optimise command: it asks with both sizes, warns for a signed file, downloads only when confirmed and never delivers a copy that is not smaller.

use super::*;
use semio_s_artifact_stdio_pdf_io_export::standards::v1_7::subsets::base::io::{export::optimise_pdf, import::{decode_pdf, original_custody}};

const BLOATED: &[u8] = include_bytes!("../../../../../🚪️io/📤️export/🧪️tests/🗜️optimise/📄️bloated.pdf");
const SIGNED: &[u8] = include_bytes!("../../../../../🚪️io/📤️export/🧪️tests/🗜️optimise/🔏️signed.pdf");

fn open(bytes: &[u8]) -> PdfSnapshot {
    let snapshot = decode_pdf(bytes).expect("the file opens");
    original_custody::retain_file(bytes, &snapshot.objects);
    snapshot
}

fn report(effects: &[semio_plugin::Effect], key: &str) -> String {
    let [semio_plugin::Effect::OpenDialog { dialog_id, args: Some(args), .. }] = effects else { panic!("expected the dialog") };
    assert_eq!(dialog_id, OPTIMISE_TOOL);
    let entry = args.as_object().unwrap().iter().find(|(name, _)| name == key).unwrap();
    let semio_framework_value::DslValue::String(text) = &entry.1 else { panic!("expected text") };
    text.clone()
}

#[test]
fn sizes_use_the_decimal_mark_of_the_language() {
    assert_eq!(file_size(999, false), "999 B");
    assert_eq!(file_size(40_847, false), "40.8 kB");
    assert_eq!(file_size(2_500_000, true), "2,5 MB");
}

#[test]
fn an_unconfirmed_run_names_both_sizes_in_both_languages_and_warns_for_signatures() {
    let plain = optimise_effects(&open(BLOATED), r#"{"object":"en","text":""}"#).unwrap();
    for (key, before) in [("report_en", "40.8 kB"), ("report_de", "40,8 kB")] {
        assert!(report(&plain, key).contains(before), "{}", report(&plain, key));
    }
    assert!(!report(&plain, "report_en").contains("signed"));
    let signed = optimise_effects(&open(SIGNED), r#"{"object":"de","text":""}"#).unwrap();
    assert!(report(&signed, "report_en").contains("invalidates the signatures"));
    assert!(report(&signed, "report_de").contains("Signaturen ungültig"));
}

#[test]
fn only_the_confirmed_run_downloads_and_never_a_bigger_file() {
    let effects = optimise_effects(&open(BLOATED), r#"{"object":"de","text":"confirmed"}"#).unwrap();
    let [semio_plugin::Effect::DownloadMediaExport { filename, mime_type, .. }] = effects.as_slice() else { panic!("expected one download") };
    assert_eq!((filename.as_str(), mime_type.as_str()), ("optimiert.pdf", "application/pdf"));
    let copy = optimise_pdf(&open(BLOATED)).unwrap().bytes;
    let again = optimise_effects(&open(&copy), r#"{"object":"en","text":"confirmed"}"#).unwrap();
    assert!(matches!(again.as_slice(), [semio_plugin::Effect::Notify { message }] if message.contains("already as small")));
}
