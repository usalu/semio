//! 📄️ PDF 1.7 editor open and re-export laws through the natural file and the paged natural source, including large retained documents and paged decode.

#![allow(dead_code, unused_imports)]

use crate::editor::pdf17::modes::edit;
use crate::editor::pdf17::modes::edit::windows::main;
use crate::standards::v1_7::subsets::base::schema::mutations::PdfMutation;
use crate::standards::v1_7::subsets::base::schema::snapshot::{PdfSnapshot, STDIO_PDF17_DOCUMENT_SCHEMA};
use semio_plugin::{ArtifactEditor, Editor};
use semio_framework_test_fixtures::{fixture_bytes, fixture_text};
#[allow(unused_imports)]
use crate::standards::v1_7::subsets::base::schema::PDF_ARTIFACT_SCHEMA_ID;
#[allow(unused_imports)]
use {semio_plugin::built_to_component_tree, semio_plugin::ArtifactView, semio_plugin::ComponentTree, semio_plugin::ConfigView, semio_framework_artifact_reference::Dialect, semio_plugin::DraftView, semio_plugin::Emit, semio_plugin::Fault, semio_plugin::NoConfig, semio_plugin::NoConfigMutation, semio_plugin::NoDraft, semio_plugin::NoDraftMutation, semio_plugin::NoPresence, semio_plugin::NoPresenceMutation, semio_plugin::NoTransient, semio_plugin::NoTransientMutation, semio_framework_artifact_reference::StandardId, semio_framework_artifact_reference::SubsetId};
#[allow(unused_imports)]
use semio_framework_2d_compute::EngineHandles;
use crate::editor::pdf17::*;


use semio_s_artifact_stdio_pdf_pdf17_editor_test_harness::*;

#[test]
fn natural_file_route_profile_checks_refuse_decrypted_security_state() {
    use crate::standards::v1_7::subsets::{a, e, vt, x};
    use crate::standards::v1_7::subsets::base::io;
    use crate::standards::v1_7::subsets::base::schema::snapshot::{PdfEncryption, PdfEncryptionAlgorithm};
    use semio_framework_diagnostic::Severity;
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../../../../../🧪️tests/🧫️fixtures/🔒️natural-file-profile-encryption/🔣️.json")).unwrap();
    let mut snapshot = io::import::decode_pdf(fixture_bytes!("../../../../../../🧪️tests/🧫️fixtures/✏️edit-existing-pdf/2️⃣two-pages.pdf")).unwrap();
    assert_eq!(fixture["algorithm"], "rc4-128");
    let password = fixture["password"].as_str().unwrap();
    snapshot.encryption = Some(PdfEncryption { algorithm: PdfEncryptionAlgorithm::Rc4_128, permissions: -1, user_password: password.into(), owner_password: None, encrypt_metadata: true });
    let encrypted = <Pdf17Editor as ArtifactEditor>::encode_natural_file(&snapshot).unwrap();
    assert_eq!(semio_s_artifact_stdio_pdf_test_oracle::standards::v1_7::subsets::base::encryption_present(&encrypted).unwrap(), fixture["encrypted"].as_bool().unwrap());
    let marker = fixture["secretRefusal"].as_str().unwrap();
    let retry = |secret: &str| [b"%SEMIO-OPEN-SECRET-1\0".as_slice(), &(secret.len() as u16).to_be_bytes(), secret.as_bytes(), &encrypted].concat();
    let refusal = <Pdf17Editor as ArtifactEditor>::decode_natural_file(&encrypted).unwrap_err();
    assert!(refusal.to_string().contains(marker));
    let refusal = <Pdf17Editor as ArtifactEditor>::decode_natural_file(&retry(fixture["wrongPassword"].as_str().unwrap())).unwrap_err();
    assert!(refusal.to_string().contains(marker));
    let decoded_retry = <Pdf17Editor as ArtifactEditor>::decode_natural_file(&retry(password)).unwrap();
    let decoded = io::import::decode_pdf_with_password(&encrypted, password).unwrap();
    assert_eq!(decoded_retry, decoded);
    assert!(decoded.encryption.is_some());
    let checkers: [(&str, fn(&PdfSnapshot) -> Vec<semio_framework_diagnostic::Diagnostic>); 4] = [
        ("a", a::io::check_pdf_a_conformance),
        ("x", x::io::check_x_conformance),
        ("e", e::io::check_e_conformance),
        ("vt", vt::io::check_vt_conformance),
    ];
    for profile in fixture["profiles"].as_array().unwrap() {
        let id = profile["id"].as_str().unwrap();
        let code = profile["code"].as_str().unwrap();
        let checker = checkers.iter().find(|(candidate, _)| *candidate == id).unwrap().1;
        assert!(checker(&decoded).iter().any(|issue| issue.code.0 == code && matches!(issue.severity, Severity::Error | Severity::Fatal)), "{id} must refuse actual encrypted input after the security dictionary is lifted into typed state");
        let mut plain = decoded.clone();
        plain.encryption = None;
        assert!(!checker(&plain).iter().any(|issue| issue.code.0 == code), "{id} must not invent encryption for a plain retained document");
    }
}

#[semio_framework_async_macros::async_test]
async fn open_turns_are_proportional_to_the_page_count_at_120_pages() { open_cost_scales_with(120).await }

#[semio_framework_async_macros::async_test]
async fn open_turns_are_proportional_to_the_page_count_at_600_pages() { open_cost_scales_with(600).await }

/// 🌐️ The browser file chooser hands the guest a sealed paged natural source; opening it under the browser's one-MiB turn fuel completes in bounded turns, so no decoder quote can exceed what a turn can fund.
#[semio_framework_async_macros::async_test]
async fn natural_source_route_opens_a_pdf_under_the_browser_turn_fuel() {
    use semio_plugin::artifact_app_laws as laws;
    let input = fixture_bytes!("../../../../../../🧪️tests/🧫️fixtures/✏️edit-existing-pdf/2️⃣two-pages.pdf");
    let policy = semio_s_artifact_stdio_contract::testing::mounted_policy();
    let mut scope = laws::OriginalFixtureScope::admit();
    let mut app = open_registered_pdf_through(input.to_vec(), 2, &mut scope, PdfIntake::NaturalSource, BROWSER_TURN_FUEL).await;
    assert_eq!(app.snapshot().expect("the paged PDF is ready").pages.len(), 2);
    laws::close_registered_fixture_app(&mut app, policy, scope.cx()).expect("registered PDF editor closes");
}

/// 🔑️ Opens a protected PDF through the same paged input and admission grants used by the browser file chooser.
#[semio_framework_async_macros::async_test]
async fn natural_source_route_accepts_a_protected_pdf_with_the_correct_secret() {
    use crate::standards::v1_7::subsets::base::{io, schema::snapshot::{PdfEncryption, PdfEncryptionAlgorithm}};
    use semio_plugin::artifact_app_laws as laws;
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../../../../../🧪️tests/🧫️fixtures/🔒️natural-file-profile-encryption/🔣️.json")).unwrap();
    let password = fixture["password"].as_str().unwrap();
    let expected_pages = fixture["expectedPages"].as_u64().unwrap() as usize;
    let input = fixture_bytes!("../../../../../../🧪️tests/🧫️fixtures/✏️edit-existing-pdf/2️⃣two-pages.pdf");
    let mut clear = io::import::decode_pdf(input).unwrap();
    clear.encryption = Some(PdfEncryption { algorithm: PdfEncryptionAlgorithm::Rc4_128, permissions: -1, user_password: password.into(), owner_password: None, encrypt_metadata: true });
    let encrypted = <Pdf17Editor as ArtifactEditor>::encode_natural_file(&clear).unwrap();
    let independent = semio_s_artifact_stdio_pdf_test_oracle::standards::v1_7::subsets::base::reference_encrypted_page_text(&encrypted, password).unwrap();
    let envelope = [b"%SEMIO-OPEN-SECRET-1\0".as_slice(), &(password.len() as u16).to_be_bytes(), password.as_bytes(), &encrypted].concat();
    let mut scope = laws::OriginalFixtureScope::admit();
    let mut app = open_registered_pdf_through(envelope, expected_pages, &mut scope, PdfIntake::NaturalSource, BROWSER_TURN_FUEL).await;
    let opened = app.snapshot().expect("protected PDF published");
    assert_eq!(opened.encryption.as_ref().unwrap().algorithm, PdfEncryptionAlgorithm::Rc4_128);
    for (index, expected) in independent.iter().enumerate() {
        let actual = io::import::page_text(&opened, index).unwrap();
        assert_eq!(actual.split_whitespace().collect::<Vec<_>>(), expected.split_whitespace().collect::<Vec<_>>());
    }
    laws::close_registered_fixture_app(&mut app, semio_s_artifact_stdio_contract::testing::mounted_policy(), scope.cx()).expect("registered PDF editor closes");
}

/// 📎️ An authored AES file preserves its listed attachment through bounded natural-file reopen.
#[semio_framework_async_macros::async_test]
async fn natural_source_route_reopens_an_authored_aes_attachment() {
    use crate::standards::v1_7::subsets::base::{io, schema::snapshot::{PdfEmbeddedFile, PdfEncryption, PdfEncryptionAlgorithm}};
    use semio_plugin::artifact_app_laws as laws;
    use semio_s_artifact_stdio_pdf_test_oracle::standards::v1_7::subsets::base::reference_encrypted_attachments;
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../../../../../🧪️tests/🧫️fixtures/🔒️natural-file-profile-encryption/🔣️.json")).unwrap();
    let password = fixture["password"].as_str().unwrap();
    let input = fixture_bytes!("../../../../../../🧪️tests/🧫️fixtures/✏️edit-existing-pdf/2️⃣two-pages.pdf");
    let mut clear = io::import::decode_pdf(input).unwrap();
    let attachment = &fixture["attachment"];
    let name = attachment["id"].as_str().unwrap();
    let content = attachment["text"].as_str().unwrap().as_bytes();
    clear.embedded_files.push(PdfEmbeddedFile {
        id: name.into(), file_name: name.into(), description: None,
        mime_type: Some(attachment["mimeType"].as_str().unwrap().into()), data: content.to_vec(),
        creation_date: None, modification_date: None, relationship: None, listed: true,
    });
    for algorithm in [PdfEncryptionAlgorithm::Aes128, PdfEncryptionAlgorithm::Aes256] {
        clear.encryption = Some(PdfEncryption { algorithm, permissions: -1, user_password: password.into(), owner_password: None, encrypt_metadata: true });
        let encrypted = <Pdf17Editor as ArtifactEditor>::encode_natural_file(&clear).unwrap();
        let reference = reference_encrypted_attachments(&encrypted, password).unwrap();
        assert_eq!(reference, [content.to_vec()]);
        let envelope = [b"%SEMIO-OPEN-SECRET-1\0".as_slice(), &(password.len() as u16).to_be_bytes(), password.as_bytes(), &encrypted].concat();
        let mut scope = laws::OriginalFixtureScope::admit();
        let mut app = open_registered_pdf_through(envelope, clear.pages.len(), &mut scope, PdfIntake::NaturalSource, BROWSER_TURN_FUEL).await;
        let opened = app.snapshot().expect("authored encrypted PDF published");
        assert_eq!(opened.embedded_files, clear.embedded_files);
        assert_eq!(opened.embedded_files[0].data, reference[0]);
        laws::close_registered_fixture_app(&mut app, semio_s_artifact_stdio_contract::testing::mounted_policy(), scope.cx()).expect("registered PDF editor closes");
    }
}

#[semio_framework_async_macros::async_test]
async fn natural_file_route_opens_large_retained_vector_document_and_reexports() {
    use crate::standards::v1_7::subsets::base::{io::import::decode_pdf, schema::snapshot::PdfOp};
    use semio_plugin::{artifact_app_laws as laws, PluginApp};
    use semio_s_artifact_stdio_pdf_test_oracle::standards::v1_7::subsets::base::project_pdf_1_7;
    let fixtures: serde_json::Value = serde_json::from_str(fixture_text!("../../../../../../🧪️tests/🧫️fixtures/📄️natural-file-edit/🔣️.json")).unwrap();
    let spec = &fixtures["largeVector"];
    let input = large_pdf(spec);
    assert_eq!(input.len(), spec["byteLength"].as_u64().unwrap() as usize);
    let pages = spec["pageCount"].as_u64().unwrap() as usize;
    let lines = spec["segmentCount"].as_u64().unwrap() as usize;
    let reference = decode_pdf(&input).expect("the cold PDF reader projects the fixture");
    let oracle: serde_json::Value = serde_json::from_str(&project_pdf_1_7(&input).unwrap().to_string()).unwrap();
    assert_eq!(oracle["pageCount"].as_u64().unwrap() as usize, pages);
    let mut scope = laws::OriginalFixtureScope::admit();
    let mut app = open_registered_pdf(input, pages, &mut scope).await;
    let snapshot = app.snapshot().unwrap();
    assert_eq!(snapshot.pages, reference.pages);
    assert_eq!(snapshot.objects, reference.objects);
    assert_eq!(snapshot.trailer, reference.trailer);
    assert_eq!(snapshot.admitted_stream_roles, reference.admitted_stream_roles);
    assert_eq!(snapshot.pages.last().unwrap().content.iter().filter(|operator| matches!(operator, PdfOp::LineTo { .. })).count(), lines);
    let artifact = semio_s_artifact_stdio_contract::testing::with_encoding_async(async |owner| {
        PluginApp::produce_media(&mut app, semio_plugin::NATURAL_FILE_PORT, owner, scope.cx()).await
    }).await.expect("controlled PDF reexports").expect("natural PDF output is present");
    let saved: serde_json::Value = serde_json::from_str(&project_pdf_1_7(&artifact.data).unwrap().to_string()).unwrap();
    assert_eq!(saved["pageCount"].as_u64().unwrap() as usize, pages);
    assert_eq!(decode_pdf(&artifact.data).unwrap().pages, reference.pages);
    laws::close_registered_fixture_app(&mut app, semio_s_artifact_stdio_contract::testing::mounted_policy(), scope.cx()).expect("large editor closes");
}

#[semio_framework_async_macros::async_test]
async fn natural_file_route_opens_large_retained_type1_document_and_reexports() {
    use crate::standards::v1_7::subsets::base::{io::import::decode_pdf, schema::snapshot::PdfFontKind};
    use semio_plugin::{artifact_app_laws as laws, PluginApp};
    use semio_s_artifact_stdio_pdf_test_oracle::standards::v1_7::subsets::base::project_pdf_1_7;

    let corpus: serde_json::Value = serde_json::from_str(fixture_text!("../../../../../../🧪️tests/🧫️fixtures/📄️natural-file-edit/🔣️.json")).unwrap();
    let spec = &corpus["largeType1"];
    let pages = spec["pageCount"].as_u64().unwrap() as usize;
    let input = large_pdf(spec);
    assert!(input.len() > spec["minimumByteLength"].as_u64().unwrap() as usize);
    let reference = decode_pdf(&input).unwrap();
    let check_independent_text = |bytes: &[u8]| {
        let witness: serde_json::Value = serde_json::from_str(&project_pdf_1_7(bytes).unwrap().to_string()).unwrap();
        let actual = witness["pages"].as_array().unwrap();
        assert_eq!(actual.len(), pages);
        for (index, page) in actual.iter().enumerate() {
            assert_eq!(page["text"].as_array().unwrap().as_slice(), &[serde_json::Value::String(pdf_page_label(spec, index))]);
        }
    };
    check_independent_text(&input);
    let mut scope = laws::OriginalFixtureScope::admit();
    let mut app = open_registered_pdf(input, pages, &mut scope).await;
    let snapshot = app.snapshot().unwrap();
    assert_eq!(snapshot.pages, reference.pages);
    assert_eq!(snapshot.fonts, reference.fonts);
    assert_eq!(snapshot.objects, reference.objects);
    assert_eq!(snapshot.trailer, reference.trailer);
    assert_eq!(snapshot.admitted_stream_roles, reference.admitted_stream_roles);
    let [font] = snapshot.fonts.as_slice() else { panic!("expected the shared Type1 font"); };
    assert_eq!(font.id, spec["font"]["name"].as_str().unwrap());
    assert!(matches!(&font.kind, PdfFontKind::Type1 { base_font, .. } if base_font == spec["font"]["face"].as_str().unwrap()));
    for (index, page) in snapshot.pages.iter().enumerate() {
        assert_eq!(page.text().trim(), pdf_page_label(spec, index));
    }
    let artifact = semio_s_artifact_stdio_contract::testing::with_encoding_async(async |owner| {
        PluginApp::produce_media(&mut app, semio_plugin::NATURAL_FILE_PORT, owner, scope.cx()).await
    }).await.expect("controlled text PDF reexports").expect("natural PDF output is present");
    check_independent_text(&artifact.data);
    assert_eq!(decode_pdf(&artifact.data).unwrap().pages, reference.pages);
    laws::close_registered_fixture_app(&mut app, semio_s_artifact_stdio_contract::testing::mounted_policy(), scope.cx()).expect("large text editor closes");
}

#[semio_framework_async_macros::async_test]
async fn natural_file_route_opens_reexports_and_reopens_large_sampled_images() {
    use crate::standards::v1_7::subsets::base::{
        io::import::decode_pdf, schema::{snapshot::{ObjRef, PdfOp}, stream_roles::PdfStreamRoleValue},
    };
    use semio_plugin::{artifact_app_laws as laws, PluginApp};
    use semio_s_artifact_stdio_pdf_test_oracle::standards::v1_7::subsets::base::{project_pdf_1_7, reference_image_sample_streams};

    let spec: serde_json::Value = serde_json::from_str(fixture_text!("../../../../../../🧪️tests/🧫️fixtures/🎞️controlled-images/🔣️.json")).unwrap();
    for mixed in [false, true] {
        let (input, samples) = sampled_fixture_bytes(&spec, mixed);
        assert!(input.len() > spec["minimumByteLength"].as_u64().unwrap() as usize);
        assert_eq!(reference_image_sample_streams(&input).unwrap(), samples);
        let verify_text = |data: &[u8]| {
            if mixed {
                let projected: serde_json::Value = serde_json::from_str(&project_pdf_1_7(data).unwrap().to_string()).unwrap();
                for (page, text) in projected["pages"].as_array().unwrap().iter().zip(spec["mixedText"].as_array().unwrap()) {
                    assert_eq!(page["text"].as_array().unwrap().as_slice(), std::slice::from_ref(text));
                }
            }
        };
        verify_text(&input);
        let cold = decode_pdf(&input).unwrap();
        let pages = spec["pages"].as_array().unwrap();
        let mut scope = laws::OriginalFixtureScope::admit();
        let mut app = open_registered_pdf(input, pages.len(), &mut scope).await;
        let mounted = app.snapshot().unwrap();
        assert_eq!(mounted.pages, cold.pages);
        assert_eq!(mounted.images, cold.images);
        assert_eq!(mounted.fonts, cold.fonts);
        assert_eq!(mounted.objects, cold.objects);
        assert_eq!(mounted.trailer, cold.trailer);
        assert_eq!(mounted.admitted_stream_roles, cold.admitted_stream_roles);
        for (image, role) in mounted.images.iter().zip(&mounted.admitted_stream_roles) {
            let spec = spec["images"].as_array().unwrap().iter().find(|spec| spec["name"].as_str() == Some(image.id.as_str())).unwrap();
            assert_eq!(role.identity.owner, ObjRef { num: spec["object"].as_u64().unwrap() as u32, gen: 0 });
            assert!(role.identity.path.is_empty());
            assert_eq!(role.dependencies.as_slice(), std::slice::from_ref(&role.identity));
            assert!(matches!(&role.value, PdfStreamRoleValue::Image { image: owned } if **owned == *image));
        }
        for (page, expected) in mounted.pages.iter().zip(pages) {
            let image = expected["image"].as_u64().unwrap() as usize;
            let name = spec["images"][image]["name"].as_str().unwrap();
            assert!(matches!(page.content.iter().skip(1).take(2).collect::<Vec<_>>().as_slice(), [PdfOp::Transform { matrix }, PdfOp::PaintXObject { name: actual }]
                if actual == name && *matrix == [72., 0., 0., 72., 20., 20.]));
        }

        let artifact = semio_s_artifact_stdio_contract::testing::with_encoding_async(async |owner| {
            PluginApp::produce_media(&mut app, semio_plugin::NATURAL_FILE_PORT, owner, scope.cx()).await
        }).await.expect("mounted PDF reexports").expect("natural PDF output");
        assert_eq!(reference_image_sample_streams(&artifact.data).unwrap(), samples);
        verify_text(&artifact.data);
        let policy = semio_s_artifact_stdio_contract::testing::mounted_policy();
        laws::close_registered_fixture_app(&mut app, policy, scope.cx()).expect("original image editor closes");
        let mut reopened = open_registered_pdf(artifact.data, pages.len(), &mut scope).await;
        assert_eq!(reopened.snapshot().unwrap().images, cold.images);
        assert_eq!(reopened.snapshot().unwrap().pages, cold.pages);
        laws::close_registered_fixture_app(&mut reopened, policy, scope.cx()).expect("reopened image editor closes");
    }
}

//#endregion 🧪️Controlled image natural file

/// 📚️ A 963-byte file fits in one 4096-unit browser step, so a decoder that stops unpaid `More` replies finishes in at most 128 host turns.
#[test]
fn paged_natural_decode_of_the_browser_contract_terminates_with_every_page() {
    use semio_plugin::artifact_app_laws::OriginalWorkFixture;
    use semio_plugin::app::NATURAL_SOURCE_TOOL_CONTRACT;

    let input = fixture_bytes!("../../../../../../🧪️tests/🧫️fixtures/✏️edit-existing-pdf/2️⃣two-pages.pdf");
    let (opened, mut scope, turns) = paged_pdf_snapshot_under(input, NATURAL_SOURCE_TOOL_CONTRACT, 1_000);
    assert!(turns <= 128, "browser contract used {turns} continuations");
    let projected: serde_json::Value = serde_json::from_str(&semio_s_artifact_stdio_pdf_test_oracle::standards::v1_7::subsets::base::project_pdf_1_7(input).expect("lopdf reads the fixture").to_string()).unwrap();
    assert_eq!(opened.pages.len(), 2);
    assert_eq!(opened.pages.len() as u64, projected["pageCount"].as_u64().unwrap());
    assert_eq!(opened, <Pdf17Editor as ArtifactEditor>::decode_natural_file(input).unwrap());
    scope.retire_owned(opened, OriginalWorkFixture::stock());
    scope.finish();
}

#[test]
fn paged_natural_decode_round_trips_a_large_original_image_exactly() {
    use crate::standards::v1_7::subsets::base::{io::{export::encode_pdf, import::decode_pdf}, schema::snapshot::PdfObject};
    use semio_plugin::artifact_app_laws::OriginalWorkFixture;

    let law: serde_json::Value = serde_json::from_str(fixture_text!("../../../../../../🧪️tests/🧫️fixtures/🏞️large-original-image/🔣️.json")).unwrap();
    let (input, image) = large_original_image_pdf(&law);
    let fnv = format!("{:016x}", input.iter().fold(0xCBF2_9CE4_8422_2325u64, |hash, byte| (hash ^ u64::from(*byte)).wrapping_mul(0x0000_0100_0000_01B3)));
    assert_eq!((input.len() as u64, fnv.as_str()), (law["sourceBytes"].as_u64().unwrap(), law["sourceFnv1a64"].as_str().unwrap()));
    assert_eq!(image.len() as u64, law["imageBytes"].as_u64().unwrap());
    let largest = |snapshot: &PdfSnapshot| snapshot.objects.iter().filter_map(|object| match &object.value {
        PdfObject::Stream { data, .. } => Some(data.to_vec_owner()),
        _ => None,
    }).max_by_key(Vec::len).unwrap();

    let (opened, scope, open_turns) = paged_pdf_snapshot(&input);
    assert!(open_turns <= 4_700, "the 9 MiB image opened in {open_turns} host turns under the browser grants");
    assert_eq!(opened, decode_pdf(&input).unwrap());
    assert_eq!(opened.pages.len() as u64, law["pageCount"].as_u64().unwrap());
    assert!(largest(&opened) == image, "the paged open retains every decoded image sample");
    let saved = encode_pdf(&opened).unwrap();
    if let Some(path) = std::env::var_os("SEMIO_LARGE_ORIGINAL_IMAGE_SAVED") { std::fs::write(path, &saved).unwrap(); }
    let (reopened, reopened_scope, reopen_turns) = paged_pdf_snapshot(&saved);
    assert!(reopen_turns <= 4_700, "the saved 9 MiB image reopened in {reopen_turns} host turns");
    assert!(largest(&reopened) == image, "the saved PDF reopens with exactly the original image samples");
    assert_eq!(reopened.pages, opened.pages);
    let stock = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close;
    let (mut scope, mut reopened_scope) = (scope, reopened_scope);
    scope.retire_owned(opened, stock);
    scope.finish();
    reopened_scope.retire_owned(reopened, stock);
    reopened_scope.finish();
}

/// 🛑️ A large paged open that is cancelled mid-operation stops consuming work at its next step, reports no further progress, and retires every byte it owns through the bounded close path.
#[test]
fn paged_natural_decode_of_a_large_original_image_honours_cancellation_mid_operation() {
    use semio_plugin::NaturalFileDecodeStep;

    let law: serde_json::Value = serde_json::from_str(fixture_text!("../../../../../../🧪️tests/🧫️fixtures/🏞️large-original-image/🔣️.json")).unwrap();
    let (input, _) = large_original_image_pdf(&law);
    let (mut scope, mut decoder, granted) = admit_paged_decoder(&input, semio_plugin::app::NATURAL_SOURCE_TOOL_CONTRACT);
    let mut reported = 0;
    for _ in 0..16 {
        match scope.turn(granted, |cx| Ok(decoder.advance(cx).unwrap())).unwrap() {
            NaturalFileDecodeStep::Progress(progress) => reported = progress.completed_work_units,
            NaturalFileDecodeStep::Yield => {}
            NaturalFileDecodeStep::Complete { .. } => panic!("a 9 MiB image cannot open within 16 host turns"),
        }
    }
    assert!(reported > 0 && reported < input.len() as u64, "the open is mid-operation, {reported} of {} units", input.len());
    semio_framework_async::poll::resolve_ready(scope.cancel().cancel());
    let after = scope.turn(granted, |cx| Ok(decoder.advance(cx).unwrap())).unwrap();
    assert!(matches!(after, NaturalFileDecodeStep::Yield), "a cancelled decoder consumes no further work");
    let turns = close_paged_decoder(&mut scope, decoder, granted);
    assert!(turns < LARGE_DOCUMENT_TURN_LIMIT * 8, "the cancelled open retired in {turns} host turns");
    scope.finish();
}
