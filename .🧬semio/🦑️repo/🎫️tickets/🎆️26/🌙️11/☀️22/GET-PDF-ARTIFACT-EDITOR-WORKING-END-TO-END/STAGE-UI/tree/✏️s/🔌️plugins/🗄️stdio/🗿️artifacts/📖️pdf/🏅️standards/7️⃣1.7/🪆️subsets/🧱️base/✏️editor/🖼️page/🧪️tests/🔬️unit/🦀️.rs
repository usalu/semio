use crate::standards::v1_7::subsets::base::schema::mutations::set_font::SetFont;
use crate::standards::v1_7::subsets::base::schema::snapshot::{PdfAnnotation, PdfAppearanceEntry, PdfBaseEncoding, PdfColorSpace, PdfDestination, PdfEncryptionAlgorithm, PdfFont, PdfLineCap, PdfFontKind, PdfFontProgram, PdfFormFieldKind, PdfFunction, PdfFormXObject, PdfImageBody, PdfImageMask, PdfObject, PdfOpenAction, PdfPatternKind, PdfSimpleEncoding, PdfPageLabelStyle, PdfShadingKind};
use crate::standards::v1_7::subsets::base::schema::snapshot::PdfSnapshot;
use semio_ui_locale::Locale;
use serde_json::Value;
#[allow(unused_imports)]
use crate::standards::v1_7::subsets::base::schema::diff::PdfPageBox;
#[allow(unused_imports)]
use crate::standards::v1_7::subsets::base::schema::mutations::{insert_object::InsertObject, insert_page::InsertPage, move_page::MovePage, remove_catalog_entry::RemoveCatalogEntry, remove_object::RemoveObject, remove_embedded_file::RemoveEmbeddedFile, remove_named_destination::RemoveNamedDestination, remove_page::RemovePage, replace_page::ReplacePage, remove_trailer_entry::RemoveTrailerEntry, set_annotation::SetAnnotation, set_embedded_file::SetEmbeddedFile, set_acro_form::SetAcroForm, set_document_id::SetDocumentId, set_color_space::SetColorSpace, set_catalog_entry::SetCatalogEntry, set_encryption::SetEncryption, set_ext_g_state::SetExtGState, set_form::SetForm, set_trailer_entry::SetTrailerEntry, set_open_action::SetOpenAction, set_output_intents::SetOutputIntents, set_pattern::SetPattern, set_properties::SetProperties, set_image::SetImage, set_info::SetInfo, set_language::SetLanguage, set_mark_info::SetMarkInfo, set_metadata::SetMetadata, set_named_destination::SetNamedDestination, set_object_value::SetObjectValue, set_optional_content::SetOptionalContent, set_outlines::SetOutlines, set_page_box::SetPageBox, set_page_content::SetPageContent, set_page_labels::SetPageLabels, set_page_layout::SetPageLayout, set_page_media_box::SetPageMediaBox, set_page_mode::SetPageMode, set_page_rotation::SetPageRotation, set_page_user_unit::SetPageUserUnit, set_shading::SetShading, set_viewer_preferences::SetViewerPreferences, PdfMutation};
#[allow(unused_imports)]
use crate::standards::v1_7::subsets::base::schema::snapshot::{ObjRef, PdfAction, PdfAppearance, PdfBorderStyle, PdfCharProc, PdfDate, PdfDestinationFit, PdfDictEntry, PdfEmbeddedFile, PdfEncryption, PdfExtGState, PdfFileSpecification, PdfLineJoin, PdfFontDescriptor, PdfFormField, PdfMarkInfo, PdfMarkupAnnotation, PdfMatrix, PdfNamedColorSpace, PdfNamedDestination, PdfNamedProperties, PdfOutputIntent, PdfPattern, PdfOptionalContentGroup, PdfOutlineItem, PdfPageLabelRange, PdfTextArrayItem, PdfTransparencyGroup, PdfViewerPreferences, PDF_IDENTITY_MATRIX};
#[allow(unused_imports)]
use semio_plugin::plugin_app_close_prelude as ui;
#[allow(unused_imports)]
use semio_plugin::ActionArgDef;
#[allow(unused_imports)]
use semio_plugin::ActionDefinition;
#[allow(unused_imports)]
use semio_plugin::ActionId;
#[allow(unused_imports)]
use semio_plugin::ActionKind;
#[allow(unused_imports)]
use semio_plugin::Buildable;
#[allow(unused_imports)]
use semio_plugin::Canvas2dScene;
#[allow(unused_imports)]
use semio_plugin::Fault;
#[allow(unused_imports)]
use semio_plugin::FaultCode;
#[allow(unused_imports)]
use semio_plugin::FaultOrigin;
#[allow(unused_imports)]
use semio_plugin::HasBase;
#[allow(unused_imports)]
use semio_plugin::HasChildren;
#[allow(unused_imports)]
use semio_ui_locale::LocalizedLabel;
#[allow(unused_imports)]
use semio_plugin::PluginAssemblyError;
#[allow(unused_imports)]
use semio_plugin::SurfaceKind;
#[allow(unused_imports)]
use semio_plugin::UiAssemblyResult;
#[allow(unused_imports)]
use semio_plugin::UiMapBuilder;
#[allow(unused_imports)]
use semio_plugin::UiText;
#[allow(unused_imports)]
use semio_plugin::UiValue;
#[allow(unused_imports)]
use semio_plugin::WindowKindDefinition;
#[allow(unused_imports)]
use semio_plugin::WindowLayout;
#[allow(unused_imports)]
#[allow(unused_imports)]
#[allow(unused_imports)]
#[allow(unused_imports)]
#[allow(unused_imports)]
#[allow(unused_imports)]
use semio_plugin::WindowOptions;
#[allow(unused_imports)]
use serde_json::json;
use crate::editor::page::{inspector};
use crate::editor::page::*;
use crate::standards::v1_7::subsets::base::io::mutation_bridge::apply_pdf_mutation;
use crate::standards::v1_7::subsets::base::schema::snapshot::{pack_samples, PdfContent, PdfAnnotationKind, PdfImage, PdfOp, PdfPage, PdfPageLayout, PdfPageMode, PdfTextString};

fn apply(snapshot: &mut PdfSnapshot, edit: PdfPageEdit) {
    let mutations = apply_payload(snapshot, &edit.action, &edit.payload).expect("page edit");
    for mutation in &mutations {
        apply_pdf_mutation(snapshot, mutation);
    }
}

fn args(entries: Vec<(&str, semio_framework_value::DslValue)>) -> semio_framework_value::DslValue {
    semio_framework_value::DslValue::Object(entries.into_iter().map(|(key, value)| (key.to_string(), value)).collect())
}

/// 📖️ The plain page column, named by the laws that paint and pick without a view.
fn in_column(snapshot: &PdfSnapshot) -> PageSheet {
    PageSheet::arranged(snapshot, PageLayout::COLUMN)
}

fn sample() -> PdfSnapshot {
    let mut snapshot = PdfSnapshot::default();
    let mut page = PdfPage::new(200.0, 300.0);
    page.content = vec![
        PdfOp::SetFillRgb { r: 0.2, g: 0.3, b: 0.4 },
        PdfOp::Rectangle { x: 10.0, y: 20.0, width: 30.0, height: 40.0 },
        PdfOp::Fill,
        PdfOp::Save,
        PdfOp::Transform { matrix: [50.0, 0.0, 0.0, 40.0, 60.0, 70.0] },
        PdfOp::PaintXObject { name: "Im1".into() },
        PdfOp::Restore,
        PdfOp::BeginText,
        PdfOp::SetFont { name: "F1".into(), size: 12.0 },
        PdfOp::SetTextMatrix { matrix: [1.0, 0.0, 0.0, 1.0, 15.0, 250.0] },
        PdfOp::ShowText { text: PdfTextString::text("Hello") },
        PdfOp::EndText,
    ].into();
    snapshot.pages.push(page);
    snapshot.images.push(PdfImage::rgb8("Im1", 2, 2, vec![255; 12]));
    snapshot.fonts.push(crate::standards::v1_7::subsets::base::schema::snapshot::PdfFont::standard("F1", "Helvetica"));
    snapshot
}

#[test]
fn clipboard_copy_cut_and_paste_preserve_other_page_objects() {
    let mut doc = sample();
    let original = objects(&doc).into_iter().find(|object| object.kind == ObjectKind::Text).unwrap();
    let ids = [original.id.clone()];
    let fragment = clipboard::copy(&doc, &ids, "pdf").unwrap();
    assert_eq!(fragment.dsl_text, "Hello");
    for change in clipboard::cut(&doc, &ids).unwrap() {
        apply_pdf_mutation(&mut doc, &change);
    }
    assert!(!objects(&doc).iter().any(|object| object.text == "Hello"));
    let placement = semio_plugin::kernel::PastePlacement { position: Some([30.0, 80.0, 0.0]), ..Default::default() };
    for change in clipboard::paste(&doc, &fragment, &placement).unwrap() {
        apply_pdf_mutation(&mut doc, &change);
    }
    let restored = objects(&doc);
    let text = restored.iter().find(|object| object.text == "Hello").unwrap();
    assert_eq!((text.x, text.y, text.font_size, text.fill), (30.0, 80.0, original.font_size, original.fill));
    assert!(restored.iter().any(|object| object.kind == ObjectKind::Vector));
    assert!(restored.iter().any(|object| object.kind == ObjectKind::Image));
}

#[test]
fn clipboard_places_a_painted_rectangle_at_its_top_right_anchor() {
    use crate::standards::v1_7::subsets::base::io::{export::encode_pdf, import::decode_pdf};
    use semio_plugin::kernel::{PasteAnchor, PastePlacement};
    let mut doc = sample();
    let page = &mut doc.pages[0];
    let mut ops: Vec<_> = page.content.iter().cloned().collect();
    ops.splice(1..3, [
        PdfOp::Save,
        PdfOp::Transform { matrix: [1.5, 0.0, 0.25, 1.25, 3.0, 7.0] },
        PdfOp::Rectangle { x: 10.0, y: 20.0, width: 30.0, height: 40.0 },
        PdfOp::ClosePath,
        PdfOp::SetStrokeRgb { r: 1.0, g: 0.0, b: 0.0 },
        PdfOp::SetLineWidth { width: 2.0 },
        PdfOp::SetLineJoin { join: PdfLineJoin::Round },
        PdfOp::FillStroke,
        PdfOp::Restore,
    ]);
    ops.extend([PdfOp::Transform { matrix: [1.0, 0.0, 0.0, 1.0, 67.0, 31.0] }]);
    page.content = ops.into();
    let originals = objects(&doc);
    let rectangle = originals.iter().find(|object| object.kind == ObjectKind::Vector).unwrap();
    let image = originals.iter().find(|object| object.kind == ObjectKind::Image).unwrap();
    let mixed = [rectangle.id.clone(), image.id.clone()];
    assert!(clipboard::copy(&doc, &mixed, "pdf").is_ok());
    let ids = [rectangle.id.clone()];
    let fragment = clipboard::copy(&doc, &ids, "pdf").unwrap();
    for mutation in clipboard::cut(&doc, &ids).unwrap() { apply_pdf_mutation(&mut doc, &mutation); }
    assert!(objects(&doc).iter().all(|object| object.kind != ObjectKind::Vector));
    let placement = PastePlacement { anchor: PasteAnchor::TopRight, position: Some([150.0, 150.0, 0.0]) };
    for mutation in clipboard::paste(&doc, &fragment, &placement).unwrap() { apply_pdf_mutation(&mut doc, &mutation); }
    let reopened = decode_pdf(&encode_pdf(&doc).unwrap()).unwrap();
    let objects = objects(&reopened);
    let placed = objects.iter().find(|object| object.kind == ObjectKind::Vector).unwrap();
    assert_eq!([placed.x, placed.y, placed.width, placed.height], [95.0, 100.0, 55.0, 50.0]);
    assert_eq!(placed.ctm, [1.5, 0.0, 0.25, 1.25, 75.0, 75.0]);
    assert_eq!(placed.fill, rectangle.fill);
    assert_eq!(placed.stroke, rectangle.stroke);
    assert_eq!(placed.line_width, 2.0);
    assert_eq!(placed.vector_stroke.join, "round");
    assert!(objects.iter().any(|object| object.kind == ObjectKind::Image));
    assert!(objects.iter().any(|object| object.text == "Hello"));
}

#[path = "🧩️content-operations/🦀️.rs"]
mod content_operations;

#[path = "📋️paste-anchors.rs"]
mod paste_anchors;

#[path = "🪟️inspector-sections.rs"]
mod inspector_sections;
use inspector_sections::{action_names, hosted_inspector, section_keys, visit_inspector, window_request};

#[test]
fn clipboard_keeps_positioned_text_and_its_kerning_under_existing_page_state() {
    use crate::standards::v1_7::subsets::base::io::{export::encode_pdf, import::decode_pdf};
    use semio_s_artifact_stdio_pdf_test_oracle::standards::v1_7::subsets::base::project_pdf_1_7;
    let mut doc = sample();
    let content = &mut doc.pages[0].content;
    let mut ops: Vec<_> = content.iter().cloned().collect();
    let show = ops.iter().position(|op| matches!(op, PdfOp::ShowText { .. })).unwrap();
    ops[show] = PdfOp::ShowTextArray { items: vec![
        PdfTextArrayItem::Adjust { amount: -100.0 },
        PdfTextArrayItem::Text { text: "Hel".into() },
        PdfTextArrayItem::Adjust { amount: -900.0 },
        PdfTextArrayItem::Text { text: "lo".into() },
    ] };
    ops.extend([
        PdfOp::Transform { matrix: [2.0, 0.0, 0.0, 2.0, 8.0, 20.0] },
        PdfOp::BeginText,
        PdfOp::SetHorizontalScale { scale: 75.0 },
        PdfOp::SetTextRise { rise: 5.0 },
        PdfOp::EndText,
    ]);
    *content = ops.into();

    let source = objects(&doc).into_iter().find(|object| object.kind == ObjectKind::Text).unwrap();
    let fragment = clipboard::copy(&doc, &[source.id], "pdf").unwrap();
    let placement = semio_plugin::kernel::PastePlacement { position: Some([32.0, 81.0, 0.0]), ..Default::default() };
    for _ in 0..3 {
        for change in clipboard::paste(&doc, &fragment, &placement).unwrap() {
            apply_pdf_mutation(&mut doc, &change);
        }
    }
    let placed: Vec<_> = objects(&doc).into_iter().filter(|object| object.kind == ObjectKind::Text).collect();
    assert_eq!(placed.len(), 4);
    assert_eq!(placed[0].text_transform, source.text_transform);
    for object in &placed[1..] {
        assert_eq!((object.x, object.y), (32.0, 81.0));
        assert!((object.width - source.width).abs() < 1e-8);
        assert_eq!(object.text, "Hello");
    }
    assert_eq!(doc.pages[0].content.iter().filter(|op| matches!(op, PdfOp::Save)).count(), 5);

    let bytes = encode_pdf(&doc).unwrap();
    let projected: Value = serde_json::from_str(&project_pdf_1_7(&bytes).unwrap().to_string()).unwrap();
    let operators = projected["pages"][0]["contentOperators"].as_array().unwrap();
    assert_eq!(operators.iter().filter(|operator| operator.as_str() == Some("TJ")).count(), 4);
    let reopened = objects(&decode_pdf(&bytes).unwrap());
    let text: Vec<_> = reopened.iter().filter(|object| object.kind == ObjectKind::Text).collect();
    assert_eq!(text.len(), placed.len());
    for (saved, expected) in text.iter().zip(&placed) {
        assert_eq!(saved.text, expected.text);
        for (actual, expected) in [(saved.x, expected.x), (saved.y, expected.y), (saved.width, expected.width)] {
            assert!((actual - expected).abs() < 1e-4);
        }
    }
}

#[test]
fn inserted_text_uses_page_coordinates_after_an_imported_transform_and_clip() {
    use crate::standards::v1_7::subsets::base::io::{export::encode_pdf, import::decode_pdf};
    use semio_s_artifact_stdio_pdf_test_oracle::standards::v1_7::subsets::base::reference_page_operator_names;
    let mut doc = sample();
    doc.pages[0].content.extend([
        PdfOp::Transform { matrix: [2.0, 0.0, 0.0, 2.0, 310.0, 140.0] },
        PdfOp::Rectangle { x: 0.0, y: 0.0, width: 10.0, height: 10.0 },
        PdfOp::Clip,
        PdfOp::EndPath,
        PdfOp::BeginText,
        PdfOp::SetTextRise { rise: 5.0 },
        PdfOp::SetHorizontalScale { scale: 75.0 },
        PdfOp::SetTextRenderingMode { mode: 3 },
        PdfOp::EndText,
    ]);
    let original = objects(&doc);
    let edits = [("First", 32.0, 81.0), ("Second", 44.0, 92.0)];
    for (text, x, y) in edits {
        let payload = json!({ "page": 1, "x": x, "y": y, "height": 12, "text": text });
        for mutation in apply_payload(&doc, "insert-text", &payload.to_string()).unwrap() {
            apply_pdf_mutation(&mut doc, &mutation);
        }
    }
    let bytes = encode_pdf(&doc).unwrap();
    let operators = reference_page_operator_names(&bytes).unwrap();
    assert_eq!(operators[0].iter().filter(|name| name.as_str() == "q").count(), 4);
    assert_eq!(operators[0].iter().filter(|name| name.as_str() == "Q").count(), 4);
    let reopened = objects(&decode_pdf(&bytes).unwrap());
    assert_eq!(reopened.len(), original.len() + edits.len());
    for ((text, x, y), object) in edits.into_iter().zip(&reopened[original.len()..]) {
        assert_eq!((object.text.as_str(), object.x, object.y), (text, x, y));
        assert!(object.clip_paths.is_empty() && object.clip_quads.is_empty());
        assert_eq!(object.text_placement.as_ref().unwrap().render_mode, 0);
    }
}

#[test]
fn the_canvas_outlines_every_selected_object_and_paper() {
    let doc = sample();
    let mut ids = objects(&doc).into_iter().map(|object| object.id).collect::<Vec<_>>();
    ids.push("p0:paper".into());
    let paint = canvas_paint(&doc, &in_column(&doc), ids.iter().map(String::as_str), Locale::En);
    for id in ids {
        let outline = format!("{id}.selection");
        assert_eq!(paint.layers.iter().filter(|layer| layer["id"].as_str() == Some(outline.as_str())).count(), 1);
    }
}

#[test]
fn page_lists_text_vector_and_image() {
    let snapshot = sample();
    let found = objects(&snapshot);
    let text = found.iter().find(|object| object.kind == ObjectKind::Text).expect("text");
    let vector = found.iter().find(|object| object.kind == ObjectKind::Vector).expect("vector");
    let image = found.iter().find(|object| object.kind == ObjectKind::Image).expect("image");
    assert_eq!(text.text, "Hello");
    assert!((text.x - 15.0).abs() < 0.01 && (text.y - 250.0).abs() < 0.01);
    assert!((vector.x - 10.0).abs() < 0.01 && (vector.y - 20.0).abs() < 0.01);
    assert!((vector.width - 30.0).abs() < 0.01 && (vector.height - 40.0).abs() < 0.01);
    assert!((image.x - 60.0).abs() < 0.01 && (image.y - 70.0).abs() < 0.01);
    assert!((image.width - 50.0).abs() < 0.01 && (image.height - 40.0).abs() < 0.01);
    let layers = canvas_layers(&snapshot, &in_column(&snapshot), Some(&text.id), semio_ui_locale::Locale::En);
    assert!(layers.contains(&format!("\"id\":\"{}\"", text.id)));
    assert!(layers.contains(&format!("{}.selection", text.id)));
    assert!(layers.contains(&image.id));
    assert!(layers.contains(&vector.id));
    let hit = hit_test(&snapshot, &in_column(&snapshot), text.x + 2.0, 300.0 - (text.y + text.font_size) + 2.0).expect("text hit");
    assert_eq!(hit, text.id);
}

#[test]
fn set_text_replaces_the_run_and_keeps_the_rectangle() {
    let mut snapshot = sample();
    let text = objects(&snapshot).into_iter().find(|object| object.kind == ObjectKind::Text).expect("text");
    let edit = edit_from_action("set-text", Some(&args(vec![("page", semio_framework_value::DslValue::float(1.0)), ("object", semio_framework_value::DslValue::String(text.id)), ("text", semio_framework_value::DslValue::String("World".into()))]))).expect("edit");
    apply(&mut snapshot, edit);
    assert_eq!(snapshot.pages[0].text(), "World");
    assert!(snapshot.pages[0].content.iter().any(|op| matches!(op, PdfOp::Rectangle { .. })));
}

#[test]
fn set_text_refuses_characters_no_font_has_with_a_localized_notice_and_changes_nothing() {
    let snapshot = sample();
    let text = objects(&snapshot).into_iter().find(|object| object.kind == ObjectKind::Text).expect("text");
    let edit = edit_from_action("set-text", Some(&args(vec![("page", semio_framework_value::DslValue::float(1.0)), ("object", semio_framework_value::DslValue::String(text.id)), ("text", semio_framework_value::DslValue::String("Done ✅".into()))]))).expect("edit");
    let fault = apply_payload(&snapshot, &edit.action, &edit.payload).expect_err("no font has the emoji");
    assert_eq!(fault.code.as_str(), PdfFault::NoFontCovers.code());
    let (_, label) = pdf_fault_notices().iter().find(|(code, _)| *code == fault.code.as_str()).expect("a notice for the fault code");
    for (locale, expected) in [(Locale::En, "Neither the document"), (Locale::De, "Weder das Dokument")] {
        let notice = label.resolve(semio_ui_locale::Terminology::Native, locale).replace("{character}", fault.param("character").unwrap());
        assert!(notice.starts_with(expected) && notice.contains('✅') && !notice.contains('{'), "{locale:?}: {notice}");
    }
}

/// 🫥️ LAW: content the canvas keeps but cannot paint (an XObject without a typed body, an operator the editor keeps verbatim) leaves the document unchanged, shows a localized notice at the top of its page and in the canvas's accessible description, and refuses every edit of the undisplayed object with a localized fault naming the page; displayed objects stay editable.
#[test]
fn preserved_but_undisplayed_content_shows_a_localized_notice_and_refuses_edits() {
    let mut snapshot = sample();
    snapshot.pages[0].content.push(PdfOp::PaintXObject { name: "Missing".into() });
    snapshot.pages[0].content.push(PdfOp::Unknown { operator: "zz".into(), operands: Vec::new() });
    let hidden = objects(&snapshot).into_iter().find(|object| object.kind == ObjectKind::Form && object.text == "Missing").expect("the unknown XObject is an addressable object");
    assert!(!object_displayed(&snapshot, &hidden.id));
    for (locale, expected, description) in [(Locale::En, "Some content on this page is preserved", "not displayed or editable here: 1."), (Locale::De, "Ein Teil des Inhalts dieser Seite bleibt erhalten", "nicht angezeigt oder bearbeitet wird: 1.")] {
        let paint = canvas_paint(&snapshot, &in_column(&snapshot), None, locale);
        assert_eq!(paint.preserved_pages, vec![0]);
        let notice = paint.layers.iter().find(|layer| layer["id"] == "p0:preserved").expect("a notice layer on page 1");
        assert!(notice["text"]["content"].as_str().unwrap().starts_with(expected), "{locale:?}");
        assert!(paint.description(locale).contains(description), "{locale:?}: {}", paint.description(locale));
    }
    let fault = apply_payload(&snapshot, "move", &edit_from_action("move", Some(&args(vec![("page", semio_framework_value::DslValue::float(1.0)), ("object", semio_framework_value::DslValue::String(hidden.id.clone())), ("x", semio_framework_value::DslValue::float(5.0)), ("y", semio_framework_value::DslValue::float(5.0))]))).expect("edit").payload).expect_err("an undisplayed object is not editable");
    assert_eq!((fault.code.as_str(), fault.param("page")), (PdfFault::ContentPreserved.code(), Some("1")));
    let (_, label) = pdf_fault_notices().iter().find(|(code, _)| *code == fault.code.as_str()).expect("a notice for the fault code");
    for (locale, expected) in [(Locale::En, "This content on page 1"), (Locale::De, "Dieser Inhalt auf Seite 1")] {
        let notice = label.resolve(semio_ui_locale::Terminology::Native, locale).replace("{page}", fault.param("page").unwrap());
        assert!(notice.starts_with(expected) && !notice.contains('{'), "{locale:?}: {notice}");
    }
    let text = objects(&snapshot).into_iter().find(|object| object.kind == ObjectKind::Text).expect("text");
    assert!(object_displayed(&snapshot, &text.id));
    assert!(canvas_paint(&sample(), &in_column(&sample()), None, Locale::En).preserved_pages.is_empty(), "a fully painted document carries no notice");
}

#[test]
fn move_resize_and_delete_address_text_vectors_and_images() {
    let mut snapshot = sample();
    let found = objects(&snapshot);
    let text = found.iter().find(|object| object.kind == ObjectKind::Text).unwrap().clone();
    let vector = found.iter().find(|object| object.kind == ObjectKind::Vector).unwrap().clone();
    let image = found.iter().find(|object| object.kind == ObjectKind::Image).unwrap().clone();
    apply(&mut snapshot, edit_from_action("move", Some(&args(vec![("page", semio_framework_value::DslValue::float(1.0)), ("object", semio_framework_value::DslValue::String(text.id)), ("x", semio_framework_value::DslValue::float(20.0)), ("y", semio_framework_value::DslValue::float(240.0))]))).unwrap());
    apply(&mut snapshot, edit_from_action("move", Some(&args(vec![("page", semio_framework_value::DslValue::float(1.0)), ("object", semio_framework_value::DslValue::String(vector.id.clone())), ("x", semio_framework_value::DslValue::float(12.0)), ("y", semio_framework_value::DslValue::float(22.0))]))).unwrap());
    apply(&mut snapshot, edit_from_action("move", Some(&args(vec![("page", semio_framework_value::DslValue::float(1.0)), ("object", semio_framework_value::DslValue::String(image.id)), ("x", semio_framework_value::DslValue::float(62.0)), ("y", semio_framework_value::DslValue::float(72.0))]))).unwrap());
    let moved = objects(&snapshot);
    let text = moved.iter().find(|object| object.kind == ObjectKind::Text).unwrap();
    let vector = moved.iter().find(|object| object.kind == ObjectKind::Vector).unwrap();
    let image = moved.iter().find(|object| object.kind == ObjectKind::Image).unwrap();
    assert!((text.x - 20.0).abs() < 0.01 && (text.y - 240.0).abs() < 0.01);
    assert!((vector.x - 12.0).abs() < 0.01 && (vector.y - 22.0).abs() < 0.01);
    assert!((image.x - 62.0).abs() < 0.01 && (image.y - 72.0).abs() < 0.01);
    let vector_id = vector.id.clone();
    apply(&mut snapshot, edit_from_action("delete", Some(&args(vec![("page", semio_framework_value::DslValue::float(1.0)), ("object", semio_framework_value::DslValue::String(vector_id))]))).unwrap());
    assert!(objects(&snapshot).iter().all(|object| object.kind != ObjectKind::Vector));
    assert!(snapshot.pages[0].content.iter().any(|op| matches!(op, PdfOp::ShowText { .. })));
    assert!(snapshot.pages[0].content.iter().any(|op| matches!(op, PdfOp::PaintXObject { .. })));
}

#[test]
fn operator_preparation_reads_paged_content_and_refuses_missing_or_wrong_operators() {
    let source = sample();
    let target = objects(&source).into_iter().find(|object| object.kind == ObjectKind::Text).unwrap();
    let parent = &source.pages[target.page];
    let mut reference: Vec<PdfOp> = parent.content.iter().cloned().collect();
    replace_shown_text(&mut reference, &target, "Prepared", target.font.clone()).unwrap();
    let plan = prepare_shown_text(&target, "Prepared", |index| parent.content.get(index)).unwrap();
    let mut actual: Vec<PdfOp> = parent.content.iter().cloned().collect();
    plan.apply(&mut actual, &target, target.font.clone());
    assert_eq!(actual, reference);
    assert!(prepare_shown_text(&target, "Refused", |_| None).is_err());
    let wrong = PdfOp::BeginText;
    assert!(prepare_shown_text(&target, "Refused", |_| Some(&wrong)).is_err());
}

#[test]
fn descending_text_planning_matches_the_individual_cursor_restorations() {
    let source = sample();
    let target = objects(&source).into_iter().find(|object| object.kind == ObjectKind::Text).unwrap();
    let mut first = target.clone();
    first.end = 1;
    let mut second = target.clone();
    second.end = 2;
    let original = vec![
        PdfOp::BeginText,
        PdfOp::ShowText { text: PdfTextString::text("First") },
        PdfOp::NextLineShowTextSpaced { word_spacing: 2.0, char_spacing: 1.0, text: PdfTextString::text("Second") },
        PdfOp::ShowText { text: PdfTextString::text("Third") },
        PdfOp::EndText,
    ];
    let mut individual = original.clone();
    replace_shown_text(&mut individual, &second, "New second", "OtherFont".into()).unwrap();
    replace_shown_text(&mut individual, &first, "New first", target.font.clone()).unwrap();
    let mut prepare = plan_page_replacements(original.iter());
    let second_ops = prepare(&second, "New second").unwrap().into_operators(&second, "OtherFont".into());
    let first_ops = prepare(&first, "New first").unwrap().into_operators(&first, target.font.clone());
    assert!(prepare(&first, "Duplicate").is_err());
    let applied = apply_page_replacements(original.iter(), vec![(2, second_ops), (1, first_ops)]).unwrap();
    assert!(applied.iter().eq(individual.iter()));
    assert!(apply_page_replacements(original.iter(), vec![(1, vec![PdfOp::EndText]), (2, vec![PdfOp::BeginText])]).is_err());
}

#[test]
fn forwarded_replace_refuses_a_different_owner_or_full_base() {
    let mut operation = semio_plugin::AppOperationContext {
        app_instance_id: 7,
        parent_document_id: "document".into(),
        operation_id: 1,
        generation: 1,
        canonical_base_revision: [0; 32],
        retained: Default::default(),
        authoring_seed: String::new(),
    };
    let serialized = json!({ "page": 1, "object": "p0:1", "text": "X", "extra": "Y", "x": 1, "y": 0, "sourceInstance": 7, "sourceDocument": "document", "sourceRevision": "0".repeat(64) }).to_string();
    let bulk = json!({ "text": "X", "extra": "Y", "object": "en", "sourceInstance": 7, "sourceDocument": "document", "sourceRevision": "0".repeat(64) }).to_string();
    for (action, payload) in [("replace-match", serialized.as_str()), ("replace-all", bulk.as_str())] {
        assert!(verify_find_replacement_source(action, payload, Some(&operation)).is_ok());
        operation.canonical_base_revision[31] = 1;
        assert!(verify_find_replacement_source(action, payload, Some(&operation)).is_err());
        operation.canonical_base_revision[31] = 0;
        operation.app_instance_id = 8;
        assert!(verify_find_replacement_source(action, payload, Some(&operation)).is_err());
        operation.app_instance_id = 7;
        operation.parent_document_id = "other".into();
        assert!(verify_find_replacement_source(action, payload, Some(&operation)).is_err());
        operation.parent_document_id = "document".into();
        assert!(verify_find_replacement_source(action, payload, None).is_err());
    }
}

#[test]
fn replace_hit_requires_an_exact_offset_for_actions_and_replay() {
    let snapshot = sample();
    let target = objects(&snapshot).into_iter().find(|object| object.kind == ObjectKind::Text).unwrap();
    let query = target.text.chars().next().unwrap().to_string();
    let mut payload = json!({ "page": 1, "object": target.id, "text": "X", "extra": query, "x": 1, "y": 0, "sourceInstance": 7, "sourceDocument": "test-document", "sourceRevision": "a".repeat(64) });
    let action = edit_from_action("replace-match", Some(&semio_framework_value::DslValue::from(payload.clone()))).expect("integral offset");
    assert!(!apply_payload(&snapshot, &action.action, &action.payload).expect("replacement").is_empty());
    for (invalid, action_rejects) in [(json!(-1), true), (json!(0.9), true), (json!(4294967296u64), true), (json!(null), true), (json!(true), true), (json!("0"), false)] {
        payload["y"] = invalid;
        if action_rejects {
            assert!(edit_from_action("replace-match", Some(&semio_framework_value::DslValue::from(payload.clone()))).is_err());
        }
        assert!(apply_payload(&snapshot, "replace-match", &payload.to_string()).is_err());
    }
    payload.as_object_mut().unwrap().remove("y");
    assert!(apply_payload(&snapshot, "replace-match", &payload.to_string()).is_err());
}

#[test]
fn replace_hit_requires_the_object_to_belong_to_the_declared_page() {
    let mut snapshot = sample();
    snapshot.pages.truncate(1);
    snapshot.pages.push(snapshot.pages[0].clone());
    let objects = objects(&snapshot);
    let first = objects.iter().find(|object| object.page == 0 && object.kind == ObjectKind::Text).unwrap();
    let second = objects.iter().find(|object| object.page == 1 && object.kind == ObjectKind::Text).unwrap();
    let query = first.text.chars().next().unwrap().to_string();
    for (number, target, matches) in [(1, first, true), (2, second, true), (1, second, false), (2, first, false)] {
        let payload = json!({ "page": number, "object": target.id, "text": "X", "extra": query, "x": 1, "y": 0, "sourceInstance": 7, "sourceDocument": "test-document", "sourceRevision": "a".repeat(64) });
        let action = edit_from_action("replace-match", Some(&semio_framework_value::DslValue::from(payload.clone())));
        let replay = apply_payload(&snapshot, "replace-match", &payload.to_string());
        assert_eq!(action.is_ok(), matches);
        assert_eq!(replay.is_ok(), matches);
        if matches {
            assert!(replay.unwrap().iter().any(|mutation| matches!(mutation, PdfMutation::SetPageContent(change) if change.index == target.page)));
        }
    }
    let missing_page = json!({ "object": first.id, "text": "X", "extra": query, "x": 1, "y": 0, "sourceInstance": 7, "sourceDocument": "test-document", "sourceRevision": "a".repeat(64) });
    assert!(apply_payload(&snapshot, "replace-match", &missing_page.to_string()).is_err());
}

#[test]
fn replace_hit_distinguishes_explicit_deletion_from_invalid_arguments() {
    let snapshot = sample();
    let target = objects(&snapshot).into_iter().find(|object| object.kind == ObjectKind::Text).unwrap();
    let query = target.text.chars().next().unwrap().to_string();
    let payload = json!({ "page": 1, "object": target.id, "text": "", "extra": query, "x": 1, "y": 0, "sourceInstance": 7, "sourceDocument": "test-document", "sourceRevision": "a".repeat(64) });
    let action = edit_from_action("replace-match", Some(&semio_framework_value::DslValue::from(payload.clone()))).expect("explicit deletion");
    assert!(!apply_payload(&snapshot, &action.action, &action.payload).unwrap().is_empty());
    for (field, invalid) in [("text", json!(null)), ("text", json!(0)), ("text", json!(false)), ("x", json!(2)), ("x", json!("1")), ("x", json!(true))] {
        let mut candidate = payload.clone();
        candidate[field] = invalid;
        assert!(edit_from_action("replace-match", Some(&semio_framework_value::DslValue::from(candidate.clone()))).is_err());
        assert!(apply_payload(&snapshot, "replace-match", &candidate.to_string()).is_err());
    }
    let mut missing = payload.clone();
    missing.as_object_mut().unwrap().remove("text");
    assert!(edit_from_action("replace-match", Some(&semio_framework_value::DslValue::from(missing.clone()))).is_err());
    assert!(apply_payload(&snapshot, "replace-match", &missing.to_string()).is_err());
    let duplicate = format!("{{\"text\":\"other\",{}", &payload.to_string()[1..]);
    assert!(apply_payload(&snapshot, "replace-match", &duplicate).is_err());
    let mut extra = payload;
    extra["field"] = json!("text");
    assert!(apply_payload(&snapshot, "replace-match", &extra.to_string()).is_err());
}

#[test]
fn insert_text_rectangle_and_image_round_trip_onto_the_page() {
    let mut snapshot = sample();
    apply(&mut snapshot, edit_from_action("insert-text", Some(&args(vec![("page", semio_framework_value::DslValue::float(1.0)), ("x", semio_framework_value::DslValue::float(4.0)), ("y", semio_framework_value::DslValue::float(8.0)), ("text", semio_framework_value::DslValue::String("Added".into())), ("height", semio_framework_value::DslValue::float(14.0))]))).unwrap());
    apply(&mut snapshot, edit_from_action("insert-rectangle", Some(&args(vec![("page", semio_framework_value::DslValue::float(1.0)), ("x", semio_framework_value::DslValue::float(1.0)), ("y", semio_framework_value::DslValue::float(2.0)), ("width", semio_framework_value::DslValue::float(3.0)), ("height", semio_framework_value::DslValue::float(4.0)), ("red", semio_framework_value::DslValue::float(1.0))]))).unwrap());
    apply(&mut snapshot, edit_from_action("insert-image", Some(&args(vec![("page", semio_framework_value::DslValue::float(1.0)), ("x", semio_framework_value::DslValue::float(5.0)), ("y", semio_framework_value::DslValue::float(6.0)), ("width", semio_framework_value::DslValue::float(7.0)), ("height", semio_framework_value::DslValue::float(8.0))]))).unwrap());
    let found = objects(&snapshot);
    assert!(found.iter().any(|object| object.text == "Added"));
    assert!(found.iter().any(|object| object.kind == ObjectKind::Vector && (object.width - 3.0).abs() < 0.01));
    assert_eq!(snapshot.images.len(), 2);
    assert!(found.iter().any(|object| object.kind == ObjectKind::Image && (object.x - 5.0).abs() < 0.01));
}

#[test]
fn document_info_pages_and_annotations_are_editable() {
    let mut snapshot = sample();
    snapshot.pages[0].annotations.push(crate::standards::v1_7::subsets::base::schema::snapshot::PdfAnnotation::new([1.0, 2.0, 11.0, 12.0], PdfAnnotationKind::Text { open: false, icon: None, state: None, state_model: None }));
    apply(&mut snapshot, edit_from_action("set-info", Some(&args(vec![("text", semio_framework_value::DslValue::String("Title".into())), ("extra", semio_framework_value::DslValue::String("Author".into())), ("object", semio_framework_value::DslValue::String("Subject".into()))]))).unwrap());
    assert_eq!(snapshot.info.title.as_deref(), Some("Title"));
    assert_eq!(snapshot.info.author.as_deref(), Some("Author"));
    assert_eq!(snapshot.info.subject.as_deref(), Some("Subject"));
    let clear_author = args(vec![("extra", semio_framework_value::DslValue::String(String::new()))]);
    apply(&mut snapshot, edit_from_action("set-info", Some(&clear_author)).unwrap());
    assert_eq!(snapshot.info.title.as_deref(), Some("Title"));
    assert!(snapshot.info.author.is_none());
    assert_eq!(snapshot.info.subject.as_deref(), Some("Subject"));
    apply(&mut snapshot, edit_from_action("insert-page", Some(&args(vec![("page", semio_framework_value::DslValue::float(2.0)), ("width", semio_framework_value::DslValue::float(100.0)), ("height", semio_framework_value::DslValue::float(120.0))]))).unwrap());
    assert_eq!(snapshot.pages.len(), 2);
    assert!((snapshot.pages[1].width() - 100.0).abs() < 0.01);
    let annotation = objects(&snapshot).into_iter().find(|object| object.kind == ObjectKind::Annotation).expect("annotation");
    apply(&mut snapshot, edit_from_action("set-annotation", Some(&args(vec![("page", semio_framework_value::DslValue::float(1.0)), ("object", semio_framework_value::DslValue::String(annotation.id)), ("text", semio_framework_value::DslValue::String("Note".into())), ("x", semio_framework_value::DslValue::float(3.0)), ("y", semio_framework_value::DslValue::float(4.0)), ("width", semio_framework_value::DslValue::float(5.0)), ("height", semio_framework_value::DslValue::float(6.0))]))).unwrap());
    assert_eq!(snapshot.pages[0].annotations[0].contents.as_deref(), Some("Note"));
    assert_eq!(snapshot.pages[0].annotations[0].rect, [3.0, 4.0, 8.0, 10.0]);
    apply(&mut snapshot, edit_from_action("set-page-size", Some(&args(vec![("page", semio_framework_value::DslValue::float(2.0)), ("width", semio_framework_value::DslValue::float(90.0)), ("height", semio_framework_value::DslValue::float(80.0))]))).unwrap());
    assert!((snapshot.pages[1].width() - 90.0).abs() < 0.01);
    apply(&mut snapshot, edit_from_action("move-page", Some(&args(vec![("page", semio_framework_value::DslValue::float(2.0)), ("x", semio_framework_value::DslValue::float(1.0))]))).unwrap());
    assert!((snapshot.pages[0].width() - 90.0).abs() < 0.01);
}

#[test]
fn set_image_replaces_samples_and_keeps_the_placement() {
    let mut snapshot = sample();
    let image = objects(&snapshot).into_iter().find(|object| object.kind == ObjectKind::Image).expect("image");
    let edit = edit_from_action(
        "set-image",
        Some(&args(vec![("page", semio_framework_value::DslValue::float(1.0)), ("object", semio_framework_value::DslValue::String(image.id)), ("width", semio_framework_value::DslValue::float(2.0)), ("height", semio_framework_value::DslValue::float(2.0)), ("text", semio_framework_value::DslValue::String("255,0,0,0,255,0,0,0,255,255,0,0".into()))])),
    )
    .expect("edit");
    apply(&mut snapshot, edit);
    assert_eq!(snapshot.images[0].body,crate::standards::v1_7::subsets::base::schema::snapshot::PdfImageBody::Samples {packed:vec![255,0,0,0,255,0,0,0,255,255,0,0]});
    let image = objects(&snapshot).into_iter().find(|object| object.kind == ObjectKind::Image).expect("image");
    assert!((image.x - 60.0).abs() < 0.01 && (image.y - 70.0).abs() < 0.01);
}

#[test]
fn form_move_and_shading_move_change_their_geometry() {
    use crate::standards::v1_7::subsets::base::schema::snapshot::{PdfColorSpace, PdfFormXObject, PdfFunction, PdfShading, PdfShadingKind};
    let mut snapshot = sample();
    snapshot.forms.push(PdfFormXObject::new("Fm1", [0.0, 0.0, 1.0, 1.0], Vec::new()));
    snapshot.pages[0].content.extend([
        PdfOp::Save,
        PdfOp::Transform { matrix: [20.0, 0.0, 0.0, 10.0, 8.0, 9.0] },
        PdfOp::PaintXObject { name: "Fm1".into() },
        PdfOp::Restore,
        PdfOp::PaintShading { name: "Sh1".into() },
    ]);
    snapshot.shadings.push(PdfShading {
        id: "Sh1".into(),
        color_space: PdfColorSpace::DeviceRgb,
        kind: PdfShadingKind::Axial { coords: [10.0, 20.0, 40.0, 20.0], domain: None, function: PdfFunction::Exponential { domain: vec![0.0, 1.0], range: None, c0: vec![0.0, 0.0, 0.0], c1: vec![1.0, 1.0, 1.0], n: 1.0 }, extend: [false, false] },
        background: None,
        bbox: Some([10.0, 10.0, 40.0, 30.0]),
        anti_alias: false,
        extra: Vec::new(),
    });
    let form = objects(&snapshot).into_iter().find(|object| object.kind == ObjectKind::Form).expect("form");
    apply(&mut snapshot, edit_from_action("move", Some(&args(vec![("page", semio_framework_value::DslValue::float(1.0)), ("object", semio_framework_value::DslValue::String(form.id)), ("x", semio_framework_value::DslValue::float(10.0)), ("y", semio_framework_value::DslValue::float(11.0))]))).unwrap());
    let form = objects(&snapshot).into_iter().find(|object| object.kind == ObjectKind::Form).expect("form");
    assert!((form.x - 10.0).abs() < 0.01 && (form.y - 11.0).abs() < 0.01);
    let shading = objects(&snapshot).into_iter().find(|object| object.kind == ObjectKind::Shading).expect("shading");
    assert!((shading.x - 10.0).abs() < 0.01 && (shading.y - 10.0).abs() < 0.01);
    apply(&mut snapshot, edit_from_action("move", Some(&args(vec![("page", semio_framework_value::DslValue::float(1.0)), ("object", semio_framework_value::DslValue::String(shading.id)), ("x", semio_framework_value::DslValue::float(12.0)), ("y", semio_framework_value::DslValue::float(14.0))]))).unwrap());
    let PdfShadingKind::Axial { coords, .. } = &snapshot.shadings[0].kind else { panic!("axial shading") };
    assert!((coords[0] - 12.0).abs() < 0.01 && (coords[1] - 24.0).abs() < 0.01);
    assert_eq!(snapshot.shadings[0].bbox, Some([12.0, 14.0, 42.0, 34.0]));
}

#[test]
fn set_font_and_set_outline_publish_onto_the_document() {
    let mut snapshot = sample();
    let text = objects(&snapshot).into_iter().find(|object| object.kind == ObjectKind::Text).expect("text");
    apply(&mut snapshot, edit_from_action("set-font", Some(&args(vec![("page", semio_framework_value::DslValue::float(1.0)), ("object", semio_framework_value::DslValue::String(text.id)), ("text", semio_framework_value::DslValue::String("Times-Roman".into()))]))).unwrap());
    assert!(snapshot.fonts.iter().any(|font| font.base_font() == "Times-Roman"));
    let show = snapshot.pages[0].content.iter().position(|op| matches!(op, PdfOp::ShowText { .. })).expect("show");
    let PdfOp::SetFont { name, size } = &snapshot.pages[0].content[show - 1] else { panic!("font before the run") };
    assert_eq!(snapshot.fonts.iter().find(|font| font.id == *name).expect("font").base_font(), "Times-Roman");
    assert!((*size - 12.0).abs() < 0.01);
    assert_eq!(snapshot.pages[0].text(), "Hello");
    apply(&mut snapshot, edit_from_action("set-outline", Some(&args(vec![("page", semio_framework_value::DslValue::float(1.0)), ("text", semio_framework_value::DslValue::String("Start".into()))]))).unwrap());
    assert_eq!(snapshot.outlines[0].title, "Start");
    apply(&mut snapshot, edit_from_action("set-outline", Some(&args(vec![("page", semio_framework_value::DslValue::float(1.0)), ("x", semio_framework_value::DslValue::float(0.0)), ("text", semio_framework_value::DslValue::String("Begin".into()))]))).unwrap());
    assert_eq!(snapshot.outlines.len(), 1);
    assert_eq!(snapshot.outlines[0].title, "Begin");
}

#[test]
fn page_viewing_settings_publish_onto_the_document() {
    let mut snapshot = sample();
    apply(&mut snapshot, edit_from_action("set-page-rotation", Some(&args(vec![("page", semio_framework_value::DslValue::float(1.0)), ("x", semio_framework_value::DslValue::float(90.0))]))).unwrap());
    assert_eq!(snapshot.pages[0].rotate, 90);
    apply(&mut snapshot, edit_from_action("set-page-box", Some(&args(vec![("page", semio_framework_value::DslValue::float(1.0)), ("text", semio_framework_value::DslValue::String("crop".into())), ("x", semio_framework_value::DslValue::float(1.0)), ("y", semio_framework_value::DslValue::float(2.0)), ("width", semio_framework_value::DslValue::float(30.0)), ("height", semio_framework_value::DslValue::float(40.0))]))).unwrap());
    assert_eq!(snapshot.pages[0].crop_box, Some([1.0, 2.0, 31.0, 42.0]));
    apply(&mut snapshot, edit_from_action("set-page-user-unit", Some(&args(vec![("page", semio_framework_value::DslValue::float(1.0)), ("x", semio_framework_value::DslValue::float(2.5))]))).unwrap());
    assert_eq!(snapshot.pages[0].user_unit, Some(2.5));
    apply(&mut snapshot, edit_from_action("set-language", Some(&args(vec![("text", semio_framework_value::DslValue::String("de".into()))]))).unwrap());
    assert_eq!(snapshot.language.as_deref(), Some("de"));
    apply(&mut snapshot, edit_from_action("set-page-layout", Some(&args(vec![("text", semio_framework_value::DslValue::String("twoColumnLeft".into()))]))).unwrap());
    assert_eq!(snapshot.page_layout, Some(PdfPageLayout::TwoColumnLeft));
    apply(&mut snapshot, edit_from_action("set-page-mode", Some(&args(vec![("text", semio_framework_value::DslValue::String("useOutlines".into()))]))).unwrap());
    assert_eq!(snapshot.page_mode, Some(PdfPageMode::UseOutlines));
    let layers = canvas_layers(&snapshot, &in_column(&snapshot), None, semio_ui_locale::Locale::En);
    assert!(layers.contains("p0:paper"));
}

#[test]
fn accessibility_fields_read_committed_text_at_the_addressed_field() {
    use semio_framework_value::DslValue;

    let mut snapshot = sample();
    for (action, object, value) in [
        ("set-info-field", Some("title"), "Accessible title"),
        ("set-language", None, "de-DE"),
        ("set-alt-text", Some("figure"), "A red circle"),
    ] {
        let mut fields = vec![("field", DslValue::String("text".into())), ("value", DslValue::String(value.into()))];
        if let Some(object) = object { fields.push(("object", DslValue::String(object.into()))); }
        let edit = edit_from_action(action, Some(&args(fields))).unwrap();
        let payload: serde_json::Value = serde_json::from_str(&edit.payload).unwrap();
        assert_eq!(payload["text"].as_str(), Some(value), "{action}");
        if action != "set-alt-text" { apply(&mut snapshot, edit); }
    }
    assert_eq!(snapshot.info.title.as_deref(), Some("Accessible title"));
    assert_eq!(snapshot.language.as_deref(), Some("de-DE"));
}

#[test]
fn layer_visibility_preserves_the_full_existing_name() {
    use semio_framework_value::DslValue;

    let mut snapshot = sample();
    let name = format!("{} tail", "é".repeat(300));
    let edit = |id: &str, name: Option<&str>, visible: f64| {
        let mut fields = vec![("object", DslValue::String(id.into())), ("x", DslValue::float(visible))];
        if let Some(name) = name { fields.push(("text", DslValue::String(name.into()))); }
        edit_from_action("set-optional-content", Some(&args(fields))).unwrap()
    };
    apply(&mut snapshot, edit("OC1", Some(&name), 1.0));
    apply(&mut snapshot, edit("OC1", None, 0.0));
    let content = snapshot.optional_content.as_ref().unwrap();
    assert_eq!(content.groups[0].name, name);
    assert_eq!(content.off, ["OC1"]);
    assert!(content.on.is_empty());
    let missing = edit("unknown", None, 0.0);
    assert!(apply_payload(&snapshot, &missing.action, &missing.payload).is_err());
    apply(&mut snapshot, edit("OC1", Some("Renamed"), 1.0));
    let content = snapshot.optional_content.as_ref().unwrap();
    assert_eq!(content.groups[0].name, "Renamed");
    assert_eq!(content.on, ["OC1"]);
    assert!(content.off.is_empty());
}

#[test]
fn catalog_collections_publish_onto_the_document() {
    use crate::standards::v1_7::subsets::base::schema::snapshot::{PdfDestination, PdfEncryptionAlgorithm, PdfPageLabelStyle};
    let mut snapshot = sample();
    apply(&mut snapshot, edit_from_action("set-optional-content", Some(&args(vec![("object", semio_framework_value::DslValue::String("OC1".into())), ("text", semio_framework_value::DslValue::String("Layer".into())), ("x", semio_framework_value::DslValue::float(1.0))]))).unwrap());
    let content = snapshot.optional_content.as_ref().expect("layers");
    assert_eq!(content.groups[0].name, "Layer");
    assert_eq!(content.on, vec!["OC1".to_string()]);
    apply(&mut snapshot, edit_from_action("set-embedded-file", Some(&args(vec![("object", semio_framework_value::DslValue::String("note".into())), ("text", semio_framework_value::DslValue::String("note.txt".into())), ("extra", semio_framework_value::DslValue::String("hello".into()))]))).unwrap());
    assert_eq!(snapshot.embedded_files[0].data, b"hello");
    apply(&mut snapshot, edit_from_action("remove-embedded-file", Some(&args(vec![("object", semio_framework_value::DslValue::String("note".into()))]))).unwrap());
    assert!(snapshot.embedded_files.is_empty());
    apply(&mut snapshot, edit_from_action("set-named-destination", Some(&args(vec![("page", semio_framework_value::DslValue::float(1.0)), ("object", semio_framework_value::DslValue::String("Start".into()))]))).unwrap());
    assert!(matches!(snapshot.named_destinations[0].destination, PdfDestination::Page { page: 0, .. }));
    apply(&mut snapshot, edit_from_action("set-page-label", Some(&args(vec![("page", semio_framework_value::DslValue::float(1.0)), ("text", semio_framework_value::DslValue::String("decimal".into())), ("extra", semio_framework_value::DslValue::String("A-".into())), ("x", semio_framework_value::DslValue::float(1.0))]))).unwrap());
    assert_eq!(snapshot.page_labels[0].style, Some(PdfPageLabelStyle::Decimal));
    assert_eq!(snapshot.page_labels[0].prefix.as_deref(), Some("A-"));
    apply(&mut snapshot, edit_from_action("set-mark-info", Some(&args(vec![("x", semio_framework_value::DslValue::float(1.0))]))).unwrap());
    assert!(snapshot.mark_info.as_ref().expect("marks").marked);
    apply(&mut snapshot, edit_from_action("set-metadata", Some(&args(vec![("text", semio_framework_value::DslValue::String("<xmp/>".into()))]))).unwrap());
    assert_eq!(snapshot.metadata.as_deref(), Some("<xmp/>"));
    apply(&mut snapshot, edit_from_action("set-viewer-preferences", Some(&args(vec![("object", semio_framework_value::DslValue::String("hideToolbar".into())), ("x", semio_framework_value::DslValue::float(1.0))]))).unwrap());
    assert!(snapshot.viewer_preferences.as_ref().expect("viewer").hide_toolbar);
    apply(&mut snapshot, edit_from_action("set-encryption", Some(&args(vec![("text", semio_framework_value::DslValue::String("aes256".into())), ("extra", semio_framework_value::DslValue::String("user".into())), ("object", semio_framework_value::DslValue::String("owner".into()))]))).unwrap());
    let encryption = snapshot.encryption.as_ref().expect("encryption");
    assert_eq!(encryption.algorithm, PdfEncryptionAlgorithm::Aes256);
    assert_eq!(encryption.custody, crate::standards::v1_7::subsets::base::modules::encryption::custody::hold_passwords("user", "owner").unwrap());
    let unusable = edit_from_action("set-encryption", Some(&args(vec![("text", semio_framework_value::DslValue::String("aes256".into())), ("extra", semio_framework_value::DslValue::String("\u{e000}".into()))]))).expect_err("a prohibited character");
    assert_eq!(unusable.code.as_str(), PdfFault::PasswordUnusable.code());
    apply(&mut snapshot, edit_from_action("remove-named-destination", Some(&args(vec![("object", semio_framework_value::DslValue::String("Start".into()))]))).unwrap());
    assert!(snapshot.named_destinations.is_empty());
}

#[test]
fn mesh_move_shifts_the_decode_range() {
    use crate::standards::v1_7::subsets::base::schema::snapshot::{PdfColorSpace, PdfShading, PdfShadingKind};
    let mut snapshot = sample();
    snapshot.pages[0].content.push(PdfOp::PaintShading { name: "ShM".into() });
    let triangle = [0, 0, 0, 255, 0, 0, 0, 255, 0, 0, 255, 0, 0, 0, 255, 0, 0, 255];
    let mesh = crate::standards::v1_7::subsets::base::io::foreign_artifacts::admit_pdf_artifact(&mut snapshot, "s.stdio.binary", crate::standards::v1_7::subsets::base::schema::snapshot::PdfObject::Stream { dict: Vec::new(), data: crate::standards::v1_7::subsets::base::schema::snapshot::stream_bytes(&triangle), filters: Vec::new() }).unwrap();
    snapshot.shadings.push(PdfShading { id: "ShM".into(), color_space: PdfColorSpace::DeviceRgb, kind: PdfShadingKind::Mesh { shading_type: 4, bits_per_coordinate: 8, bits_per_component: 8, bits_per_flag: None, vertices_per_row: None, decode: vec![0.0, 10.0, 0.0, 10.0, 0.0, 1.0, 0.0, 1.0, 0.0, 1.0], function: None, reference: mesh.clone() }, background: None, bbox: Some([0.0, 0.0, 10.0, 10.0]), anti_alias: false, extra: Vec::new() });
    let shading = objects(&snapshot).into_iter().find(|object| object.kind == ObjectKind::Shading).expect("mesh");
    apply(&mut snapshot, edit_from_action("move", Some(&args(vec![("page", semio_framework_value::DslValue::float(1.0)), ("object", semio_framework_value::DslValue::String(shading.id)), ("x", semio_framework_value::DslValue::float(2.0)), ("y", semio_framework_value::DslValue::float(3.0))]))).unwrap());
    let PdfShadingKind::Mesh { decode, reference, .. } = &snapshot.shadings[0].kind else { panic!("mesh") };
    assert_eq!(decode, &vec![2.0, 12.0, 3.0, 13.0, 0.0, 1.0, 0.0, 1.0, 0.0, 1.0]);
    assert_eq!(reference, &mesh);
    assert_eq!(snapshot.shadings[0].bbox, Some([2.0, 3.0, 12.0, 13.0]));
}

#[test]
fn conformance_form_identity_and_font_program_publish() {
    use crate::standards::v1_7::subsets::base::schema::snapshot::{PdfFontKind, PdfFontProgram, PdfFormFieldKind, PdfOpenAction};
    let mut snapshot = sample();
    apply(&mut snapshot, edit_from_action("set-output-intent", Some(&args(vec![("object", semio_framework_value::DslValue::String("GTS_PDFA1".into())), ("text", semio_framework_value::DslValue::String("sRGB".into())), ("extra", semio_framework_value::DslValue::String("sRGB IEC61966".into()))]))).unwrap());
    assert_eq!(snapshot.output_intents[0].condition_identifier, "sRGB");
    assert_eq!(snapshot.output_intents[0].info.as_deref(), Some("sRGB IEC61966"));
    apply(&mut snapshot, edit_from_action("set-form-field", Some(&args(vec![("object", semio_framework_value::DslValue::String("Name".into())), ("text", semio_framework_value::DslValue::String("Ada".into())), ("extra", semio_framework_value::DslValue::String("text".into()))]))).unwrap());
    let form = snapshot.acro_form.as_ref().expect("form");
    assert!(form.need_appearances);
    let PdfFormFieldKind::Text { value, .. } = &form.fields[0].kind else { panic!("text field") };
    assert_eq!(value.as_deref(), Some("Ada"));
    apply(&mut snapshot, edit_from_action("set-open-action", Some(&args(vec![("page", semio_framework_value::DslValue::float(1.0)), ("object", semio_framework_value::DslValue::String("uri".into())), ("text", semio_framework_value::DslValue::String("https://semio.example".into()))]))).unwrap());
    let PdfOpenAction::Action { action } = snapshot.open_action.as_ref().expect("open") else { panic!("uri action") };
    assert!(matches!(action.kind, crate::standards::v1_7::subsets::base::schema::snapshot::PdfActionKind::Uri { ref uri, .. } if uri == "https://semio.example"));
    let fields = inspector::page_fields(&snapshot, 0);
    assert_eq!(fields.iter().find(|field| field.id == "pdf-doc-open-link").map(|field| field.value.as_str()), Some("https://semio.example"));
    apply(&mut snapshot, edit_from_action("set-document-id", Some(&args(vec![("text", semio_framework_value::DslValue::String("abc".into())), ("extra", semio_framework_value::DslValue::String("def".into()))]))).unwrap());
    assert_eq!(snapshot.document_id.as_ref().expect("id"), &[b"abc".to_vec(), b"def".to_vec()]);
    apply(&mut snapshot, edit_from_action("set-font-reference", Some(&args(vec![("object", semio_framework_value::DslValue::String("F1".into())), ("text", semio_framework_value::DslValue::String("truetype".into())), ("extra", semio_framework_value::DslValue::String("0001".into()))]))).unwrap());
    let PdfFontKind::TrueType { program, descriptor, base_font, .. } = &snapshot.fonts[0].kind else { panic!("truetype font") };
    assert_eq!(descriptor.as_ref().map(|value| &value.font_name), Some(base_font));
    let Some(PdfFontProgram::TrueType { reference }) = program else { panic!("program") };
    assert_eq!(reference.artifact_id,"0001");
}

#[test]
fn resources_and_font_metrics_publish_onto_the_document() {
    use crate::standards::v1_7::subsets::base::schema::snapshot::{PdfBaseEncoding, PdfColorSpace, PdfFontKind, PdfObject, PdfPatternKind};
    let mut snapshot = sample();
    apply(&mut snapshot, edit_from_action("set-graphics-state", Some(&args(vec![("object", semio_framework_value::DslValue::String("GS1".into())), ("text", semio_framework_value::DslValue::String("Multiply".into())), ("x", semio_framework_value::DslValue::float(0.5)), ("y", semio_framework_value::DslValue::float(0.25))]))).unwrap());
    assert_eq!(snapshot.ext_g_states[0].fill_alpha, Some(0.5));
    assert_eq!(snapshot.ext_g_states[0].stroke_alpha, Some(0.25));
    assert_eq!(snapshot.ext_g_states[0].blend_mode.as_deref(), Some(["Multiply".to_string()].as_slice()));
    apply(&mut snapshot, edit_from_action("set-pattern", Some(&args(vec![("object", semio_framework_value::DslValue::String("P1".into())), ("x", semio_framework_value::DslValue::float(0.0)), ("y", semio_framework_value::DslValue::float(0.0)), ("width", semio_framework_value::DslValue::float(8.0)), ("height", semio_framework_value::DslValue::float(8.0))]))).unwrap());
    let PdfPatternKind::Tiling { x_step, y_step, .. } = &snapshot.patterns[0].kind else { panic!("tiling") };
    assert!((*x_step - 8.0).abs() < 0.01 && (*y_step - 8.0).abs() < 0.01);
    apply(&mut snapshot, edit_from_action("set-color-space", Some(&args(vec![("object", semio_framework_value::DslValue::String("CS1".into())), ("text", semio_framework_value::DslValue::String("deviceCmyk".into()))]))).unwrap());
    assert!(matches!(snapshot.color_spaces[0].color_space, PdfColorSpace::DeviceCmyk));
    apply(&mut snapshot, edit_from_action("set-properties", Some(&args(vec![("object", semio_framework_value::DslValue::String("MC1".into())), ("text", semio_framework_value::DslValue::String("OC".into())), ("extra", semio_framework_value::DslValue::String("OC1".into()))]))).unwrap());
    assert!(matches!(&snapshot.properties[0].entries[0].value, PdfObject::Name(name) if name == "OC1"));
    apply(&mut snapshot, edit_from_action("set-font-metrics", Some(&args(vec![("object", semio_framework_value::DslValue::String("F1".into())), ("text", semio_framework_value::DslValue::String("macRoman".into())), ("extra", semio_framework_value::DslValue::String("500,600".into())), ("x", semio_framework_value::DslValue::float(32.0)), ("y", semio_framework_value::DslValue::float(720.0))]))).unwrap());
    let PdfFontKind::Type1 { encoding, first_char, widths, descriptor, .. } = &snapshot.fonts[0].kind else { panic!("simple font") };
    assert_eq!(encoding.base, Some(PdfBaseEncoding::MacRoman));
    assert_eq!(*first_char, 32);
    assert_eq!(widths, &vec![500.0, 600.0]);
    assert!((descriptor.as_ref().expect("descriptor").ascent - 720.0).abs() < 0.01);
}

#[test]
fn masks_forms_transitions_and_dictionary_entries_publish() {
    use crate::standards::v1_7::subsets::base::schema::snapshot::{PdfImageMask, PdfObject, PdfOp};
    let mut snapshot = sample();
    apply(&mut snapshot, edit_from_action("set-image-mask", Some(&args(vec![("object", semio_framework_value::DslValue::String("Im1".into())), ("text", semio_framework_value::DslValue::String("colorKey".into())), ("extra", semio_framework_value::DslValue::String("0,255".into()))]))).unwrap());
    let PdfImageMask::ColorKey { ranges } = snapshot.images[0].mask.as_ref().expect("mask") else { panic!("color key") };
    assert_eq!(ranges, &vec![0, 255]);
    apply(&mut snapshot, edit_from_action("set-form-content", Some(&args(vec![("object", semio_framework_value::DslValue::String("Fm1".into())), ("text", semio_framework_value::DslValue::String("Inside".into())), ("x", semio_framework_value::DslValue::float(4.0)), ("y", semio_framework_value::DslValue::float(6.0)), ("width", semio_framework_value::DslValue::float(20.0)), ("height", semio_framework_value::DslValue::float(12.0))]))).unwrap());
    assert!(snapshot.forms[0].content.iter().any(|op| matches!(op, PdfOp::ShowText { text: PdfTextString::Text { text } } if text == "Inside")));
    apply(&mut snapshot, edit_from_action("set-page-transition", Some(&args(vec![("page", semio_framework_value::DslValue::float(1.0)), ("text", semio_framework_value::DslValue::String("Wipe".into())), ("extra", semio_framework_value::DslValue::String("None".into())), ("x", semio_framework_value::DslValue::float(2.0))]))).unwrap());
    let transition = snapshot.pages[0].transition.as_ref().expect("transition");
    assert!(matches!(&transition[0].value, PdfObject::Name(name) if name == "Wipe"));
    assert_eq!(snapshot.pages[0].duration, Some(2.0));
    assert!(matches!(&transition[1].value, PdfObject::Name(name) if name == "None"));
    apply(&mut snapshot, edit_from_action("set-page-transition", Some(&args(vec![("page", semio_framework_value::DslValue::float(1.0)), ("text", semio_framework_value::DslValue::String("Fly".into())), ("extra", semio_framework_value::DslValue::String("90".into())), ("x", semio_framework_value::DslValue::float(0.0))]))).unwrap());
    let angled = snapshot.pages[0].transition.as_ref().expect("transition");
    assert!(matches!(&angled[1].value, PdfObject::Int(90)));
    assert!(edit_from_action("set-page-transition", Some(&args(vec![("page", semio_framework_value::DslValue::float(1.0)), ("text", semio_framework_value::DslValue::String("Fly".into())), ("extra", semio_framework_value::DslValue::String("45".into())), ("x", semio_framework_value::DslValue::float(0.0))]))).and_then(|edit| apply_payload(&snapshot, &edit.action, &edit.payload)).is_err());
    apply(&mut snapshot, edit_from_action("set-catalog-entry", Some(&args(vec![("object", semio_framework_value::DslValue::String("Marker".into())), ("text", semio_framework_value::DslValue::String("Yes".into()))]))).unwrap());
    assert!(matches!(&snapshot.catalog_extra[0].value, PdfObject::Name(name) if name == "Yes"));
    apply(&mut snapshot, edit_from_action("set-trailer-entry", Some(&args(vec![("object", semio_framework_value::DslValue::String("Foo".into())), ("text", semio_framework_value::DslValue::String("Kept".into()))]))).unwrap());
    assert!(matches!(&snapshot.trailer[0].value, PdfObject::Name(name) if name == "Kept"));
    apply(&mut snapshot, edit_from_action("set-catalog-entry", Some(&args(vec![("object", semio_framework_value::DslValue::String("Marker".into())), ("text", semio_framework_value::DslValue::String(String::new()))]))).unwrap());
    assert!(snapshot.catalog_extra.is_empty());
}

#[test]
fn appearances_glyphs_objects_and_mesh_bytes_publish() {
    use crate::standards::v1_7::subsets::base::schema::snapshot::{PdfAnnotation, PdfAnnotationKind, PdfAppearanceEntry, PdfColorSpace, PdfFontKind, PdfObject, PdfOp, PdfShading, PdfShadingKind, PdfSimpleEncoding};
    let mut snapshot = sample();
    snapshot.pages[0].annotations.push(PdfAnnotation::new([0.0, 0.0, 10.0, 10.0], PdfAnnotationKind::Text { open: false, icon: None, state: None, state_model: None }));
    let annotation = objects(&snapshot).into_iter().find(|object| object.kind == ObjectKind::Annotation).expect("annotation");
    apply(&mut snapshot, edit_from_action("set-annotation-appearance", Some(&args(vec![("page", semio_framework_value::DslValue::float(1.0)), ("object", semio_framework_value::DslValue::String(annotation.id)), ("text", semio_framework_value::DslValue::String("Fm1".into()))]))).unwrap());
    let PdfAppearanceEntry::Single { form } = &snapshot.pages[0].annotations[0].appearance.as_ref().expect("appearance").normal else { panic!("single appearance") };
    assert_eq!(form, "Fm1");
    snapshot.fonts[0].kind = PdfFontKind::Type3 { font_matrix: [0.001, 0.0, 0.0, 0.001, 0.0, 0.0], font_bbox: [0.0, 0.0, 1000.0, 1000.0], encoding: PdfSimpleEncoding::default(), first_char: 0, widths: Vec::new(), char_procs: Vec::new(), descriptor: None };
    apply(&mut snapshot, edit_from_action("set-glyph", Some(&args(vec![("object", semio_framework_value::DslValue::String("F1".into())), ("text", semio_framework_value::DslValue::String("A".into())), ("x", semio_framework_value::DslValue::float(0.0)), ("y", semio_framework_value::DslValue::float(0.0)), ("width", semio_framework_value::DslValue::float(10.0)), ("height", semio_framework_value::DslValue::float(12.0))]))).unwrap());
    let PdfFontKind::Type3 { char_procs, .. } = &snapshot.fonts[0].kind else { panic!("type 3") };
    assert_eq!(char_procs[0].name, "A");
    assert!(char_procs[0].content.iter().any(|op| matches!(op, PdfOp::Rectangle { width, height, .. } if (*width - 10.0).abs() < 0.01 && (*height - 12.0).abs() < 0.01)));
    apply(&mut snapshot, edit_from_action("set-indirect-object", Some(&args(vec![("x", semio_framework_value::DslValue::float(7.0)), ("y", semio_framework_value::DslValue::float(0.0)), ("text", semio_framework_value::DslValue::String("Hello".into()))]))).unwrap());
    assert!(matches!(&snapshot.objects[0].value, PdfObject::Name(name) if name == "Hello"));
    assert_eq!(snapshot.objects[0].id.num, 7);
    snapshot.shadings.push(PdfShading { id: "ShM".into(), color_space: PdfColorSpace::DeviceRgb, kind: PdfShadingKind::Mesh { shading_type: 4, bits_per_coordinate: 8, bits_per_component: 8, bits_per_flag: None, vertices_per_row: None, decode: vec![0.0, 1.0, 0.0, 1.0], function: None, reference: semio_framework_artifact_reference::ArtifactRef { artifact_id: "fixture:mesh".into(), dialect: semio_framework_artifact_reference::ArtifactDialect { artifact_kind: "s.stdio.binary".into(), standard: "raw".into(), subset: "*".into() } } }, background: None, bbox: None, anti_alias: false, extra: Vec::new() });
    apply(&mut snapshot, edit_from_action("set-mesh-reference", Some(&args(vec![("object", semio_framework_value::DslValue::String("ShM".into())), ("text", semio_framework_value::DslValue::String("0,10,0,10".into())), ("extra", semio_framework_value::DslValue::String("fixture:mesh:replacement".into()))]))).unwrap());
    let PdfShadingKind::Mesh { reference, decode, .. } = &snapshot.shadings[0].kind else { panic!("mesh") };
    assert_eq!(reference.artifact_id, "fixture:mesh:replacement");
    assert_eq!(decode, &vec![0.0, 10.0, 0.0, 10.0]);
}

#[test]
fn the_object_domain_enumerates_every_paper_and_object_so_select_all_has_targets() {
    let snapshot = sample();
    let definition = crate::editor::pdf17::create_pdf17_editor();
    let domain = definition.interactions.iter().find(|item| item.id == OBJECT_DOMAIN).expect("object domain");
    assert!(matches!(domain.hierarchy, semio_plugin::HierarchyProvider::Topology));
    let topology = object_topology(&snapshot);
    let nodes = &topology.domains.get(OBJECT_DOMAIN).expect("topology").ordered;
    let expected: Vec<String> = (0..snapshot.pages.len()).map(|page| format!("p{page}:paper")).chain(objects(&snapshot).into_iter().map(|object| object.id)).collect();
    assert!(expected.iter().all(|id| nodes.iter().any(|node| &node.id == id)), "{nodes:?}");
    assert_eq!(nodes.len(), expected.len());
    assert!(nodes.iter().all(|node| node.granularity == "object"));
    let object = objects(&snapshot).into_iter().next().expect("object");
    assert_eq!(nodes.iter().find(|node| node.id == object.id).and_then(|node| node.parent.clone()), Some(format!("p{}:paper", object.page)));
}

#[test]
fn a_restyle_of_the_wrong_object_kind_names_the_object_not_an_unknown_action() {
    let snapshot = sample();
    let vector = objects(&snapshot).into_iter().find(|object| object.kind == ObjectKind::Vector).expect("vector");
    let edit = edit_from_action("set-font-size", Some(&args(vec![("page", semio_framework_value::DslValue::float(1.0)), ("object", semio_framework_value::DslValue::String(vector.id.clone())), ("size", semio_framework_value::DslValue::float(12.0))]))).expect("edit");
    let message = format!("{:?}", apply_payload(&snapshot, &edit.action, &edit.payload).expect_err("a vector has no font size"));
    assert!(message.contains(&format!("pdf object '{}' does not support 'set-font-size'", vector.id)) && !message.contains("unknown pdf page action"), "{message}");
}

#[test]
fn pointer_down_selects_the_hit_object_and_clears_a_miss() {
    let snapshot = sample();
    let text = objects(&snapshot).into_iter().find(|object| object.kind == ObjectKind::Text).expect("text");
    let x = text.x + 2.0;
    let y = 300.0 - (text.y + text.font_size) + 2.0;
    let edit = edit_from_action("canvasPointerDown", Some(&args(vec![("x", semio_framework_value::DslValue::float(x)), ("y", semio_framework_value::DslValue::float(y))]))).expect("pointer");
    let emit = emit_page_edit(&snapshot, &edit.action, &edit.payload).expect("select");
    assert!(emit.artifact_mutations.is_empty());
    let semio_plugin::Effect::DispatchAction { action, args: effect_args, .. } = &emit.effects[0] else { panic!("select effect") };
    assert_eq!(action, "interactionSelect");
    let value = serde_json::Value::from(effect_args.clone().expect("args"));
    assert_eq!(value["domainId"], "objects");
    assert_eq!(value["merge"], "replace");
    assert!(value["targets"].as_str().expect("targets").contains(&text.id));
    let miss = edit_from_action("canvasPointerDown", Some(&args(vec![("x", semio_framework_value::DslValue::float(-1.0)), ("y", semio_framework_value::DslValue::float(1.0))]))).expect("miss");
    let cleared = emit_page_edit(&snapshot, &miss.action, &miss.payload).expect("clear");
    let semio_plugin::Effect::DispatchAction { action, args: cleared_args, .. } = &cleared.effects[0] else { panic!("clear effect") };
    assert_eq!(action, "clearSelection");
    assert!(cleared_args.is_none());
    let shifted = edit_from_action("canvasPointerDown", Some(&args(vec![("x", semio_framework_value::DslValue::float(x)), ("y", semio_framework_value::DslValue::float(y)), ("shift", semio_framework_value::DslValue::Bool(true))]))).expect("shift");
    let toggled = emit_page_edit(&snapshot, &shifted.action, &shifted.payload).expect("invert");
    let semio_plugin::Effect::DispatchAction { args: effect_args, .. } = &toggled.effects[0] else { panic!("invert effect") };
    let value = serde_json::Value::from(effect_args.clone().expect("args"));
    assert_eq!(value["merge"], "invertive");
    let moved = emit_page_edit(&snapshot, "canvasPointerMove", &edit.payload).expect("move");
    assert!(moved.effects.is_empty() && moved.artifact_mutations.is_empty());
    let world = edit_from_action("canvasPointerDown", Some(&args(vec![("x", semio_framework_value::DslValue::float(-500.0)), ("y", semio_framework_value::DslValue::float(-500.0)), ("worldX", semio_framework_value::DslValue::float(x)), ("worldY", semio_framework_value::DslValue::float(y))]))).expect("world");
    let hit = emit_page_edit(&snapshot, &world.action, &world.payload).expect("world select");
    let semio_plugin::Effect::DispatchAction { action, args: effect_args, .. } = &hit.effects[0] else { panic!("world effect") };
    assert_eq!(action, "interactionSelect");
    assert!(serde_json::Value::from(effect_args.clone().expect("args"))["targets"].as_str().expect("targets").contains(&text.id));
}

#[test]
fn info_page_extras_annotation_style_and_viewer_details_publish() {
    use crate::standards::v1_7::subsets::base::schema::snapshot::{PdfAnnotation, PdfColorSpace, PdfPageMode};
    let mut snapshot = sample();
    snapshot.pages[0].annotations.push(PdfAnnotation::new([0.0, 0.0, 10.0, 10.0], PdfAnnotationKind::Text { open: false, icon: None, state: None, state_model: None }));
    let annotation = objects(&snapshot).into_iter().find(|object| object.kind == ObjectKind::Annotation).expect("annotation");
    apply(&mut snapshot, edit_from_action("set-info-field", Some(&args(vec![("object", semio_framework_value::DslValue::String("keywords".into())), ("text", semio_framework_value::DslValue::String("paper".into()))]))).unwrap());
    apply(&mut snapshot, edit_from_action("set-info-field", Some(&args(vec![("object", semio_framework_value::DslValue::String("creationDate".into())), ("text", semio_framework_value::DslValue::String("D:20200102".into()))]))).unwrap());
    assert_eq!(snapshot.info.keywords.as_deref(), Some("paper"));
    assert_eq!(snapshot.info.creation_date.as_ref().expect("date").year, 2020);
    apply(&mut snapshot, edit_from_action("set-page-extra", Some(&args(vec![("page", semio_framework_value::DslValue::float(1.0)), ("object", semio_framework_value::DslValue::String("thumbnail".into())), ("text", semio_framework_value::DslValue::String("Im1".into()))]))).unwrap());
    apply(&mut snapshot, edit_from_action("set-page-extra", Some(&args(vec![("page", semio_framework_value::DslValue::float(1.0)), ("object", semio_framework_value::DslValue::String("metadata".into())), ("text", semio_framework_value::DslValue::String("<xmp/>".into()))]))).unwrap());
    apply(&mut snapshot, edit_from_action("set-page-extra", Some(&args(vec![("page", semio_framework_value::DslValue::float(1.0)), ("object", semio_framework_value::DslValue::String("group".into())), ("text", semio_framework_value::DslValue::String("deviceRgb".into())), ("x", semio_framework_value::DslValue::float(1.0)), ("y", semio_framework_value::DslValue::float(0.0))]))).unwrap());
    apply(&mut snapshot, edit_from_action("set-page-extra", Some(&args(vec![("page", semio_framework_value::DslValue::float(1.0)), ("object", semio_framework_value::DslValue::String("structParents".into())), ("x", semio_framework_value::DslValue::float(4.0))]))).unwrap());
    apply(&mut snapshot, edit_from_action("set-page-extra", Some(&args(vec![("page", semio_framework_value::DslValue::float(1.0)), ("object", semio_framework_value::DslValue::String("action".into())), ("extra", semio_framework_value::DslValue::String("O".into())), ("text", semio_framework_value::DslValue::String("Next".into()))]))).unwrap());
    assert_eq!(snapshot.pages[0].thumbnail.as_deref(), Some("Im1"));
    assert_eq!(snapshot.pages[0].metadata.as_deref(), Some("<xmp/>"));
    let group = snapshot.pages[0].group.as_ref().expect("group");
    assert_eq!(group.color_space, Some(PdfColorSpace::DeviceRgb));
    assert!(group.isolated && !group.knockout);
    assert_eq!(snapshot.pages[0].struct_parents, Some(4));
    assert_eq!(snapshot.pages[0].additional_actions[0].key, "O");
    apply(&mut snapshot, edit_from_action("set-annotation-style", Some(&args(vec![("page", semio_framework_value::DslValue::float(1.0)), ("object", semio_framework_value::DslValue::String(annotation.id.clone())), ("text", semio_framework_value::DslValue::String("color".into())), ("red", semio_framework_value::DslValue::float(1.0)), ("green", semio_framework_value::DslValue::float(0.0)), ("blue", semio_framework_value::DslValue::float(0.0))]))).unwrap());
    apply(&mut snapshot, edit_from_action("set-annotation-style", Some(&args(vec![("page", semio_framework_value::DslValue::float(1.0)), ("object", semio_framework_value::DslValue::String(annotation.id.clone())), ("text", semio_framework_value::DslValue::String("name".into())), ("extra", semio_framework_value::DslValue::String("Note".into()))]))).unwrap());
    apply(&mut snapshot, edit_from_action("set-annotation-style", Some(&args(vec![("page", semio_framework_value::DslValue::float(1.0)), ("object", semio_framework_value::DslValue::String(annotation.id)), ("text", semio_framework_value::DslValue::String("flags".into())), ("x", semio_framework_value::DslValue::float(4.0))]))).unwrap());
    assert_eq!(snapshot.pages[0].annotations[0].color, vec![1.0, 0.0, 0.0]);
    assert_eq!(snapshot.pages[0].annotations[0].name.as_deref(), Some("Note"));
    assert_eq!(snapshot.pages[0].annotations[0].flags, 4);
    apply(&mut snapshot, edit_from_action("set-viewer-preferences", Some(&args(vec![("object", semio_framework_value::DslValue::String("direction".into())), ("text", semio_framework_value::DslValue::String("R2L".into())), ("x", semio_framework_value::DslValue::float(0.0))]))).unwrap());
    apply(&mut snapshot, edit_from_action("set-viewer-preferences", Some(&args(vec![("object", semio_framework_value::DslValue::String("nonFullScreenPageMode".into())), ("text", semio_framework_value::DslValue::String("useThumbs".into())), ("x", semio_framework_value::DslValue::float(0.0))]))).unwrap());
    apply(&mut snapshot, edit_from_action("set-viewer-preferences", Some(&args(vec![("object", semio_framework_value::DslValue::String("printPageRange".into())), ("text", semio_framework_value::DslValue::String("1,3".into())), ("x", semio_framework_value::DslValue::float(0.0))]))).unwrap());
    let preferences = snapshot.viewer_preferences.as_ref().expect("viewer");
    assert_eq!(preferences.direction.as_deref(), Some("R2L"));
    assert_eq!(preferences.non_full_screen_page_mode, Some(PdfPageMode::UseThumbs));
    assert_eq!(preferences.print_page_range, vec![1, 3]);
}

#[test]
fn annotation_markup_form_settings_and_extra_entries_publish() {
    use crate::standards::v1_7::subsets::base::schema::snapshot::{PdfAnnotation, PdfObject};
    let mut snapshot = sample();
    snapshot.pages[0].annotations.push(PdfAnnotation::new([0.0, 0.0, 10.0, 10.0], PdfAnnotationKind::Text { open: false, icon: None, state: None, state_model: None }));
    let annotation = objects(&snapshot).into_iter().find(|object| object.kind == ObjectKind::Annotation).expect("annotation").id;
    let page = semio_framework_value::DslValue::float(1.0);
    let object = semio_framework_value::DslValue::String(annotation);
    apply(&mut snapshot, edit_from_action("set-annotation-border", Some(&args(vec![("page", page.clone()), ("object", object.clone()), ("text", semio_framework_value::DslValue::String("D".into())), ("extra", semio_framework_value::DslValue::String("3,1".into())), ("x", semio_framework_value::DslValue::float(2.0)), ("y", semio_framework_value::DslValue::float(1.0)), ("width", semio_framework_value::DslValue::float(2.0))]))).unwrap());
    apply(&mut snapshot, edit_from_action("set-annotation-markup", Some(&args(vec![("page", page.clone()), ("object", object.clone()), ("text", semio_framework_value::DslValue::String("title".into())), ("extra", semio_framework_value::DslValue::String("Reviewer".into()))]))).unwrap());
    apply(&mut snapshot, edit_from_action("set-annotation-markup", Some(&args(vec![("page", page.clone()), ("object", object.clone()), ("text", semio_framework_value::DslValue::String("opacity".into())), ("x", semio_framework_value::DslValue::float(0.4))]))).unwrap());
    apply(&mut snapshot, edit_from_action("set-annotation-markup", Some(&args(vec![("page", page.clone()), ("object", object.clone()), ("text", semio_framework_value::DslValue::String("layer".into())), ("extra", semio_framework_value::DslValue::String("OC1".into()))]))).unwrap());
    apply(&mut snapshot, edit_from_action("set-annotation-markup", Some(&args(vec![("page", page), ("object", object), ("text", semio_framework_value::DslValue::String("entry".into())), ("extra", semio_framework_value::DslValue::String("OC=On".into()))]))).unwrap());
    let note = &snapshot.pages[0].annotations[0];
    let border = note.border.as_ref().expect("border");
    assert!((border.width - 2.0).abs() < 0.01 && border.style.as_deref() == Some("D") && border.dash.as_deref() == Some(&[3.0, 1.0][..]) && border.radii == Some([1.0, 2.0]));
    let markup = note.markup.as_ref().expect("markup");
    assert_eq!(markup.title.as_deref(), Some("Reviewer"));
    assert_eq!(markup.opacity, Some(0.4));
    assert_eq!(note.optional_content.as_deref(), Some("OC1"));
    assert!(matches!(&note.extra[0].value, PdfObject::Name(name) if name == "On"));
    apply(&mut snapshot, edit_from_action("set-form-field", Some(&args(vec![("object", semio_framework_value::DslValue::String("Name".into())), ("text", semio_framework_value::DslValue::String("Ada".into())), ("extra", semio_framework_value::DslValue::String("text".into()))]))).unwrap());
    apply(&mut snapshot, edit_from_action("set-form-settings", Some(&args(vec![("object", semio_framework_value::DslValue::String("signatureFlags".into())), ("x", semio_framework_value::DslValue::float(1.0))]))).unwrap());
    apply(&mut snapshot, edit_from_action("set-form-settings", Some(&args(vec![("object", semio_framework_value::DslValue::String("defaultAppearance".into())), ("text", semio_framework_value::DslValue::String("/Helv 0 Tf".into()))]))).unwrap());
    apply(&mut snapshot, edit_from_action("set-form-settings", Some(&args(vec![("object", semio_framework_value::DslValue::String("quadding".into())), ("x", semio_framework_value::DslValue::float(2.0))]))).unwrap());
    apply(&mut snapshot, edit_from_action("set-form-settings", Some(&args(vec![("object", semio_framework_value::DslValue::String("defaultFonts".into())), ("text", semio_framework_value::DslValue::String("F1,F2".into()))]))).unwrap());
    apply(&mut snapshot, edit_from_action("set-form-settings", Some(&args(vec![("object", semio_framework_value::DslValue::String("Name".into())), ("text", semio_framework_value::DslValue::String("appearance".into())), ("extra", semio_framework_value::DslValue::String("/Helv 12 Tf".into()))]))).unwrap());
    let form = snapshot.acro_form.as_ref().expect("form");
    assert_eq!(form.signature_flags, 1);
    assert_eq!(form.default_appearance.as_deref(), Some("/Helv 0 Tf"));
    assert_eq!(form.quadding, Some(2));
    assert_eq!(form.default_fonts, vec!["F1".to_string(), "F2".to_string()]);
    assert_eq!(form.fields[0].default_appearance.as_deref(), Some("/Helv 12 Tf"));
    apply(&mut snapshot, edit_from_action("set-extra-entry", Some(&args(vec![("object", semio_framework_value::DslValue::String("info".into())), ("extra", semio_framework_value::DslValue::String("Custom".into())), ("text", semio_framework_value::DslValue::String("Kept".into()))]))).unwrap());
    apply(&mut snapshot, edit_from_action("set-extra-entry", Some(&args(vec![("object", semio_framework_value::DslValue::String("viewer".into())), ("extra", semio_framework_value::DslValue::String("PrintArea".into())), ("text", semio_framework_value::DslValue::String("CropBox".into()))]))).unwrap());
    assert!(matches!(&snapshot.info.extra[0].value, PdfObject::Name(name) if name == "Kept"));
    assert!(matches!(&snapshot.viewer_preferences.as_ref().expect("viewer").extra[0].value, PdfObject::Name(name) if name == "CropBox"));
}

#[test]
fn annotation_kinds_and_choice_options_publish() {
    use crate::standards::v1_7::subsets::base::schema::snapshot::{PdfActionKind, PdfAnnotation, PdfAnnotationKind, PdfFormFieldKind};
    let mut snapshot = sample();
    snapshot.pages[0].annotations.push(PdfAnnotation::new([0.0, 0.0, 10.0, 10.0], PdfAnnotationKind::Text { open: false, icon: None, state: None, state_model: None }));
    let annotation = objects(&snapshot).into_iter().find(|object| object.kind == ObjectKind::Annotation).expect("annotation").id;
    let page = semio_framework_value::DslValue::float(1.0);
    let object = semio_framework_value::DslValue::String(annotation);
    apply(&mut snapshot, edit_from_action("set-annotation-kind", Some(&args(vec![("page", page.clone()), ("object", object.clone()), ("text", semio_framework_value::DslValue::String("kind".into())), ("extra", semio_framework_value::DslValue::String("link".into()))]))).unwrap());
    apply(&mut snapshot, edit_from_action("set-annotation-kind", Some(&args(vec![("page", page.clone()), ("object", object.clone()), ("text", semio_framework_value::DslValue::String("uri".into())), ("extra", semio_framework_value::DslValue::String("https://example.test".into()))]))).unwrap());
    apply(&mut snapshot, edit_from_action("set-annotation-kind", Some(&args(vec![("page", page.clone()), ("object", object.clone()), ("text", semio_framework_value::DslValue::String("quads".into())), ("extra", semio_framework_value::DslValue::String("0,0,10,0,10,10,0,10".into()))]))).unwrap());
    match &snapshot.pages[0].annotations[0].kind {
        PdfAnnotationKind::Link { action, quad_points, .. } => {
            let PdfActionKind::Uri { uri, .. } = &action.as_ref().expect("uri").kind else { panic!("uri action") };
            assert_eq!(uri, "https://example.test");
            assert_eq!(quad_points, &vec![0.0, 0.0, 10.0, 0.0, 10.0, 10.0, 0.0, 10.0]);
        }
        _ => panic!("link"),
    }
    apply(&mut snapshot, edit_from_action("set-annotation-kind", Some(&args(vec![("page", page.clone()), ("object", object.clone()), ("text", semio_framework_value::DslValue::String("kind".into())), ("extra", semio_framework_value::DslValue::String("ink".into()))]))).unwrap());
    apply(&mut snapshot, edit_from_action("set-annotation-kind", Some(&args(vec![("page", page.clone()), ("object", object.clone()), ("text", semio_framework_value::DslValue::String("paths".into())), ("extra", semio_framework_value::DslValue::String("0,0,8,0;8,0,8,8".into()))]))).unwrap());
    match &snapshot.pages[0].annotations[0].kind {
        PdfAnnotationKind::Ink { paths } => assert_eq!(paths, &vec![vec![0.0, 0.0, 8.0, 0.0], vec![8.0, 0.0, 8.0, 8.0]]),
        _ => panic!("ink"),
    }
    apply(&mut snapshot, edit_from_action("set-annotation-kind", Some(&args(vec![("page", page.clone()), ("object", object.clone()), ("text", semio_framework_value::DslValue::String("kind".into())), ("extra", semio_framework_value::DslValue::String("line".into()))]))).unwrap());
    apply(&mut snapshot, edit_from_action("set-annotation-kind", Some(&args(vec![("page", page), ("object", object), ("text", semio_framework_value::DslValue::String("points".into())), ("extra", semio_framework_value::DslValue::String("1,2,3,4".into()))]))).unwrap());
    match &snapshot.pages[0].annotations[0].kind {
        PdfAnnotationKind::Line { points, .. } => assert_eq!(points, &[1.0, 2.0, 3.0, 4.0]),
        _ => panic!("line"),
    }
    apply(&mut snapshot, edit_from_action("set-form-field", Some(&args(vec![("object", semio_framework_value::DslValue::String("City".into())), ("text", semio_framework_value::DslValue::String(String::new())), ("extra", semio_framework_value::DslValue::String("choice".into()))]))).unwrap());
    apply(&mut snapshot, edit_from_action("set-field-data", Some(&args(vec![("object", semio_framework_value::DslValue::String("City".into())), ("text", semio_framework_value::DslValue::String("options".into())), ("extra", semio_framework_value::DslValue::String("Bern=Bern,Zug=Zug".into()))]))).unwrap());
    apply(&mut snapshot, edit_from_action("set-field-data", Some(&args(vec![("object", semio_framework_value::DslValue::String("City".into())), ("text", semio_framework_value::DslValue::String("values".into())), ("extra", semio_framework_value::DslValue::String("Bern".into()))]))).unwrap());
    apply(&mut snapshot, edit_from_action("set-field-data", Some(&args(vec![("object", semio_framework_value::DslValue::String("City".into())), ("text", semio_framework_value::DslValue::String("top".into())), ("x", semio_framework_value::DslValue::float(1.0))]))).unwrap());
    let PdfFormFieldKind::Choice { options, values, top_index, .. } = &snapshot.acro_form.as_ref().expect("form").fields[0].kind else { panic!("choice") };
    assert_eq!(options, &vec![("Bern".to_string(), "Bern".to_string()), ("Zug".to_string(), "Zug".to_string())]);
    assert_eq!(values, &vec!["Bern".to_string()]);
    assert_eq!(top_index, &Some(1));
}

#[test]
fn resource_details_publish_onto_the_document() {
    let mut snapshot = sample();
    apply(&mut snapshot, edit_from_action("set-outline", Some(&args(vec![("page", semio_framework_value::DslValue::float(1.0)), ("x", semio_framework_value::DslValue::float(-1.0)), ("text", semio_framework_value::DslValue::String("Chapter".into()))]))).unwrap());
    apply(&mut snapshot, edit_from_action("set-resource-detail", Some(&args(vec![("object", semio_framework_value::DslValue::String("0".into())), ("text", semio_framework_value::DslValue::String("outline.bold".into())), ("x", semio_framework_value::DslValue::float(1.0))]))).unwrap());
    apply(&mut snapshot, edit_from_action("set-resource-detail", Some(&args(vec![("object", semio_framework_value::DslValue::String("0".into())), ("text", semio_framework_value::DslValue::String("outline.color".into())), ("red", semio_framework_value::DslValue::float(1.0)), ("green", semio_framework_value::DslValue::float(0.0)), ("blue", semio_framework_value::DslValue::float(0.0))]))).unwrap());
    assert!(snapshot.outlines[0].bold);
    assert_eq!(snapshot.outlines[0].color, Some([1.0, 0.0, 0.0]));
    apply(&mut snapshot, edit_from_action("set-resource-detail", Some(&args(vec![("object", semio_framework_value::DslValue::String("Im1".into())), ("text", semio_framework_value::DslValue::String("image.interpolate".into())), ("x", semio_framework_value::DslValue::float(1.0))]))).unwrap());
    apply(&mut snapshot, edit_from_action("set-resource-detail", Some(&args(vec![("object", semio_framework_value::DslValue::String("Im1".into())), ("text", semio_framework_value::DslValue::String("image.decode".into())), ("extra", semio_framework_value::DslValue::String("0,1".into()))]))).unwrap());
    assert!(snapshot.images[0].interpolate);
    assert_eq!(snapshot.images[0].decode, vec![0.0, 1.0]);
    apply(&mut snapshot, edit_from_action("set-resource-detail", Some(&args(vec![("object", semio_framework_value::DslValue::String("GS1".into())), ("text", semio_framework_value::DslValue::String("graphics.cap".into())), ("x", semio_framework_value::DslValue::float(1.0))]))).unwrap());
    apply(&mut snapshot, edit_from_action("set-resource-detail", Some(&args(vec![("object", semio_framework_value::DslValue::String("GS1".into())), ("text", semio_framework_value::DslValue::String("graphics.dash".into())), ("extra", semio_framework_value::DslValue::String("3,1".into())), ("x", semio_framework_value::DslValue::float(0.0))]))).unwrap());
    assert!(matches!(snapshot.ext_g_states[0].line_cap, Some(crate::standards::v1_7::subsets::base::schema::snapshot::PdfLineCap::Round)));
    assert_eq!(snapshot.ext_g_states[0].dash.as_ref().map(|(dash, phase)| (dash.clone(), *phase)), Some((vec![3.0, 1.0], 0.0)));
    apply(&mut snapshot, edit_from_action("set-resource-detail", Some(&args(vec![("object", semio_framework_value::DslValue::String("F1".into())), ("text", semio_framework_value::DslValue::String("font.italicAngle".into())), ("x", semio_framework_value::DslValue::float(-12.0))]))).unwrap());
    let italic = match &snapshot.fonts[0].kind {
        crate::standards::v1_7::subsets::base::schema::snapshot::PdfFontKind::Type1 { descriptor, .. } => descriptor.as_ref().expect("descriptor").italic_angle,
        _ => panic!("simple font"),
    };
    assert!((italic + 12.0).abs() < 0.01);
}

#[test]
fn page_window_declares_object_selection() {
    let definition = crate::editor::pdf17::create_pdf17_editor();
    assert!(definition.interactions.iter().any(|item| item.id == OBJECT_DOMAIN));
    let window = definition.window_kinds.iter().find(|window| window.id == WINDOW_KIND_ID).expect("page window");
    assert_eq!(window.interactions[0].as_str(), OBJECT_DOMAIN);
    assert!(window.actions.iter().any(|action| action.id == "canvasPointerDown"));
    let inspector = definition.window_kinds.iter().find(|window| window.id == INSPECTOR_WINDOW_KIND_ID).expect("object window");
    assert_eq!(inspector.body_key, INSPECTOR_BODY_KEY);
    assert_eq!(inspector.interactions[0].as_str(), OBJECT_DOMAIN);
    let strip = definition.window_kinds.iter().find(|window| window.id == THUMBNAILS_WINDOW_KIND_ID).expect("thumbnail strip");
    assert_eq!(strip.interactions[0].as_str(), OBJECT_DOMAIN);
}

/// 🧾️ Every action id a pane's bindings name, collected from the rendered tree.
fn bound_actions(node: &semio_ui_contract::BuiltNode, names: &mut std::collections::BTreeSet<String>) {
    names.extend(action_names(node));
    node.children.iter().for_each(|child| bound_actions(child, names));
}

/// 🪟️ LAW: every binding the Object pane renders (every object of the sample selected, the page view of every page and of no selection, in English and German) and every binding of the thumbnail strip resolves through the window kind the shell addresses the commit to (`window_kind_actions`), for the base editor and for a kit-built subset editor; no pane claims a document edit verb, so each verb is declared exactly once per app (on its roster) instead of being copied into every pane.
#[test]
fn every_binding_a_pdf17_pane_renders_resolves_through_its_own_window() {
    let _ui_arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let snapshot = sample();
    let edits: Vec<String> = edit_command_definitions().into_iter().map(|action| action.id).collect();
    let mut selections: Vec<Option<String>> = objects(&snapshot).into_iter().map(|object| Some(object.id)).collect();
    selections.push(None);
    selections.extend((0..snapshot.pages.len()).map(|page| Some(format!("p{page}:paper"))));
    for definition in [crate::editor::pdf17::create_pdf17_editor(), crate::editor::pdf17a::create_pdf17_a_editor()] {
        let resolves = |window_kind: &str| -> std::collections::BTreeSet<String> {
            let window = definition.window_kinds.iter().find(|window| window.id == window_kind).unwrap_or_else(|| panic!("{} declares {window_kind}", definition.id));
            semio_plugin::window_kind_actions(&definition, window).into_iter().map(|action| action.id.clone()).chain(definition.commands.iter().map(|command| command.id.clone())).collect()
        };
        for window in definition.window_kinds.iter() {
            let claimed: Vec<&str> = window.actions.iter().map(|action| action.id.as_str()).filter(|id| edits.iter().any(|edit| edit == id)).collect();
            assert!(claimed.is_empty(), "{} window {} copies the shared edit verbs {claimed:?}", definition.id, window.id);
        }
        assert_eq!(definition.commands.iter().filter(|command| command.id == "set-info-field").count(), 1, "{} declares set-info-field once", definition.id);
        let (inspector, strip) = (resolves(INSPECTOR_WINDOW_KIND_ID), resolves(THUMBNAILS_WINDOW_KIND_ID));
        for locale in [Locale::En, Locale::De] {
            for selected in &selections {
                let mut names = std::collections::BTreeSet::new();
                visit_inspector(&snapshot, selected.as_deref(), &definition.controller_id, locale, &mut |node| bound_actions(node, &mut names));
                assert!(!names.is_empty(), "the Object pane of {selected:?} commits something");
                let refused: Vec<&String> = names.iter().filter(|name| !inspector.contains(*name)).collect();
                assert!(refused.is_empty(), "{} Object pane ({selected:?}, {locale:?}) binds actions its window does not resolve: {refused:?}", definition.id);
            }
            let strip_node = render_thumbnail_strip(&snapshot, &semio_plugin::TreeWindows::unhosted(), &definition.controller_id, OBJECT_DOMAIN, locale).expect("thumbnail strip");
            let mut names = std::collections::BTreeSet::new();
            semio_plugin::artifact_app_laws::observe_and_retire_fixture_tree(semio_plugin::built_to_component_tree(strip_node), |node| bound_actions(node, &mut names));
            assert!(names.contains("move-page"), "the strip reorders by dropping a page");
            let refused: Vec<&String> = names.iter().filter(|name| !strip.contains(*name)).collect();
            assert!(refused.is_empty(), "{} thumbnail strip binds actions its window does not resolve: {refused:?}", definition.id);
        }
    }
}

#[test]
fn selected_object_fields_commit_through_the_value_argument() {
    let _ui_arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let snapshot = sample();
    let text = objects(&snapshot).into_iter().find(|object| object.kind == ObjectKind::Text).expect("text");
    let vector = objects(&snapshot).into_iter().find(|object| object.kind == ObjectKind::Vector).expect("vector");
    let mut edited = snapshot.clone();
    apply(&mut edited, edit_from_action("set-text", Some(&args(vec![("page", semio_framework_value::DslValue::float(1.0)), ("object", semio_framework_value::DslValue::String(text.id.clone())), ("field", semio_framework_value::DslValue::String("text".into())), ("value", semio_framework_value::DslValue::String("World".into()))]))).unwrap());
    assert_eq!(edited.pages[0].text(), "World");
    apply(&mut edited, edit_from_action("move", Some(&args(vec![("page", semio_framework_value::DslValue::float(1.0)), ("object", semio_framework_value::DslValue::String(vector.id.clone())), ("field", semio_framework_value::DslValue::String("x".into())), ("y", semio_framework_value::DslValue::float(20.0)), ("value", semio_framework_value::DslValue::float(44.0))]))).unwrap());
    let moved = objects(&edited).into_iter().find(|object| object.id == vector.id).expect("vector");
    assert!((moved.x - 44.0).abs() < 0.01);
    let node = render_inspector(&snapshot, 0, Some(&text.id), &semio_plugin::TreeWindows::unhosted(), "s.stdio.pdf@1.7/*#editor", semio_plugin::UiPublicationRevision(17), semio_ui_locale::Locale::En).expect("inspector");
    let mut names = Vec::new();
    let mut shown = Vec::new();
    semio_plugin::artifact_app_laws::observe_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node), |node| collect_inspector(node, &mut names, &mut shown));
    assert!(names.iter().any(|name| name == "set-text"));
    assert!(names.iter().any(|name| name == "set-font"));
    assert!(names.iter().any(|name| name == "delete"));
    assert!(shown.iter().any(|value| value == "Hello"));
    assert!(shown.iter().any(|value| value == "Helvetica"));
    apply(&mut edited, edit_from_action("set-font", Some(&args(vec![("page", semio_framework_value::DslValue::float(1.0)), ("object", semio_framework_value::DslValue::String(text.id.clone())), ("field", semio_framework_value::DslValue::String("text".into())), ("value", semio_framework_value::DslValue::String("Times-Roman".into()))]))).unwrap());
    assert!(edited.fonts.iter().any(|font| font.base_font() == "Times-Roman"));
    let image = objects(&snapshot).into_iter().find(|object| object.kind == ObjectKind::Image).expect("image");
    let image_panel = render_inspector(&snapshot, 0, Some(&image.id), &semio_plugin::TreeWindows::unhosted(), "s.stdio.pdf@1.7/*#editor", semio_plugin::UiPublicationRevision(17), semio_ui_locale::Locale::En).expect("image inspector");
    let mut image_names = Vec::new();
    let mut image_shown = Vec::new();
    semio_plugin::artifact_app_laws::observe_and_retire_fixture_tree(semio_plugin::built_to_component_tree(image_panel), |node| collect_inspector(node, &mut image_names, &mut image_shown));
    assert!(image_names.iter().any(|name| name == "set-resource-detail"));
    assert!(image_shown.iter().any(|value| value == "0"));
    apply(&mut edited, edit_from_action("set-resource-detail", Some(&args(vec![("object", semio_framework_value::DslValue::String(image.text.clone())), ("text", semio_framework_value::DslValue::String("image.interpolate".into())), ("field", semio_framework_value::DslValue::String("x".into())), ("value", semio_framework_value::DslValue::float(1.0))]))).unwrap());
    assert!(edited.images[0].interpolate);
    let empty = render_inspector(&snapshot, 0, None, &semio_plugin::TreeWindows::unhosted(), "s.stdio.pdf@1.7/*#editor", semio_plugin::UiPublicationRevision(17), semio_ui_locale::Locale::De).expect("empty inspector");
    let mut empty_names = Vec::new();
    let mut empty_shown = Vec::new();
    semio_plugin::artifact_app_laws::observe_and_retire_fixture_tree(semio_plugin::built_to_component_tree(empty), |node| collect_inspector(node, &mut empty_names, &mut empty_shown));
    assert!(empty_names.iter().any(|name| name == "set-page-size"));
    assert!(empty_names.iter().any(|name| name == "set-info-field"));
    assert!(empty_shown.iter().any(|value| value == "200"));
    apply(&mut edited, edit_from_action("set-page-size", Some(&args(vec![("page", semio_framework_value::DslValue::float(1.0)), ("field", semio_framework_value::DslValue::String("width".into())), ("height", semio_framework_value::DslValue::float(300.0)), ("value", semio_framework_value::DslValue::float(180.0))]))).unwrap());
    assert!((edited.pages[0].width() - 180.0).abs() < 0.01);
    apply(&mut edited, edit_from_action("set-info", Some(&args(vec![("field", semio_framework_value::DslValue::String("text".into())), ("value", semio_framework_value::DslValue::String("Title".into()))]))).unwrap());
    assert_eq!(edited.info.title.as_deref(), Some("Title"));
}

fn collect_inspector(node: &semio_ui_contract::BuiltNode, names: &mut Vec<String>, shown: &mut Vec<String>) {
    names.extend(action_names(node));
    if let semio_ui_contract::Component::Input(input) = &node.component {
        assert!(input.draft_target.is_some(), "every PDF inspector input has an explicit semantic draft target");
        assert_eq!(input.publication_revision, Some(semio_plugin::UiPublicationRevision(17)), "every PDF inspector input carries the exact render publication");
        shown.push(input.value.as_str().to_string());
    }
    if let semio_ui_contract::Component::Select(select) = &node.component {
        shown.push(select.value.as_str().to_string());
    }
    for child in node.children.iter() {
        collect_inspector(child, names, shown);
    }
}

#[test]
fn canvas_vector_paint_matches_document_paths() {
    let fixture: Value = serde_json::from_str(semio_framework_test_fixtures::fixture_text!("../../🧪️vector-paint.json")).unwrap();
    let stream = fixture["content"].as_array().unwrap().iter().map(|line| line.as_str().unwrap()).collect::<Vec<_>>().join("\n");
    let pdf = pdf_with_content(fixture["width"].as_u64().unwrap(), fixture["height"].as_u64().unwrap(), &stream);
    let snapshot = crate::standards::v1_7::subsets::base::io::import::decode_pdf(pdf.as_bytes()).unwrap();
    let scene: Value = serde_json::from_str(&canvas_layers(&snapshot, &in_column(&snapshot), None, semio_ui_locale::Locale::En)).unwrap();
    let layers = &scene.as_array().unwrap()[1..];
    let paths = fixture["paths"].as_array().unwrap();
    assert_eq!(layers.len(), paths.len(), "an unpainted path is not an editor object");
    for (layer, path) in layers.iter().zip(paths) {
        let mode = path["type"].as_str().unwrap();
        assert_eq!(!layer["fill"].is_null(), mode.contains('f'));
        assert_eq!(!layer["stroke"].is_null(), mode.contains('s'));
        assert_eq!(layer["fillRule"], path["rule"]);
        let segments = layer["segments"].as_array().unwrap();
        if let Some(expected) = path["curves"].as_array() {
            let curves = segments.iter().filter(|segment| segment["kind"] == "cubic").collect::<Vec<_>>();
            assert_eq!(curves.len(), expected.len());
            for (segment, curve) in curves.into_iter().zip(expected) {
                for key in ["ctrl1", "ctrl2", "to"] {
                    assert_layer_point(layer, &segment[key], &curve[key]);
                }
            }
        } else {
            assert_layer_point(layer, &segments[0]["to"], &path["start"]);
            assert_layer_point(layer, &segments[2]["to"], &path["end"]);
        }
    }
    let scale = layers[0]["transform"][0].as_f64().unwrap();
    let width = layers[0]["stroke"]["width"].as_f64().unwrap();
    assert_eq!(Some(width * scale), fixture["scaledStrokeWidth"].as_f64());
    for probe in fixture["pixels"].as_array().unwrap() {
        let x = probe["at"][0].as_f64().unwrap() + 0.5;
        let y = probe["at"][1].as_f64().unwrap() + 0.5;
        assert_eq!(hit_test(&snapshot, &in_column(&snapshot), x, y).is_some(), probe["rgb"] != serde_json::json!([255, 255, 255]));
    }
    assert_eq!(hit_test(&snapshot, &in_column(&snapshot), 40.0, 120.0).as_deref(), layers[0]["id"].as_str());
    assert_eq!(hit_test(&snapshot, &in_column(&snapshot), 210.0, 115.0), None);
}


fn assert_layer_point(layer: &Value, actual: &Value, expected: &Value) {
    if layer["transform"].is_null() {
        assert_point(actual, expected);
    } else {
        let [a, b, c, d, e, f]: [f64; 6] = serde_json::from_value(layer["transform"].clone()).unwrap();
        let x = actual[0].as_f64().unwrap();
        let y = actual[1].as_f64().unwrap();
        assert_point(&serde_json::json!([a * x + c * y + e, b * x + d * y + f]), expected);
    }
}
fn assert_point(actual: &Value, expected: &Value) {
    for axis in 0..2 {
        assert_eq!(actual[axis].as_f64(), expected[axis].as_f64());
    }
}

#[test]
fn inspector_can_clear_title_without_removing_author() {
    use semio_s_artifact_stdio_pdf_test_oracle::standards::v1_7::subsets::base as oracle;
    let fixture: Value = serde_json::from_str(semio_framework_test_fixtures::fixture_text!("../../../../../../🧪️tests/🧫️fixtures/📄️natural-file-edit/🔣️.json")).unwrap();
    let case = &fixture["metadataEdit"];
    let mut snapshot = sample();
    snapshot.info.title = Some(case["before"]["title"].as_str().unwrap().into());
    snapshot.info.author = Some(case["before"]["author"].as_str().unwrap().into());
    let commit = args(vec![
        ("object", semio_framework_value::DslValue::String("title".into())),
        ("field", semio_framework_value::DslValue::String("text".into())),
        ("value", semio_framework_value::DslValue::String(case["value"].as_str().unwrap().into())),
    ]);
    apply(&mut snapshot, edit_from_action("set-info-field", Some(&commit)).unwrap());
    let bytes = crate::standards::v1_7::subsets::base::io::export::encode_pdf(&snapshot).unwrap();
    let parsed: Value = serde_json::from_str(&oracle::project_pdf_1_7(&bytes).unwrap().to_string()).unwrap();
    assert_eq!(parsed["metadata"], case["after"]);
}

#[test]
fn canvas_repaints_image_samples_after_replacement() {
    let fixture: Value = serde_json::from_str(semio_framework_test_fixtures::fixture_text!("../../🧪️image-paint.json")).unwrap();
    let bytes = |state: &str| serde_json::from_value::<Vec<u8>>(fixture[state].clone()).unwrap();
    let width_points = fixture["page"][0].as_f64().unwrap();
    let height_points = fixture["page"][1].as_f64().unwrap();
    let mut page = PdfPage::new(width_points, height_points);
    page.content = vec![
        PdfOp::Save,
        PdfOp::Transform { matrix: serde_json::from_value(fixture["matrix"].clone()).unwrap() },
        PdfOp::PaintXObject { name: "Im1".into() },
        PdfOp::Restore,
    ].into();
    let mut snapshot = PdfSnapshot::default();
    snapshot.pages.push(page);
    let width = fixture["width"].as_u64().unwrap() as u32;
    let height = fixture["height"].as_u64().unwrap() as u32;
    snapshot.images.push(PdfImage::rgb8("Im1", width, height, bytes("before")));
    let object = objects(&snapshot).into_iter().find(|object| object.kind == ObjectKind::Image).unwrap();
    let verify = |snapshot: &PdfSnapshot, expected: Vec<u8>| {
        let canvas: Value = serde_json::from_str(&canvas_layers(snapshot, &in_column(snapshot), Some(&object.id), semio_ui_locale::Locale::En)).unwrap();
        let image = canvas.as_array().unwrap().iter().find(|layer| layer["id"] == object.id.as_str()).unwrap();
        assert_eq!(image["kind"], "image");
        for (index, key) in ["x", "y", "width", "height"].into_iter().enumerate() {
            assert_eq!(image[key].as_f64(), fixture["bounds"][index].as_f64());
        }
        let data = image["image"]["src"].as_str().unwrap().strip_prefix("data:image/png;base64,").unwrap();
        let png = semio_framework_io_base64::base64_standard_decode(data).unwrap();
        let raster = semio_framework_pixels::decode_png(&png).unwrap();
        assert_eq!((raster.width, raster.height), (width, height));
        assert_eq!(raster.pixels, expected);
        render_window(snapshot, Locale::En).expect("image scene admission");
    };
    let opaque_rgba = |state| bytes(state).chunks_exact(3).flat_map(|rgb| [rgb[0], rgb[1], rgb[2], 255]).collect();
    verify(&snapshot, opaque_rgba("before"));
    let set_mask = |snapshot: &mut PdfSnapshot, kind: &str, value: String| {
        apply(snapshot, edit_from_action("set-image-mask", Some(&args(vec![
            ("object", semio_framework_value::DslValue::String("Im1".into())),
            ("text", semio_framework_value::DslValue::String(kind.into())),
            ("extra", semio_framework_value::DslValue::String(value)),
        ]))).unwrap());
    };
    let mut masked = snapshot.clone();
    masked.images[0].decode = serde_json::from_value(fixture["decode"].clone()).unwrap();
    let key = fixture["mask"].as_array().unwrap().iter().map(Value::to_string).collect::<Vec<_>>().join(",");
    set_mask(&mut masked, "colorKey", key);
    verify(&masked, bytes("maskedRgba"));
    for case in fixture["referencedMasks"].as_array().unwrap() {
        let mut masked = snapshot.clone();
        if let Some(source) = case.get("source") {
            masked.images[0] = PdfImage::rgb8("Im1", width, height, serde_json::from_value(source.clone()).unwrap());
        }
        let kind = case["kind"].as_str().unwrap();
        let number = |key: &str| case[key].as_u64().unwrap().try_into().unwrap();
        let samples: Vec<u32> = serde_json::from_value(case["samples"].clone()).unwrap();
        let mut mask = PdfImage::packed("Mask1", number("width"), number("height"), PdfColorSpace::DeviceGray, number("bits"),
            pack_samples(number("width"), number("height"), 1, number("bits"), &samples).unwrap());
        mask.image_mask = kind == "stencil";
        if mask.image_mask {
            mask.color_space = None;
        }
        mask.decode = serde_json::from_value(case["decode"].clone()).unwrap();
        mask.matte = serde_json::from_value(case["matte"].clone()).unwrap();
        masked.images.push(mask);
        if case["overridesColorKey"] == true {
            set_mask(&mut masked, "colorKey", "0,255,0,255,0,255".into());
        }
        set_mask(&mut masked, kind, "Mask1".into());
        verify(&masked, serde_json::from_value(case["expectedRgba"].clone()).unwrap());
    }
    let samples = bytes("after").iter().map(u8::to_string).collect::<Vec<_>>().join(",");
    apply(&mut snapshot, edit_from_action("set-image", Some(&args(vec![
        ("page", semio_framework_value::DslValue::float(1.0)),
        ("object", semio_framework_value::DslValue::String(object.id.clone())),
        ("width", semio_framework_value::DslValue::float(f64::from(width))),
        ("height", semio_framework_value::DslValue::float(f64::from(height))),
        ("text", semio_framework_value::DslValue::String(samples)),
    ]))).unwrap());
    verify(&snapshot, opaque_rgba("after"));
}

#[test]
fn canvas_paints_base14_glyph_outlines_at_the_pdf_baseline() {
    let fixture: Value = serde_json::from_str(semio_framework_test_fixtures::fixture_text!("../../🧪️text-paint.json")).unwrap();
    let mut page = PdfPage::new(fixture["page"][0].as_f64().unwrap(), fixture["page"][1].as_f64().unwrap());
    let expected = &fixture["expected"];
    page.content = vec![
        PdfOp::Transform { matrix: serde_json::from_value(fixture["ctm"].clone()).unwrap() },
        PdfOp::BeginText,
        PdfOp::SetFont { name: "F1".into(), size: expected["text"]["size"].as_f64().unwrap() },
        PdfOp::SetTextMatrix { matrix: serde_json::from_value(fixture["textMatrix"].clone()).unwrap() },
        PdfOp::SetTextRise { rise: fixture["textRise"].as_f64().unwrap() },
        PdfOp::ShowText { text: PdfTextString::text(expected["text"]["content"].as_str().unwrap()) },
        PdfOp::EndText,
    ].into();
    let mut snapshot = PdfSnapshot::default();
    snapshot.pages.push(page);
    snapshot.fonts.push(PdfFont::standard("F1", fixture["baseFont"].as_str().unwrap()));
    let scene: Value = serde_json::from_str(&canvas_layers(&snapshot, &in_column(&snapshot), None, semio_ui_locale::Locale::En)).unwrap();
    let layer = &scene[1];
    assert_eq!(layer["fillRule"], expected["fillRule"]);
    let segments = layer["segments"].as_array().expect("Base 14 outline paths");
    assert!(segments.iter().any(|segment| segment["kind"] == "cubic"));
    assert_eq!(segments.iter().filter(|segment| segment["kind"] == "close").count(), expected["contours"].as_u64().unwrap() as usize);
    for axis in 0..6 {
        assert_eq!(layer["transform"][axis].as_f64(), expected["transform"][axis].as_f64());
    }
    render_window(&snapshot, Locale::En).expect("Base 14 outline scene admission");
}

#[test]
fn moving_resizing_and_deleting_an_annotation_preserves_its_note_until_removal() {
    use semio_framework_test_fixtures::fixture_bytes;
    use crate::standards::v1_7::subsets::base::io::{export::encode_pdf, import::decode_pdf};
    let before = fixture_bytes!("../../../../../../🧪️tests/🧫️fixtures/📍️remove-annotation/⬅️before.pdf");
    let after = fixture_bytes!("../../../../../../🧪️tests/🧫️fixtures/📍️remove-annotation/➡️after.pdf");
    let mut doc = decode_pdf(before).unwrap();
    let original = doc.pages[0].annotations[0].clone();
    for (action, rect) in [("move", [5.0, 8.0, 25.0, 28.0]), ("resize", [5.0, 8.0, 65.0, 78.0])] {
        let edit = edit_from_action(action, Some(&args(vec![
            ("page", semio_framework_value::DslValue::float(1.0)),
            ("object", semio_framework_value::DslValue::String("p0:a0".into())),
            ("x", semio_framework_value::DslValue::float(5.0)), ("y", semio_framework_value::DslValue::float(8.0)),
            ("width", semio_framework_value::DslValue::float(60.0)), ("height", semio_framework_value::DslValue::float(70.0)),
        ]))).unwrap();
        apply(&mut doc, edit);
        assert_eq!(doc.pages[0].annotations[0].rect, rect);
        assert_eq!(doc.pages[0].annotations[0].contents, original.contents);
    }
    let removal = edit_from_action("delete", Some(&args(vec![
        ("page", semio_framework_value::DslValue::float(1.0)),
        ("object", semio_framework_value::DslValue::String("p0:a0".into())),
    ]))).unwrap();
    apply(&mut doc, removal);
    let reopened = decode_pdf(&encode_pdf(&doc).unwrap()).unwrap();
    let independent = decode_pdf(after).unwrap();
    assert!(independent.pages[0].annotations.is_empty());
    assert_eq!(reopened.pages[0].annotations, independent.pages[0].annotations);
    assert_eq!(reopened.pages[1].text(), independent.pages[1].text());
}

#[test]
fn canvas_paints_nested_form_content_at_its_pdf_placement() {
    let fixture: Value = serde_json::from_str(semio_framework_test_fixtures::fixture_text!("../../🧪️form-paint.json")).unwrap();
    let forms = fixture["forms"].as_array().unwrap();
    let stream = |dictionary: &str, data: &str| format!("<< {dictionary} /Length {} >>\nstream\n{data}\nendstream", data.len());
    let coordinates = |values: &Value| values.as_array().unwrap().iter().map(Value::to_string).collect::<Vec<_>>().join(" ");
    let mut pdf_objects = vec![
        "<< /Type /Catalog /Pages 2 0 R >>".to_string(),
        "<< /Type /Pages /Kids [3 0 R] /Count 1 >>".into(),
        format!("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {}] /Contents 4 0 R /Resources << /XObject << /Outer 5 0 R >> >> >>", coordinates(&fixture["page"])),
        stream("", fixture["pageContent"].as_str().unwrap()),
    ];
    for form in forms {
        let resources = if form["use"].is_null() { "" } else { "/Resources << /XObject << /Inner 6 0 R >> >>" };
        let dictionary = format!("/Type /XObject /Subtype /Form /BBox [{}] /Matrix [{}] {resources}", coordinates(&form["bbox"]), coordinates(&form["matrix"]));
        pdf_objects.push(stream(&dictionary, form["content"].as_str().unwrap()));
    }
    let bytes = pdf_objects_bytes(&pdf_objects);
    let snapshot = crate::standards::v1_7::subsets::base::io::import::decode_pdf(bytes.as_bytes()).unwrap();
    let selectable = objects(&snapshot);
    assert_eq!(selectable.len(), 1);
    assert_eq!(selectable[0].kind, ObjectKind::Form);
    let scene: Value = serde_json::from_str(&canvas_layers(&snapshot, &in_column(&snapshot), None, semio_ui_locale::Locale::En)).unwrap();
    assert_eq!(scene.as_array().unwrap().len(), 3);
    for (layer, form) in scene.as_array().unwrap()[1..].iter().zip(forms) {
        assert!(layer["id"].as_str().unwrap().starts_with(&selectable[0].id));
        for axis in 0..4 {
            assert_eq!(layer["clipRect"][axis].as_f64(), form["clip"][axis].as_f64());
        }
        assert_point(&layer["segments"][0]["to"], &form["start"]);
        assert_point(&layer["segments"][2]["to"], &form["end"]);
    }
    assert_eq!(hit_test(&snapshot, &in_column(&snapshot), 42.0, 60.0).as_deref(), Some(selectable[0].id.as_str()));
    assert_eq!(hit_test(&snapshot, &in_column(&snapshot), 65.0, 60.0), None);
}

fn pdf_objects_bytes(objects: &[String]) -> String {
    let mut pdf = "%PDF-1.7\n".to_string();
    let mut xref = String::new();
    for (index, object) in objects.iter().enumerate() {
        xref.push_str(&format!("{:010} 00000 n \n", pdf.len()));
        pdf.push_str(&format!("{} 0 obj\n{object}\nendobj\n", index + 1));
    }
    let size = objects.len() + 1;
    pdf.push_str(&format!("xref\n0 {size}\n0000000000 65535 f \n{xref}trailer\n<< /Root 1 0 R /Size {size} >>\nstartxref\n{}\n%%EOF\n", pdf.len()));
    pdf
}

#[test]
fn canvas_viewport_crops_page_paint_and_hit_testing() {
    let fixture: Value = serde_json::from_str(semio_framework_test_fixtures::fixture_text!("../../🧪️page-viewport.json")).unwrap();
    let content = fixture["rectangles"].as_array().unwrap().iter().flat_map(|rectangle| {
        let [r, g, b]: [f64; 3] = serde_json::from_value(rectangle["rgb"].clone()).unwrap();
        let [x, y, width, height]: [f64; 4] = serde_json::from_value(rectangle["bounds"].clone()).unwrap();
        [PdfOp::SetFillRgb { r, g, b }, PdfOp::Rectangle { x, y, width, height }, PdfOp::Fill]
    }).collect::<PdfContent>();
    let point = |value: &Value| -> [f64; 2] { serde_json::from_value(value.clone()).unwrap() };

    for case in fixture["cases"].as_array().unwrap() {
        for crop in ["cropBox", "overrunCropBox"] {
            let mut snapshot = PdfSnapshot::default();
            snapshot.pages.push(PdfPage {
                media_box: serde_json::from_value(fixture["mediaBox"].clone()).unwrap(),
                crop_box: Some(serde_json::from_value(fixture[crop].clone()).unwrap()),
                user_unit: fixture["userUnit"].as_f64(),
                rotate: case["rotate"].as_i64().unwrap() as i32,
                content: content.clone(),
                ..Default::default()
            });
            snapshot.pages.push(PdfPage::new(100.0, 100.0));

            let id = objects(&snapshot)[0].id.clone();
            let scene: Value = serde_json::from_str(&canvas_layers(&snapshot, &in_column(&snapshot), Some(&id), semio_ui_locale::Locale::En)).unwrap();
            let [width, height] = point(&case["size"]);
            assert_point(&scene[0]["segments"][2]["to"], &case["size"]);
            assert_layer_point(&scene[2], &scene[2]["segments"][0]["to"], &case["firstPoint"]);
            for layer in &scene.as_array().unwrap()[2..] {
                let clip: [f64; 4] = serde_json::from_value(layer["clipRect"].clone()).unwrap();
                assert_eq!(clip, [0.0, 0.0, width, height]);
            }
            let [x, y] = point(&case["ink"]);
            assert_eq!(hit_test(&snapshot, &in_column(&snapshot), x, y).as_deref(), Some(id.as_str()));
            let [x, y] = point(&case["blank"]);
            assert_eq!(hit_test(&snapshot, &in_column(&snapshot), x, y), None);
            if case["rotate"] == 90 {
                assert_eq!(scene[1]["segments"][0]["to"][1].as_f64(), fixture["secondPageTop"].as_f64());
                for probe in ["outsideFirstPage", "onSecondPage"] {
                    let [x, y] = point(&fixture[probe]);
                    assert_eq!(hit_test(&snapshot, &in_column(&snapshot), x, y), None);
                }
                let [x, y, width, height]: [f64; 4] = serde_json::from_value(fixture["secondPageInk"].clone()).unwrap();
                snapshot.pages[1].content = vec![PdfOp::Rectangle { x, y, width, height }, PdfOp::Fill].into();
                let [x, y] = point(&fixture["onSecondPage"]);
                assert_eq!(hit_test(&snapshot, &in_column(&snapshot), x, y).as_deref(), Some("p1:v0"));
                let [x, y] = point(&fixture["pageGap"]);
                assert_eq!(hit_test(&snapshot, &in_column(&snapshot), x, y), None);
            }
        }
    }
}

#[test]
fn deleting_a_path_retains_the_graphics_state_used_by_the_next_path() {
    let case: Value = serde_json::from_str(semio_framework_test_fixtures::fixture_text!("../../🧪️delete-path.json")).unwrap();
    let pdf = pdf_with_content(50, 50, case["before"].as_str().unwrap());
    let mut snapshot = crate::standards::v1_7::subsets::base::io::import::decode_pdf(pdf.as_bytes()).unwrap();
    let removal = edit_from_action("delete", Some(&args(vec![
        ("page", semio_framework_value::DslValue::float(1.0)),
        ("object", semio_framework_value::DslValue::String("p0:v0".into())),
    ]))).unwrap();
    apply(&mut snapshot, removal);
    let remaining = objects(&snapshot);
    assert_eq!(remaining.len(), 1);
    assert_eq!(remaining[0].fill, [1.0, 0.0, 0.0]);
    assert_eq!(remaining[0].x, 20.0);
    let bytes = crate::standards::v1_7::subsets::base::io::export::encode_pdf(&snapshot).unwrap();
    let expected = pdf_with_content(50, 50, case["after"].as_str().unwrap());
    use semio_s_artifact_stdio_pdf_test_oracle::standards::v1_7::subsets::base::project_pdf_1_7;
    let projection = |bytes: &[u8]| -> Value { serde_json::from_str(&project_pdf_1_7(bytes).unwrap().to_string()).unwrap() };
    assert_eq!(projection(&bytes)["pages"], projection(expected.as_bytes())["pages"]);

}

fn pdf_with_content(width: u64, height: u64, stream: &str) -> String {
    let objects = [
        "<< /Type /Catalog /Pages 2 0 R >>".to_string(),
        "<< /Type /Pages /Kids [3 0 R] /Count 1 >>".into(),
        format!("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {} {}] /Contents 4 0 R >>", width, height),
        format!("<< /Length {} >>\nstream\n{stream}\nendstream", stream.len()),
    ];
    let pdf = pdf_objects_bytes(&objects);
    pdf
}

#[test]
fn canvas_projects_axial_shading_with_unextended_ends() {
    let fixture: Value = serde_json::from_str(semio_framework_test_fixtures::fixture_text!("../../🧪️shading-paint.json")).unwrap();
    let words = |key: &str| fixture[key].as_array().unwrap().iter().map(Value::to_string).collect::<Vec<_>>().join(" ");
    let bbox = words("bbox");
    let coords = words("coords");
    let extend = words("extend");
    let colors = fixture["colors"].as_array().unwrap().iter().map(|color| color.as_array().unwrap().iter().map(Value::to_string).collect::<Vec<_>>().join(" ")).collect::<Vec<_>>();
    let objects = [
        "<< /Type /Catalog /Pages 2 0 R >>".to_string(),
        "<< /Type /Pages /Kids [3 0 R] /Count 1 >>".into(),
        format!("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {}] /Contents 4 0 R /Resources << /Shading << /Sh1 5 0 R >> >> >>", words("page")),
        "<< /Length 7 >>\nstream\n/Sh1 sh\nendstream".into(),
        format!("<< /ShadingType 2 /ColorSpace /DeviceRGB /BBox [{bbox}] /Coords [{coords}] /Extend [{extend}] /Function << /FunctionType 2 /Domain [0 1] /C0 [{}] /C1 [{}] /N 1 >> >>", colors[0], colors[1]),
    ];
    let bytes = pdf_objects_bytes(&objects);
    let snapshot = crate::standards::v1_7::subsets::base::io::import::decode_pdf(bytes.as_bytes()).unwrap();
    let scene: Value = serde_json::from_str(&canvas_layers(&snapshot, &in_column(&snapshot), None, semio_ui_locale::Locale::En)).unwrap();
    let layer = &scene[1];
    let fill = &layer["fill"];
    assert_eq!(fill["kind"], "linearGradient");
    for (index, axis) in ["x1", "y1", "x2", "y2"].into_iter().enumerate() {
        assert_eq!(fill[axis].as_f64(), fixture["coords"][index].as_f64());
    }
    let stops = fill["stops"].as_array().unwrap();
    assert_eq!(stops.len(), 2);
    for channel in 0..3 {
        assert_eq!(stops[0]["color"][channel].as_f64(), fixture["colors"][0][channel].as_f64());
        assert_eq!(stops[1]["color"][channel].as_f64(), fixture["colors"][1][channel].as_f64());
    }
    for axis in 0..6 {
        assert_eq!(layer["transform"][axis].as_f64(), fixture["transform"][axis].as_f64());
    }
    let vertices = layer["segments"].as_array().unwrap().iter().filter_map(|segment| {
        Some([segment["to"][0].as_f64()?, segment["to"][1].as_f64()?])
    }).collect::<Vec<_>>();
    let expected = &fixture["expectedRect"];
    assert_eq!(vertices.len(), 4);
    assert!(vertices.iter().all(|point| (0..2).all(|axis| {
        [axis, axis + 2].into_iter().any(|bound| (point[axis] - expected[bound].as_f64().unwrap()).abs() < 1e-8)
    })));
}

#[test]
fn restyling_one_path_preserves_its_neighbors() {
    let case: Value = serde_json::from_str(semio_framework_test_fixtures::fixture_text!("../../🧪️edit-paint.json")).unwrap();
    let pdf = pdf_with_content(50, 50, case["before"].as_str().unwrap());
    let mut doc = crate::standards::v1_7::subsets::base::io::import::decode_pdf(pdf.as_bytes()).unwrap();
    let original = objects(&doc);
    let target = &original[1].id;
    let edit = edit_from_action("set-fill", Some(&args(vec![
        ("page", semio_framework_value::DslValue::float(1.0)),
        ("object", semio_framework_value::DslValue::String(target.clone())),
        ("red", semio_framework_value::DslValue::float(0.0)), ("green", semio_framework_value::DslValue::float(1.0)),
        ("blue", semio_framework_value::DslValue::float(0.0)),
    ]))).unwrap();
    apply(&mut doc, edit);
    let edited = objects(&doc);
    assert_eq!(edited[0].fill, original[0].fill);
    assert_eq!(edited[1].fill, [0.0, 1.0, 0.0]);
    assert_eq!(edited[2].fill, original[2].fill);
    let bytes = crate::standards::v1_7::subsets::base::io::export::encode_pdf(&doc).unwrap();
    let expected = pdf_with_content(50, 50, case["after"].as_str().unwrap());
    use semio_s_artifact_stdio_pdf_test_oracle::standards::v1_7::subsets::base::project_pdf_1_7;
    let projection = |bytes: &[u8]| -> Value { serde_json::from_str(&project_pdf_1_7(bytes).unwrap().to_string()).unwrap() };
    assert_eq!(projection(&bytes)["pages"], projection(expected.as_bytes())["pages"]);
    assert_eq!(&edited[1].id, target, "editing paint preserves the inspector selection");
    let selected = target.clone();
    let stroke = edit_from_action("set-stroke", Some(&args(vec![
        ("page", semio_framework_value::DslValue::float(1.0)),
        ("object", semio_framework_value::DslValue::String(selected)),
        ("red", semio_framework_value::DslValue::float(0.0)), ("green", semio_framework_value::DslValue::float(0.0)),
        ("blue", semio_framework_value::DslValue::float(1.0)), ("width", semio_framework_value::DslValue::float(3.0)),
    ]))).unwrap();
    apply(&mut doc, stroke);
    let painted = objects(&doc);
    assert_eq!(painted[1].stroke, [0.0, 0.0, 1.0]);
    assert_eq!(painted[1].line_width, 3.0);
    assert_eq!(painted[2].stroke, original[2].stroke);
    assert_eq!(painted[2].line_width, original[2].line_width);

}

#[test]
fn canvas_clips_a_skewed_pdf_form_to_its_transformed_corners() {
    let fixture: Value = serde_json::from_str(semio_framework_test_fixtures::fixture_text!("../../🧪️oriented-form-clip.json")).unwrap();
    let words = |key: &str| fixture[key].as_array().unwrap().iter().map(Value::to_string).collect::<Vec<_>>().join(" ");
    let content = fixture["formContent"].as_str().unwrap();
    let objects = [
        "<< /Type /Catalog /Pages 2 0 R >>".to_string(),
        "<< /Type /Pages /Kids [3 0 R] /Count 1 >>".into(),
        format!("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {}] /Contents 4 0 R /Resources << /XObject << /Form 5 0 R >> >> >>", words("page")),
        "<< /Length 8 >>\nstream\n/Form Do\nendstream".into(),
        format!("<< /Type /XObject /Subtype /Form /BBox [{}] /Matrix [{}] /Length {} >>\nstream\n{content}\nendstream", words("bbox"), words("matrix"), content.len()),
    ];
    let bytes = pdf_objects_bytes(&objects);
    let snapshot = crate::standards::v1_7::subsets::base::io::import::decode_pdf(bytes.as_bytes()).unwrap();
    let scene: Value = serde_json::from_str(&canvas_layers(&snapshot, &in_column(&snapshot), None, semio_ui_locale::Locale::En)).unwrap();
    assert_eq!(scene[1]["clipPolygons"].as_array().unwrap().len(), 1);
    for point in 0..4 {
        assert_point(&scene[1]["clipPolygons"][0][point], &fixture["polygon"][point]);
    }
    for probe in fixture["probes"].as_array().unwrap() {
        let x = probe["at"][0].as_f64().unwrap() + 0.5;
        let y = probe["at"][1].as_f64().unwrap() + 0.5;
        assert_eq!(hit_test(&snapshot, &in_column(&snapshot), x, y).is_some(), probe["rgb"][1] == 0);
    }
}

#[test]
fn resizing_a_transformed_curve_moves_its_control_points() {
    let case: Value = serde_json::from_str(semio_framework_test_fixtures::fixture_text!("../../🧪️resize-curve.json")).unwrap();
    let file = |stream: &Value| pdf_with_content(240, 240, stream.as_str().unwrap());
    let open = |stream: &Value| crate::standards::v1_7::subsets::base::io::import::decode_pdf(file(stream).as_bytes()).unwrap();
    let mut doc = open(&case["before"]);
    let original = objects(&doc);
    let edit = edit_from_action("resize", Some(&args(vec![
        ("page", semio_framework_value::DslValue::float(1.0)),
        ("object", semio_framework_value::DslValue::String(original[0].id.clone())),
        ("x", semio_framework_value::DslValue::float(30.0)), ("y", semio_framework_value::DslValue::float(40.0)),
        ("width", semio_framework_value::DslValue::float(80.0)), ("height", semio_framework_value::DslValue::float(20.0)),
    ]))).unwrap();
    apply(&mut doc, edit);
    assert_eq!(canvas_layers(&doc, &in_column(&doc), None, semio_ui_locale::Locale::En), canvas_layers(&open(&case["after"]), &in_column(&open(&case["after"])), None, semio_ui_locale::Locale::En));
}

#[test]
fn moving_one_image_preserves_another_painted_in_the_same_transform() {
    let mut doc = sample();
    let case: Value = serde_json::from_str(semio_framework_test_fixtures::fixture_text!("../../🧪️image-move.json")).unwrap();
    let matrix: [f64; 6] = serde_json::from_value(case["ctm"].clone()).unwrap();
    doc.pages[0].content = vec![
        PdfOp::Transform { matrix },
        PdfOp::PaintXObject { name: "Im1".into() },
        PdfOp::PaintXObject { name: "Im1".into() },
    ].into();
    let images = objects(&doc);
    let edit = edit_from_action("move", Some(&args(vec![
        ("page", semio_framework_value::DslValue::float(1.0)),
        ("object", semio_framework_value::DslValue::String(images[0].id.clone())),
        ("x", semio_framework_value::DslValue::float(case["target"][0].as_f64().unwrap())),
        ("y", semio_framework_value::DslValue::float(case["target"][1].as_f64().unwrap())),
    ]))).unwrap();
    apply(&mut doc, edit);
    let result = objects(&doc);
    assert_eq!([result[0].x, result[0].y], [70.0, 90.0]);
    assert_eq!(result[1].ctm, matrix);
    assert_eq!(result[0].id, images[0].id);
}

#[test]
fn font_edits_preserve_following_text_and_existing_resources() {
    let case: Value = serde_json::from_str(semio_framework_test_fixtures::fixture_text!("../../🧪️font-edit.json")).unwrap();
    let mut doc = sample();
    let occupied = case["occupied"].as_str().unwrap();
    doc.fonts.push(PdfFont::standard(occupied, case["occupiedFont"].as_str().unwrap()));
    let content = &mut doc.pages[0].content;
    content.insert(content.len() - 1, PdfOp::ShowText { text: PdfTextString::text("Following") });
    let following = objects(&doc).into_iter().find(|object| object.text == "Following").unwrap();
    let selected = objects(&doc).into_iter().find(|object| object.kind == ObjectKind::Text).unwrap();
    let edit = edit_from_action("set-font", Some(&args(vec![
        ("page", semio_framework_value::DslValue::float(1.0)),
        ("object", semio_framework_value::DslValue::String(selected.id)),
        ("text", semio_framework_value::DslValue::String(case["replacement"].as_str().unwrap().into())),
    ]))).unwrap();
    apply(&mut doc, edit);
    let after = objects(&doc).into_iter().find(|object| object.text == "Following").unwrap();
    assert!((following.x - after.x).abs() < 0.001 && (following.y - after.y).abs() < 0.001);
    let fonts: Vec<_> = objects(&doc).into_iter().filter(|o| o.kind == ObjectKind::Text)
        .map(|o| doc.fonts.iter().find(|f| f.id == o.font).unwrap().base_font()).collect();
    assert_eq!(serde_json::json!(fonts), case["expected"]);
    assert_eq!(doc.fonts.iter().find(|f| f.id == occupied).unwrap().base_font(), case["occupiedFont"].as_str().unwrap());
}

#[test]
fn moving_a_show_operator_preserves_the_following_text_position() {
    let fixture: Value = serde_json::from_str(semio_framework_test_fixtures::fixture_text!("../../🧪️move-text-run.json")).unwrap();
    let mut doc = sample();
    doc.pages[0].content = vec![
        PdfOp::BeginText,
        PdfOp::SetFont { name: "F1".into(), size: 10.0 },
        PdfOp::MoveText { tx: 20.0, ty: 100.0 },
        PdfOp::ShowText { text: PdfTextString::text("A") },
        PdfOp::ShowText { text: PdfTextString::text("B") },
        PdfOp::EndText,
    ].into();
    let original = objects(&doc);
    assert!((original[1].x - fixture["followingX"].as_f64().unwrap()).abs() < 1e-5);
    let mut deleted = doc.clone();
    apply(&mut deleted, edit_from_action("delete", Some(&args(vec![
        ("object", semio_framework_value::DslValue::String(original[0].id.clone())),
        ("page", semio_framework_value::DslValue::float(1.0)),
    ]))).unwrap());
    let remaining = objects(&deleted);
    assert_eq!(remaining.len(), 1);
    assert_eq!(remaining[0].text, "B");
    assert!((remaining[0].x - original[1].x).abs() < 1e-5);
    let mut resized = doc.clone();
    let target = &fixture["resize"];
    apply(&mut resized, edit_from_action("resize", Some(&args(vec![
        ("object", semio_framework_value::DslValue::String(original[0].id.clone())),
        ("page", semio_framework_value::DslValue::float(1.0)),
        ("x", semio_framework_value::DslValue::float(target["x"].as_f64().unwrap())),
        ("y", semio_framework_value::DslValue::float(target["y"].as_f64().unwrap())),
        ("width", semio_framework_value::DslValue::float(target["width"].as_f64().unwrap())),
        ("height", semio_framework_value::DslValue::float(target["height"].as_f64().unwrap())),
    ]))).unwrap());
    let result = objects(&resized);
    for (actual, key) in [(result[0].x, "x"), (result[0].y, "y"), (result[0].width, "width"), (result[0].height, "height")] {
        assert!((actual - target[key].as_f64().unwrap()).abs() < 1e-5);
    }
    assert!((result[1].x - original[1].x).abs() < 1e-5);
    assert_eq!(result[1].y, original[1].y);
    let x = original[0].x + fixture["offset"][0].as_f64().unwrap();
    let y = original[0].y + fixture["offset"][1].as_f64().unwrap();
    apply(&mut doc, edit_from_action("move", Some(&args(vec![
        ("object", semio_framework_value::DslValue::String(original[0].id.clone())),
        ("page", semio_framework_value::DslValue::float(1.0)),
        ("x", semio_framework_value::DslValue::float(x)), ("y", semio_framework_value::DslValue::float(y)),
    ]))).unwrap());
    let moved = objects(&doc);
    assert_eq!(moved.len(), 2);
    assert_eq!((moved[0].x, moved[0].y), (x, y));
    assert!((moved[1].x - original[1].x).abs() < 1e-7);
    assert_eq!(moved[1].y, original[1].y);
    for snapshot in [&doc, &resized, &deleted] {
        use crate::standards::v1_7::subsets::base::io::{export::encode_pdf, import::decode_pdf};
        use semio_s_artifact_stdio_pdf_test_oracle::standards::v1_7::subsets::base::project_pdf_1_7;
        let bytes = encode_pdf(snapshot).unwrap();
        project_pdf_1_7(&bytes).expect("lopdf accepts the edited text document");
        let saved = objects(&decode_pdf(&bytes).unwrap());
        let expected = objects(snapshot);
        assert_eq!(saved.len(), expected.len());
        for (actual, expected) in saved.iter().zip(expected) {
            assert_eq!(actual.text, expected.text);
            for (a, b) in [(actual.x, expected.x), (actual.y, expected.y), (actual.width, expected.width), (actual.height, expected.height)] {
                assert!((a - b).abs() < 1e-4);
            }
        }
    }
}

#[test]
fn text_render_modes_select_fill_stroke_and_invisible_text() {
    let fixture: Value = serde_json::from_str(semio_framework_test_fixtures::fixture_text!("../../🧪️text-rendering.json")).unwrap();
    let mut doc = sample();
    let mut ops = vec![PdfOp::BeginText, PdfOp::SetFont { name: "F1".into(), size: 12.0 }];
    for mode in fixture["modes"].as_array().unwrap() {
        let value = mode["value"].as_u64().unwrap() as u32;
        ops.extend([PdfOp::SetTextRenderingMode { mode: value }, PdfOp::ShowText { text: PdfTextString::text(value.to_string()) }]);
    }
    ops.push(PdfOp::EndText);
    doc.pages[0].content = ops.into_iter().collect();
    let scene: Value = serde_json::from_str(&canvas_layers(&doc, &in_column(&doc), None, semio_ui_locale::Locale::En)).unwrap();
    assert_eq!(objects(&doc).len(), 8);
    for mode in fixture["modes"].as_array().unwrap() {
        let id = objects(&doc).into_iter().find(|object| object.text == mode["label"].as_str().unwrap()).map(|object| object.id).unwrap();
        let layer = scene.as_array().unwrap().iter().find(|layer| layer["id"].as_str() == Some(id.as_str()));
        if mode["fill"] == false && mode["stroke"] == false {
            assert!(layer.is_none());
        } else {
            let layer = layer.unwrap();
            assert_eq!(layer.get("fill").is_some(), mode["fill"].as_bool().unwrap());
            assert_eq!(layer.get("stroke").is_some(), mode["stroke"].as_bool().unwrap());
        }
    }
}

#[test]
fn skewed_image_pointer_hits_follow_its_painted_quadrilateral() {
    let fixture: Value = serde_json::from_str(semio_framework_test_fixtures::fixture_text!("../../🧪️oriented-form-clip.json")).unwrap();
    let mut page = PdfPage::new(100.0, 100.0);
    page.content = vec![PdfOp::Transform { matrix: [20.0, 10.0, 8.0, 16.0, 20.0, 20.0] }, PdfOp::PaintXObject { name: "Im1".into() }].into();
    let mut snapshot = PdfSnapshot::default();
    snapshot.pages.push(page);
    snapshot.images.push(PdfImage::rgb8("Im1", 1, 1, vec![255, 0, 0]));
    for probe in fixture["probes"].as_array().unwrap() {
        let x = probe["at"][0].as_f64().unwrap() + 0.5;
        let y = probe["at"][1].as_f64().unwrap() + 0.5;
        assert_eq!(hit_test(&snapshot, &in_column(&snapshot), x, y).is_some(), probe["rgb"][1] == 0);
    }
}

#[test]
fn blank_second_page_selects_its_own_inspector_and_rotation() {
    let _ui_arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let mut snapshot = sample();
    snapshot.info.subject = Some("Subject of the PDF".into());
    snapshot.pages.truncate(1);
    snapshot.pages.push(PdfPage::new(140.0, 190.0));
    let edit = edit_from_action("canvasPointerDown", Some(&args(vec![("x", semio_framework_value::DslValue::float(10.0)), ("y", semio_framework_value::DslValue::float(336.0))]))).unwrap();
    let result = emit_page_edit(&snapshot, &edit.action, &edit.payload).unwrap();
    let semio_plugin::Effect::DispatchAction { args: Some(selection), .. } = &result.effects[0] else { panic!("page selection") };
    let value = serde_json::Value::from(selection.clone());
    assert!(value["targets"].as_str().unwrap().contains("p1:paper"));
    let point = serde_json::json!({"x": 10.0, "y": 336.0, "screenX": 10.0, "screenY": 336.0, "button": 0.0});
    let picked = pointer_step(&snapshot, &[], &ViewState::default(), PointerMode::Edit, "canvasPointerDown", &point.to_string()).unwrap();
    assert_eq!(picked.view.map(|view| view.page), Some(1));
    let prior_object = objects(&snapshot).into_iter().find(|object| object.page == 0).expect("first-page object");
    for (current_page, selection) in [(1, Some("p0:paper")), (1, Some(prior_object.id.as_str())), (1, None), (99, None)] {
        let inspector = render_inspector(&snapshot, current_page, selection, &semio_plugin::TreeWindows::unhosted(), "s.stdio.pdf@1.7/*#editor", semio_plugin::UiPublicationRevision(17), Locale::En).unwrap();
        let mut shown = Vec::new();
        let mut bindings = Vec::new();
        semio_plugin::artifact_app_laws::observe_and_retire_fixture_tree(semio_plugin::built_to_component_tree(inspector), |node| collect_inspector(node, &mut bindings, &mut shown));
        assert!(shown.iter().any(|value| value == "140"));
        assert!(shown.iter().any(|value| value == "Subject of the PDF"));
        for name in ["insert-page", "move-page", "remove-page"] { assert!(bindings.iter().any(|value| value == name)); }
    }
    let edit = edit_from_action("set-page-rotation", Some(&args(vec![("page", semio_framework_value::DslValue::float(2.0)), ("x", semio_framework_value::DslValue::float(90.0))]))).unwrap();
    apply(&mut snapshot, edit);
    assert_eq!(snapshot.pages[1].rotate, 90);
    assert_eq!(snapshot.pages[0].rotate, 0);
}

#[test]
fn replacing_a_text_run_keeps_the_following_run_at_its_original_baseline() {
    let mut doc = sample();
    doc.pages[0].content = vec![
        PdfOp::BeginText, PdfOp::SetFont { name: "F1".into(), size: 12.0 },
        PdfOp::MoveText { tx: 20.0, ty: 100.0 },
        PdfOp::ShowText { text: PdfTextString::text("A") }, PdfOp::ShowText { text: PdfTextString::text("B") }, PdfOp::EndText,
    ].into();
    let original = objects(&doc);
    let edit = edit_from_action("set-text", Some(&args(vec![("page", semio_framework_value::DslValue::float(1.0)), ("object", semio_framework_value::DslValue::String(original[0].id.clone())), ("text", semio_framework_value::DslValue::String("Longer replacement".into()))]))).unwrap();
    apply(&mut doc, edit);
    let edited = objects(&doc);
    assert_eq!(edited[0].text, "Longer replacement");
    assert!((edited[1].x - original[1].x).abs() < 0.001);
    assert!((edited[1].y - original[1].y).abs() < 0.001);
}

#[test]
fn compound_pdf_clips_preserve_fill_rule_order_and_hit_testing() {
    let fixture: Value = serde_json::from_str(semio_framework_test_fixtures::fixture_text!("../../🧪️path-clips.json")).unwrap();
    let mut page = PdfPage::new(fixture["width"].as_f64().unwrap(), fixture["height"].as_f64().unwrap());
    page.content = fixture["ops"].as_array().unwrap().iter().map(|op| {
        let num = |index: usize| op[index].as_f64().unwrap();
        match op[0].as_str().unwrap() {
            "q" => PdfOp::Save,
            "Q" => PdfOp::Restore,
            "n" => PdfOp::EndPath,
            "W" => PdfOp::Clip,
            "W*" => PdfOp::ClipEvenOdd,
            "f" => PdfOp::Fill,
            "h" => PdfOp::ClosePath,
            "m" => PdfOp::MoveTo { x: num(1), y: num(2) },
            "l" => PdfOp::LineTo { x: num(1), y: num(2) },
            "c" => PdfOp::CurveTo { x1: num(1), y1: num(2), x2: num(3), y2: num(4), x3: num(5), y3: num(6) },
            "re" => PdfOp::Rectangle { x: num(1), y: num(2), width: num(3), height: num(4) },
            "rg" => PdfOp::SetFillRgb { r: num(1), g: num(2), b: num(3) },
            unexpected => panic!("unknown clip fixture operator {unexpected}"),
        }
    }).collect();
    let mut snapshot = PdfSnapshot::default();
    snapshot.pages.push(page);
    let scene: Value = serde_json::from_str(&canvas_layers(&snapshot, &in_column(&snapshot), None, semio_ui_locale::Locale::En)).unwrap();
    let expected = fixture["layers"].as_array().unwrap();
    let scene = &scene.as_array().unwrap()[1..];
    assert_eq!(scene.len(), expected.len());
    for (actual, expected) in scene.iter().zip(expected) {
        for key in ["segments", "fill", "fillRule", "clipPaths", "clipPolygons"] {
            assert_eq!(actual[key], expected[key], "clip fixture {key}");
        }
    }
    for probe in fixture["probes"].as_array().unwrap() {
        let id = probe["object"].as_u64().map(|ordinal| format!("p0:v{ordinal}"));
        assert_eq!(hit_test(&snapshot, &in_column(&snapshot), probe["at"][0].as_f64().unwrap() + 0.5, probe["at"][1].as_f64().unwrap() + 0.5), id);
    }
}

#[path = "📝️native-page-edit/🦀️.rs"]
mod native_page_edit;

#[path = "🧽️redaction/🦀️.rs"]
mod redaction;

#[path = "🧭️navigation/🦀️.rs"]
mod navigation;

#[path = "🧭️reference-integrity/🦀️.rs"]
mod reference_integrity;

#[path = "🔤️unicode-text/🦀️.rs"]
mod unicode_text;

#[test]
fn authored_strokes_round_trip_from_pdf_to_scene_and_selection() {
    let fixture: Value = serde_json::from_str(semio_framework_test_fixtures::fixture_text!("../../🧪️stroke-style.json")).unwrap();
    let pdf = pdf_with_content(fixture["width"].as_u64().unwrap(), fixture["height"].as_u64().unwrap(), fixture["ops"].as_str().unwrap());
    let snapshot = crate::standards::v1_7::subsets::base::io::import::decode_pdf(pdf.as_bytes()).unwrap();
    let scene: Value = serde_json::from_str(&canvas_layers(&snapshot, &in_column(&snapshot), None, semio_ui_locale::Locale::En)).unwrap();
    let layers = &scene.as_array().unwrap()[1..];
    let reference = fixture["layers"].as_array().unwrap();
    assert_eq!(layers.len(), reference.len());
    for (actual, expected) in layers.iter().zip(reference) {
        assert_eq!(actual["stroke"]["cap"], expected["stroke"]["cap"]);
        assert_eq!(actual["stroke"]["join"], expected["stroke"]["join"]);
        let numbers = |values: &Value| values.as_array().unwrap().iter().map(|value| value.as_f64().unwrap()).collect::<Vec<_>>();
        for key in ["width", "dashOffset", "miterLimit"] {
            assert_eq!(actual["stroke"][key].as_f64(), expected["stroke"][key].as_f64());
        }
        for key in ["dash", "color"] {
            assert_eq!(numbers(&actual["stroke"][key]), numbers(&expected["stroke"][key]));
        }
        assert_eq!(numbers(&actual["transform"]), numbers(&expected["transform"]));
        for (actual, expected) in actual["segments"].as_array().unwrap().iter().zip(expected["segments"].as_array().unwrap()) {
            assert_eq!(actual["kind"], expected["kind"]);
            if expected["kind"] != "close" { assert_point(&actual["to"], &expected["to"]); }
        }
    }
    for probe in fixture["probes"].as_array().unwrap() {
        let expected = probe["object"].as_u64().map(|ordinal| format!("p0:v{ordinal}"));
        let x = probe["at"][0].as_f64().unwrap() + 0.5;
        let y = probe["at"][1].as_f64().unwrap() + 0.5;
        assert_eq!(hit_test(&snapshot, &in_column(&snapshot), x, y), expected, "{probe}");
    }
}

#[test]
fn canvas_paints_selected_annotation_appearance_at_the_authored_rect() {
    let fixture: Value = serde_json::from_str(semio_framework_test_fixtures::fixture_text!("../../🧪️annotation-appearance.json")).unwrap();
    let words = |key: &str| fixture[key].as_array().unwrap().iter().map(Value::to_string).collect::<Vec<_>>().join(" ");
    let stream = |key: &str| {
        let content = fixture[key].as_str().unwrap();
        format!("<< /Type /XObject /Subtype /Form /BBox [{}] /Matrix [{}] /Length {} >>\nstream\n{content}\nendstream", words("bbox"), words("matrix"), content.len())
    };
    let appearance = format!("<< /Type /Annot /Subtype /Stamp /Rect [{}] /AP << /N << /On 5 0 R /Off 6 0 R >> >> /AS /{} >>", words("rect"), fixture["state"].as_str().unwrap());
    let pdf = pdf_objects_bytes(&[
        "<< /Type /Catalog /Pages 2 0 R >>".into(),
        "<< /Type /Pages /Kids [3 0 R] /Count 1 >>".into(),
        format!("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {}] /Annots [4 0 R] >>", words("page")),
        appearance,
        stream("selected"),
        stream("unselected"),
    ]);
    let mut snapshot = crate::standards::v1_7::subsets::base::io::import::decode_pdf(pdf.as_bytes()).unwrap();
    let scene: Value = serde_json::from_str(&canvas_layers(&snapshot, &in_column(&snapshot), None, semio_ui_locale::Locale::En)).unwrap();
    assert_eq!(scene.as_array().unwrap().len(), 2);
    assert!(scene[1]["id"].as_str().unwrap().starts_with("p0:a0/"));
    assert_eq!(scene[1]["fill"]["color"], serde_json::json!([1.0, 0.0, 0.0, 1.0]));
    assert_point(&scene[1]["segments"][0]["to"], &fixture["start"]);
    assert_point(&scene[1]["segments"][2]["to"], &fixture["end"]);
    for axis in 0..4 { assert_eq!(scene[1]["clipRect"][axis].as_f64(), fixture["clip"][axis].as_f64()); }
    assert_eq!(hit_test(&snapshot, &in_column(&snapshot), 100.0, 80.0).as_deref(), Some("p0:a0"));
    snapshot.pages[0].annotations[0].flags |= 32;
    let hidden: Value = serde_json::from_str(&canvas_layers(&snapshot, &in_column(&snapshot), None, semio_ui_locale::Locale::En)).unwrap();
    assert_eq!(hidden.as_array().unwrap().len(), 1);
    assert_eq!(hit_test(&snapshot, &in_column(&snapshot), 100.0, 80.0), None);
}

#[test]
fn canvas_paints_authored_type3_glyphs_and_pdf_text_adjustments() {
    let fixture: Value = serde_json::from_str(semio_framework_test_fixtures::fixture_text!("../../🧪️type3-paint.json")).unwrap();
    let words = |entry: &Value| entry.as_array().unwrap().iter().map(Value::to_string).collect::<Vec<_>>().join(" ");
    let stream = |body: &str| format!("<< /Length {} >>\nstream\n{body}\nendstream", body.len());
    let font = &fixture["type3"];
    let mut rows = vec![
        "<< /Type /Catalog /Pages 2 0 R >>".into(),
        "<< /Type /Pages /Kids [3 0 R] /Count 1 >>".into(),
        format!("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {}] /Contents 4 0 R /Resources << /Font << /F1 5 0 R >> >> >>", words(&fixture["page"])),
        stream(fixture["pageContent"].as_str().unwrap()),
        format!("<< /Type /Font /Subtype /Type3 /FontBBox [{}] /FontMatrix [{}] /FirstChar 65 /LastChar 66 /Widths [{}] /Encoding << /Differences [65 /A /B] >> /CharProcs << /A 6 0 R /B 7 0 R >> /Resources <<>> >>", words(&font["bbox"]), words(&font["matrix"]), words(&font["widths"])),
    ];
    for (glyph, width) in font["glyphs"].as_array().unwrap().iter().zip(font["widths"].as_array().unwrap()) {
        rows.push(stream(&format!("{width} 0 d0 {}", glyph.as_str().unwrap())));
    }
    let input = pdf_objects_bytes(&rows);
    let snapshot = crate::standards::v1_7::subsets::base::io::import::decode_pdf(input.as_bytes()).unwrap();
    let scene: Value = serde_json::from_str(&canvas_layers(&snapshot, &in_column(&snapshot), None, semio_ui_locale::Locale::En)).unwrap();
    let scene = scene.as_array().unwrap();
    assert_eq!(scene.len(), 3);
    for glyph in 0..2 {
        let layer = &scene[glyph + 1];
        assert!(layer["id"].as_str().unwrap().starts_with("p0:t0/"));
        assert_point(&layer["segments"][0]["to"], &fixture["starts"][glyph]);
        assert_eq!(layer["fill"]["color"][if glyph == 0 { 0 } else { 2 }].as_f64(), Some(1.0));
    }
    for rendering in fixture["renderModes"].as_array().unwrap() {
        let mode = rendering["mode"].as_u64().unwrap();
        let content = fixture["pageContent"].as_str().unwrap().replacen(" Tf ", &format!(" Tf {mode} Tr "), 1);
        rows[3] = stream(&content);
        let input = pdf_objects_bytes(&rows);
        let decoded = crate::standards::v1_7::subsets::base::io::import::decode_pdf(input.as_bytes()).unwrap();
        let actual: Vec<Value> = serde_json::from_str(&canvas_layers(&decoded, &in_column(&decoded), None, semio_ui_locale::Locale::En)).unwrap();
        if rendering["visible"].as_bool().unwrap() {
            assert_eq!(&actual, scene);
        } else {
            assert_eq!(actual.len(), 1);
        }
    }
}

#[test]
fn canvas_paints_the_embedded_true_type_program_as_curved_outlines() {
    use std::fmt::Write;
    let case: Value = serde_json::from_str(semio_framework_test_fixtures::fixture_text!("../../🧪️truetype-outline.json")).unwrap();
    let font = semio_framework_test_fixtures::fixture_bytes!("../../../../../../../../../../../../../../../🧰️framework/🛍️products/📓️print/🖼️assets/🔤️font/🖥️share-tech-mono/💻️ShareTechMono-Regular.ttf");
    let widths = &case["widths"];
    let (first, last, advance) = (widths["first"].as_u64().unwrap(), widths["last"].as_u64().unwrap(), widths["advance"].as_u64().unwrap());
    let advances = (first..=last).map(|_| advance.to_string()).collect::<Vec<_>>().join(" ");
    let mut hex = String::with_capacity(font.len() * 2 + 1);
    for byte in font { write!(hex, "{byte:02x}").unwrap(); }
    hex.push('>');
    let content = format!("BT /F1 32 Tf 1 0 0 1 20 40 Tm <{}> Tj ET", case["codes"].as_str().unwrap());
    let pdf = |content: &str| pdf_objects_bytes(&[
        "<< /Type /Catalog /Pages 2 0 R >>".into(),
        "<< /Type /Pages /Kids [3 0 R] /Count 1 >>".into(),
        format!("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {} {}] /Resources << /Font << /F1 5 0 R >> >> /Contents 4 0 R >>", case["page"][0], case["page"][1]),
        format!("<< /Length {} >>\nstream\n{content}\nendstream", content.len()),
        format!("<< /Type /Font /Subtype /TrueType /BaseFont /ShareTechMono-Regular /Encoding /WinAnsiEncoding /FontDescriptor 6 0 R /FirstChar {first} /LastChar {last} /Widths [{advances}] >>"),
        "<< /Type /FontDescriptor /FontName /ShareTechMono-Regular /Flags 32 /FontBBox [0 -250 700 850] /ItalicAngle 0 /Ascent 800 /Descent -200 /CapHeight 675 /StemV 80 /FontFile2 7 0 R >>".into(),
        format!("<< /Filter /ASCIIHexDecode /Length {} /Length1 {} >>\nstream\n{hex}\nendstream", hex.len(), font.len()),
    ]);
    let decode = |content: &str| crate::standards::v1_7::subsets::base::io::import::decode_pdf(pdf(content).as_bytes()).unwrap();
    let decoded = decode(&content);
    assert_eq!(decoded.pages[0].text(), case["paintText"].as_str().unwrap());
    let scene: Value = serde_json::from_str(&canvas_layers(&decoded, &in_column(&decoded), None, semio_ui_locale::Locale::En)).unwrap();
    assert_eq!(scene[1]["id"].as_str(), Some("p0:t0"));
    assert!(scene[1].get("text").is_none());
    let matrix = |value: &Value| serde_json::from_value::<[f64; 6]>(value.clone()).unwrap();
    assert_eq!(matrix(&scene[1]["transform"]), matrix(&case["matrix"]));
    let segments = scene[1]["segments"].as_array().unwrap();
    assert!(segments.len() >= 32);
    assert!(segments.iter().any(|segment| segment["kind"] == "cubic"));
    let clip = decode(case["clip"]["content"].as_str().unwrap());
    let scene: Value = serde_json::from_str(&canvas_layers(&clip, &in_column(&clip), None, semio_ui_locale::Locale::En)).unwrap();
    let layers = scene.as_array().unwrap();
    assert_eq!(layers.len(), 3, "clip-only glyphs themselves do not paint");
    let paths = layers[1]["clipPaths"].as_array().unwrap();
    assert_eq!(paths.len(), 1, "a text object contributes one combined clip");
    assert_eq!(paths[0]["fillRule"], "nonzero");
    let glyphs = paths[0]["segments"].as_array().unwrap();
    for region in case["clip"]["regions"].as_array().unwrap() {
        let [left, top, right, bottom] = serde_json::from_value::<[f64; 4]>(region.clone()).unwrap();
        assert!(glyphs.iter().filter_map(|segment| segment.get("to")).any(|point| {
            let x = point[0].as_f64().unwrap();
            let y = point[1].as_f64().unwrap();
            (left..=right).contains(&x) && (top..=bottom).contains(&y)
        }));
    }
    assert!(layers[2].get("clipPaths").is_none(), "Q restores the preceding clip");
    let mut raw = decoded;
    let shown = raw.pages[0].content.iter_mut().find_map(|op| match op { PdfOp::ShowText { text } => Some(text), _ => None }).unwrap();
    *shown = PdfTextString::Codes { codes: vec![65, 103, 233, 128] };
    let objects = objects(&raw);
    assert_eq!(objects[0].text, case["paintText"].as_str().unwrap());
    assert!((objects[0].width - 64.0).abs() < 0.001);
}

#[path = "🔆️coded-image/🦀️.rs"]
mod coded_image;

#[path = "🧭️palette/🦀️.rs"]
mod command_palette;

#[path = "📝️form-widgets/🦀️.rs"]
mod form_widget_presses;

#[path = "🌈️paint-fidelity/🦀️.rs"]
mod paint_fidelity;

#[path = "🧰️page-tools/🦀️.rs"]
mod page_tools;

#[path = "✒️visual-signature/🦀️.rs"]
mod visual_signature;

#[path = "📖️page-spread/🦀️.rs"]
mod page_spread;

#[path = "🧊️paint-cache/🦀️.rs"]
mod paint_cache;

#[path = "📚️long-document/🦀️.rs"]
mod long_document;

fn navigation_fixture() -> (Value, PdfSnapshot) {
    let fixture: Value = serde_json::from_str(semio_framework_test_fixtures::fixture_text!("../../🧪️viewer-navigation.json")).unwrap();
    let mut snapshot = PdfSnapshot::default();
    for spec in fixture["pages"].as_array().unwrap() {
        let mut page = PdfPage::new(spec["width"].as_f64().unwrap(), spec["height"].as_f64().unwrap());
        page.content.push(PdfOp::BeginText);
        page.content.push(PdfOp::SetFont { name: "F1".into(), size: 12.0 });
        for (line, text) in spec["texts"].as_array().unwrap().iter().enumerate() {
            page.content.push(PdfOp::SetTextMatrix { matrix: [1.0, 0.0, 0.0, 1.0, 15.0, 250.0 - 30.0 * line as f64] });
            page.content.push(PdfOp::ShowText { text: PdfTextString::text(text.as_str().unwrap()) });
        }
        page.content.push(PdfOp::EndText);
        snapshot.pages.push(page);
    }
    (fixture, snapshot)
}

#[test]
fn zoom_modes_and_steps_match_the_fixture() {
    let (fixture, snapshot) = navigation_fixture();
    let viewport = (fixture["viewport"][0].as_f64().unwrap(), fixture["viewport"][1].as_f64().unwrap());
    for case in fixture["fit"].as_array().unwrap() {
        let mode = match case["mode"].as_str().unwrap() {
            "fit-width" => ZoomMode::FitWidth,
            "fit-page" => ZoomMode::FitPage,
            "actual-size" => ZoomMode::ActualSize,
            _ => ZoomMode::Factor(case["factor"].as_f64().unwrap()),
        };
        let view = ViewState { mode, page: case["page"].as_u64().unwrap() as usize, ..ViewState::default() };
        assert!((resolve_zoom(&snapshot, &view, viewport) - case["zoom"].as_f64().unwrap()).abs() < 1e-9, "{case}");
    }
    for pair in fixture["zoom_in"].as_array().unwrap() {
        assert_eq!(zoom_in(pair[0].as_f64().unwrap()), pair[1].as_f64().unwrap());
    }
    for pair in fixture["zoom_out"].as_array().unwrap() {
        assert_eq!(zoom_out(pair[0].as_f64().unwrap()), pair[1].as_f64().unwrap());
    }
    let view = ViewState { mode: ZoomMode::Factor(2.0), page: 1, ..ViewState::default() };
    let scene = scene_for_view(&snapshot, canvas_paint(&snapshot, &in_column(&snapshot), None, semio_ui_locale::Locale::En).layers, &view, viewport, Vec::new());
    assert_eq!((scene.zoom, scene.camera_x, scene.camera_y), (2.0, 300.0, page_top(&in_column(&snapshot), 1) + 200.0));
    assert!(scene.framing.is_none());
    let fit = scene_for_view(&snapshot, canvas_paint(&snapshot, &in_column(&snapshot), None, semio_ui_locale::Locale::En).layers, &ViewState { mode: ZoomMode::FitPage, page: 1, revision: 4, ..ViewState::default() }, viewport, Vec::new()).framing.unwrap();
    assert_eq!((fit.revision, fit.bounds[2], fit.bounds[3] - fit.bounds[1]), (4, 600.0, 400.0));
    let width = scene_for_view(&snapshot, canvas_paint(&snapshot, &in_column(&snapshot), None, semio_ui_locale::Locale::En).layers, &ViewState { mode: ZoomMode::FitWidth, ..ViewState::default() }, viewport, Vec::new()).framing.unwrap();
    assert_eq!(width.bounds[3], width.bounds[1]);
    assert!(page_top(&in_column(&snapshot), 1) > 300.0);
    let paint = canvas_paint(&snapshot, &in_column(&snapshot), None, semio_ui_locale::Locale::En);
    let mut expected: Vec<Value> = serde_json::from_str(&paint.layers_json()).unwrap();
    let overlay = vec![json!({"id": "overlay-ä", "x": -0.5, "opacity": 0.125})];
    expected.insert(0, page_window_layer(&snapshot, &view));
    expected.extend(overlay.clone());
    let scene = scene_for_view(&snapshot, paint.layers, &view, viewport, overlay);
    assert_eq!(scene.layers_json, serde_json::to_string(&expected).unwrap());
}

#[test]
fn search_finds_every_hit_and_matches_the_oracle_fixture() {
    let (fixture, snapshot) = navigation_fixture();
    for case in fixture["search"].as_array().unwrap() {
        let mut progress = Vec::new();
        let outcome = search(&snapshot, case["query"].as_str().unwrap(), case["match_case"].as_bool().unwrap(), &mut SearchControl { cancelled: &|| false, progress: &mut |done, total| progress.push((done, total)) });
        let hits: Vec<Value> = outcome.hits.iter().map(|hit| json!([hit.page, hit.offset])).collect();
        assert_eq!(Value::Array(hits), case["hits"], "{case}");
        assert!(outcome.completed);
        assert_eq!(progress.last(), Some(&(3, 3)));
    }
}

#[test]
fn search_cancellation_stops_before_the_next_page_and_keeps_the_hits_so_far() {
    let (_, snapshot) = navigation_fixture();
    let scanned = std::cell::Cell::new(0);
    let outcome = search(&snapshot, "o", false, &mut SearchControl { cancelled: &|| scanned.get() >= 1, progress: &mut |done, _| scanned.set(done) });
    assert!(!outcome.completed);
    assert!(!outcome.hits.is_empty() && outcome.hits.iter().all(|hit| hit.page == 0));
}

#[test]
fn hit_navigation_wraps_and_highlights_layer_per_hit() {
    let (fixture, snapshot) = navigation_fixture();
    for step in fixture["steps"].as_array().unwrap() {
        assert_eq!(step_hit(step[0].as_u64().unwrap() as usize, step[1].as_u64().map(|at| at as usize), step[2].as_bool().unwrap()), step[3].as_u64().map(|at| at as usize));
    }
    let outcome = search(&snapshot, "world", false, &mut SearchControl { cancelled: &|| false, progress: &mut |_, _| {} });
    let layers = hit_layers(&snapshot, &in_column(&snapshot), &outcome.hits, Some(1));
    assert_eq!(layers.len(), 2);
    assert_ne!(layers[0]["fill"]["color"], layers[1]["fill"]["color"]);
}

/// 🌳️ The rows of a strip whose tree holds exactly one tree section, `None` for any other shape: a tree renders only its sections, so rows placed directly under the tree root show as "No data".
fn strip_shape(root: &semio_ui_contract::BuiltNode) -> Option<usize> {
    let semio_ui_contract::Component::Tree(_) = &root.component else { return None };
    if root.children.len() != 1 { return None }
    let section = root.children.get(0)?;
    matches!(section.component, semio_ui_contract::Component::TreeSection(_)).then(|| section.children.len())
}

#[test]
fn windowed_thumbnails_match_the_navigation_fixture_and_empty_search_completes() {
    let (fixture, snapshot) = navigation_fixture();
    let all = thumbnails(&snapshot, THUMBNAIL_EDGE);
    for start in 0..=snapshot.pages.len() {
        for end in start..=snapshot.pages.len() {
            let window = thumbnail_range(&snapshot, THUMBNAIL_EDGE, start..end);
            assert_eq!(window, all[start..end]);
            for thumbnail in window {
                let expected = &fixture["thumbnails"][thumbnail.page];
                assert_eq!((thumbnail.width, thumbnail.height), (expected[0].as_f64().unwrap(), expected[1].as_f64().unwrap()));
            }
        }
    }
    let mut cropped = snapshot.clone();
    cropped.pages[1].crop_box = Some([10.0, 20.0, 110.0, 220.0]);
    let expected: Vec<_> = in_column(&cropped).viewports().iter().copied().map(|viewport| {
        let [_, _, width, height] = viewport.clip_rect();
        let scale = THUMBNAIL_EDGE / width.max(height).max(1.0);
        ((width * scale).round().max(1.0), (height * scale).round().max(1.0))
    }).collect();
    for thumbnail in thumbnail_range(&cropped, THUMBNAIL_EDGE, 1..cropped.pages.len()) {
        assert_eq!((thumbnail.width, thumbnail.height), expected[thumbnail.page]);
    }
    assert!(thumbnail_range(&cropped, THUMBNAIL_EDGE, cropped.pages.len()..usize::MAX).is_empty());
    let mut progress = Vec::new();
    let result = search(&snapshot, "", false, &mut SearchControl { cancelled: &|| true, progress: &mut |done, total| progress.push((done, total)) });
    assert!(result.completed && result.hits.is_empty());
    assert_eq!(progress, vec![(snapshot.pages.len(), snapshot.pages.len())]);
    assert!(hit_layers(&snapshot, &in_column(&snapshot), &[], None).is_empty());
}

#[test]
fn thumbnails_publish_requested_page_windows_with_lazy_moves() {
    let (fixture, _) = navigation_fixture();
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    for case in fixture["thumbnailWindows"].as_array().unwrap() {
        let count = case["count"].as_u64().unwrap() as usize;
        let offset = case["offset"].as_u64().unwrap() as u32;
        let rows = case["rows"].as_u64().unwrap() as u32;
        let mut snapshot = PdfSnapshot::default();
        snapshot.pages = (0..count).map(|_| PdfPage::new(200.0, 300.0)).collect();
        let view = semio_plugin::ViewModel { tree_windows: vec![semio_plugin::TreeWindowRequest { body_key: THUMBNAILS_BODY_KEY.into(), node_key: "pdf-thumbnails-pages".into(), open: Some(true), offset, rows }], ..semio_plugin::ViewModel::new(Locale::En, semio_ui_locale::Terminology::Native) };
        let windows = semio_plugin::TreeWindows::for_body(&view, THUMBNAILS_BODY_KEY);
        let strip = render_thumbnail_strip(&snapshot, &windows, "s.stdio.pdf@1.7/*#editor", OBJECT_DOMAIN, Locale::En).expect("windowed strip");
        semio_plugin::artifact_app_laws::observe_and_retire_fixture_tree(semio_plugin::built_to_component_tree(strip), |strip| {
            let section = strip.children.get(0).expect("pages section");
            let semio_ui_contract::Component::TreeSection(props) = &section.component else { panic!("pages section") };
            let window = props.window.as_ref().expect("full page axis");
            assert_eq!((window.total as usize, window.offset), (count, offset));
            let expected: Vec<_> = case["pages"].as_array().unwrap().iter().map(|page| format!("pdf-thumbnail-{}", page.as_u64().unwrap())).collect();
            assert_eq!(section.children.iter().map(|row| row.key.as_str().to_string()).collect::<Vec<_>>(), expected);
            assert!(section.children.iter().all(|row| row.children.is_empty()), "a strip without pictures or a selection holds bare page rows");
            assert!(section.children.iter().all(|row| action_names(row).iter().any(|action| action == "go-to-page")));
        });
    }
}

#[test]
fn thumbnails_scale_each_page_and_reorder_through_move_page() {
    let (fixture, snapshot) = navigation_fixture();
    for (thumbnail, expected) in thumbnails(&snapshot, THUMBNAIL_EDGE).iter().zip(fixture["thumbnails"].as_array().unwrap()) {
        assert_eq!((thumbnail.width, thumbnail.height), (expected[0].as_f64().unwrap(), expected[1].as_f64().unwrap()));
        assert_eq!(thumbnail.target, format!("p{}:paper", thumbnail.page));
    }
    for case in fixture["reorder"].as_array().unwrap() {
        let expected = case[3].as_array().map(|pair| (pair[0].as_u64().unwrap() as usize, pair[1].as_u64().unwrap() as usize));
        assert_eq!(reorder_args(case[0].as_u64().unwrap() as usize, case[1].as_u64().unwrap() as usize, case[2].as_u64().unwrap() as usize), expected);
    }
    let _ui_arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    for locale in [Locale::En, Locale::De] {
        let strip = render_thumbnail_strip(&snapshot, &semio_plugin::TreeWindows::unhosted(), "s.stdio.pdf@1.7/*#editor", OBJECT_DOMAIN, locale).expect("thumbnail strip");
        assert_eq!(semio_plugin::artifact_app_laws::observe_and_retire_fixture_tree(semio_plugin::built_to_component_tree(strip), strip_shape), Some(snapshot.pages.len()), "one tree section holds one row per page");
    }
}

#[test]
fn zero_page_document_offers_insertion_and_only_document_inspector_actions() {
    let snapshot = PdfSnapshot::default();
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let controller = "s.stdio.pdf@1.7/*#editor";
    for locale in [Locale::En, Locale::De] {
        let view = render_view_controls(controller, &ViewState::default(), 0, 1.0, None, &["page", "text"], locale).unwrap();
        let mut bindings = std::collections::BTreeSet::new();
        semio_plugin::artifact_app_laws::observe_and_retire_fixture_tree(semio_plugin::built_to_component_tree(view), |node| bound_actions(node, &mut bindings));
        assert!(bindings.contains("set-placement"));
        assert!(!bindings.contains("go-to-page"));
        let mut bindings = std::collections::BTreeSet::new();
        visit_inspector(&snapshot, None, controller, locale, &mut |node| bound_actions(node, &mut bindings));
        assert!(bindings.contains("insert-page") && bindings.contains("set-info-field") && bindings.contains("merge-pick"));
        assert!(!bindings.contains("set-page-rotation") && !bindings.contains("create-annotation") && !bindings.contains("remove-page"));
    }
}

/// 🪟 The strip of a document without pages still renders: the shell requires every default-layout surface at boot, and a blank editor opens with no page.
#[test]
fn the_thumbnail_strip_of_a_document_without_pages_renders() {
    let snapshot = PdfSnapshot::default();
    assert!(snapshot.pages.is_empty());
    assert_eq!((empty_label(Locale::En), empty_label(Locale::De)), ("No pages", "Keine Seiten"));
    let _ui_arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    for locale in [Locale::En, Locale::De] {
        let strip = render_thumbnail_strip(&snapshot, &semio_plugin::TreeWindows::unhosted(), "s.stdio.pdf@1.7/*#editor", OBJECT_DOMAIN, locale).expect("an empty thumbnail strip");
        assert_eq!(semio_plugin::artifact_app_laws::observe_and_retire_fixture_tree(semio_plugin::built_to_component_tree(strip), strip_shape), Some(1), "one tree section holds the empty-state row");
    }
}

/// ⌨️ LAW: every page row of the strip is an activatable tree item named after its page, and the selected page alone holds the moves that stay inside the document, each named after that page; Enter selects a page and activates a move.
#[test]
fn the_selected_page_row_alone_offers_its_named_moves() {
    let (_, snapshot) = navigation_fixture();
    let count = snapshot.pages.len();
    assert!(count >= 3, "the fixture holds a first, a middle and a last page");
    let _ui_arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    for locale in [Locale::En, Locale::De] {
        for selected in 0..count {
            let strip = render_thumbnail_strip_marked(&snapshot, &semio_plugin::TreeWindows::unhosted(), "s.stdio.pdf@1.7/*#editor", OBJECT_DOMAIN, locale, &[format!("p{selected}:paper")], &mut |_| None, &|_| Vec::new()).expect("thumbnail strip");
            let rows = semio_plugin::artifact_app_laws::observe_and_retire_fixture_tree(semio_plugin::built_to_component_tree(strip), |strip| {
                strip.children.get(0).expect("one tree section").children.iter().map(|row| {
                    let semio_ui_contract::Component::TreeItem(props) = &row.component else { panic!("a page row is a tree item") };
                    let moves: Vec<(String, bool)> = row.children.iter().map(|child| {
                        let semio_ui_contract::Component::TreeItem(child_props) = &child.component else { panic!("a move row is a tree item") };
                        (child_props.label.0.as_str().to_string(), child_props.target.is_some())
                    }).collect();
                    (props.target.is_some(), props.draggable, moves)
                }).collect::<Vec<_>>()
            });
            assert_eq!(rows.len(), count);
            for (page, (has_target, draggable, moves)) in rows.into_iter().enumerate() {
                assert_eq!((has_target, draggable), (true, Some(true)), "page {page}: activatable and draggable");
                let expected: Vec<_> = [(page > 0).then(|| move_label(locale, page, false)), (page + 1 < count).then(|| move_label(locale, page, true))].into_iter().flatten().filter(|_| page == selected).map(|label| (label, true)).collect();
                assert_eq!(moves, expected, "page {page} with page {selected} selected");
            }
        }
    }
}

fn collect_headings(node: &semio_ui_contract::BuiltNode, headings: &mut Vec<(String, u16, String)>) {
    if let semio_ui_contract::Component::Text(text) = &node.component {
        if let Some(level) = text.heading_level {
            headings.push((node.key.as_str().to_string(), level, text.value.0.as_str().to_string()));
        }
    }
    node.children.iter().for_each(|child| collect_headings(child, headings));
}

/// 🔠️ LAW: the object kind is a real level-2 heading in both languages, every key-value group is a titled tree section, and no title is plain emphasized text.
#[test]
fn inspector_titles_are_headings_with_levels_and_never_emphasized_text() {
    let _ui_arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let snapshot = sample();
    let mut selections: Vec<Option<String>> = objects(&snapshot).into_iter().map(|object| Some(object.id)).collect();
    selections.push(None);
    let mut groups = 0;
    for locale in [Locale::En, Locale::De] {
        for selected in &selections {
            let mut headings = Vec::new();
            let mut titles = Vec::new();
            visit_inspector(&snapshot, selected.as_deref(), "s.stdio.pdf@1.7/*#editor", locale, &mut |node| {
                collect_headings(node, &mut headings);
                if let semio_ui_contract::Component::TreeSection(props) = &node.component {
                    titles.push((node.key.as_str().to_string(), props.label.as_ref().map(|label| label.0.as_str().to_string()).unwrap_or_default()));
                }
            });
            assert_eq!(headings.len(), 1, "the Object pane of {selected:?} has one heading");
            for (key, level, value) in &headings {
                assert!(!value.is_empty(), "{key}: a heading is named");
                assert_eq!((key.as_str(), *level), ("pdf-object-kind", 2), "heading level");
            }
            assert!(!titles.is_empty() && titles.iter().all(|(_, title)| !title.is_empty()), "every section of {selected:?} is titled: {titles:?}");
            groups += titles.iter().filter(|(key, _)| key.starts_with("pdf-entries-")).count();
        }
    }
    assert!(groups > 0, "at least one key-value group is a titled section");
}

fn node_count(node: &semio_ui_contract::BuiltNode) -> usize {
    1 + node.children.iter().map(node_count).sum::<usize>()
}

fn row_keys(node: &semio_ui_contract::BuiltNode, keys: &mut Vec<String>) {
    keys.push(node.key.as_str().to_string());
    node.children.iter().for_each(|child| row_keys(child, keys));
}

/// 🧮️ LAW: whatever the document holds and whatever the host asks for, one render of the Object pane stays inside the UI document's node budget, and the last dictionary entry is one window request away.
#[test]
fn the_object_pane_of_a_huge_document_stays_inside_the_node_budget() {
    use crate::standards::v1_7::subsets::base::schema::snapshot::{PdfDictEntry, PdfObject};
    const ENTRIES: usize = 500;
    let _ui_arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let mut snapshot = sample();
    snapshot.metadata = Some("x".repeat(20_000));
    for index in 0..ENTRIES {
        snapshot.info.extra.push(PdfDictEntry::new(&format!("Info{index}"), PdfObject::Name(format!("value{index}"))));
        snapshot.catalog_extra.push(PdfDictEntry::new(&format!("Catalog{index}"), PdfObject::Name(format!("value{index}"))));
    }
    let controller = "s.stdio.pdf@1.7/*#editor";
    for locale in [Locale::En, Locale::De] {
        for selected in [None, Some("p0:paper")] {
            let observe = |requests: Vec<semio_plugin::TreeWindowRequest>| {
                let node = hosted_inspector(&snapshot, selected, controller, locale, requests);
                semio_plugin::artifact_app_laws::observe_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node), |root| {
                    let mut keys = Vec::new();
                    row_keys(root, &mut keys);
                    (node_count(root), section_keys(root), keys)
                })
            };
            let (count, sections, keys) = observe(Vec::new());
            assert!(count <= semio_ui_contract::UI_DOCUMENT_NODES, "{locale:?} {selected:?}: {count} nodes");
            assert!(keys.iter().any(|key| key == "pdf-page-title"), "{keys:?}");
            println!("object pane {locale:?} {selected:?}: {count} nodes on first paint");
            let (count, ..) = observe(sections.iter().map(|section| window_request(section, true, 0, 128)).collect());
            assert!(count <= semio_ui_contract::UI_DOCUMENT_NODES, "{locale:?} {selected:?}: {count} nodes with every section open");
            println!("object pane {locale:?} {selected:?}: {count} nodes with every section open");
            for family in ["catalog", "info"] {
                let target = format!("pdf-entries-{family}");
                let requests = sections.iter().map(|section| if *section == target { window_request(section, true, ENTRIES as u32, 16) } else { window_request(section, true, 0, 0) }).collect();
                let (count, _, keys) = observe(requests);
                assert!(count <= semio_ui_contract::UI_DOCUMENT_NODES, "{locale:?} {family}: {count} nodes");
                let last = format!("pdf-entry-{family}-{}", ENTRIES - 1);
                assert!(keys.contains(&last), "{locale:?} {family}: {keys:?}");
            }
        }
    }
}

#[test]
fn view_intents_reduce_to_the_fixture_script() {
    let (fixture, snapshot) = navigation_fixture();
    let viewport = (fixture["viewport"][0].as_f64().unwrap(), fixture["viewport"][1].as_f64().unwrap());
    let mut view = ViewState::default();
    for step in fixture["script"].as_array().unwrap() {
        let hits = search(&snapshot, &view.query, view.match_case, &mut SearchControl { cancelled: &|| false, progress: &mut |_, _| {} }).hits;
        let intent = match step["intent"].as_str().unwrap() {
            "zoom-in" => ViewIntent::ZoomIn,
            "zoom-out" => ViewIntent::ZoomOut,
            "fit-page" => ViewIntent::FitPage,
            "fit-width" => ViewIntent::FitWidth,
            "actual-size" => ViewIntent::ActualSize,
            "go-to-page" => ViewIntent::GoToPage(step["arg"].as_u64().unwrap() as usize),
            "set-query" => ViewIntent::SetQuery(step["arg"].as_str().unwrap().into()),
            "toggle-match-case" => ViewIntent::ToggleMatchCase,
            "next-hit" => ViewIntent::NextHit,
            _ => ViewIntent::PreviousHit,
        };
        view = reduce_view(&snapshot, &view, &intent, viewport, &hits);
        let expect = &step["expect"];
        let mode = match view.mode { ZoomMode::Factor(factor) => { assert_eq!(Some(factor), expect["factor"].as_f64(), "{step}"); "factor" } ZoomMode::Automatic(_) => "automatic", ZoomMode::FitPage => "fit-page", ZoomMode::FitWidth => "fit-width", ZoomMode::ActualSize => "actual-size" };
        assert_eq!(mode, expect["mode"], "{step}");
        assert_eq!((view.page as u64, view.revision as u64, view.query.as_str(), view.match_case, view.active.map(|at| at as u64)), (expect["page"].as_u64().unwrap(), expect["revision"].as_u64().unwrap(), expect["query"].as_str().unwrap(), expect["match_case"].as_bool().unwrap(), expect["active"].as_u64()), "{step}");
    }
}

#[test]
fn view_actions_are_page_actions_that_carry_their_arguments() {
    for id in VIEW_ACTION_IDS {
        assert!(is_page_action(id), "{id}");
        assert_eq!(static_action(id), id);
    }
    let query = edit_from_action("set-query", Some(&args(vec![("text", semio_framework_value::DslValue::String("Hello".into()))]))).unwrap();
    assert_eq!(query.action, "set-query");
    assert_eq!(serde_json::from_str::<Value>(&query.payload).unwrap()["text"], "Hello");
    let page = edit_from_action("go-to-page", Some(&args(vec![("page", semio_framework_value::DslValue::String("2".into()))]))).unwrap();
    assert_eq!(serde_json::from_str::<Value>(&page.payload).unwrap()["page"], 2);
    assert_eq!(view_action_definitions().len(), VIEW_ACTION_IDS.len());
    assert!(matches!(view_intent("go-to-page", 2, &json!({})), Some(ViewIntent::GoToPage(2))));
}

fn typed_move(value: &str, locale: &str) -> Result<PdfPageEdit, Fault> {
    use semio_framework_value::DslValue;
    edit_from_action("move", Some(&args(vec![("page", DslValue::float(1.0)), ("object", DslValue::String("p0:o0".into())), ("field", DslValue::String("x".into())), ("value", DslValue::String(value.into())), ("y", DslValue::float(2.0)), ("locale", DslValue::String(locale.into()))])))
}

#[test]
fn german_decimal_commas_are_typed_and_shown_in_the_session_notation() {
    let x = |edit: Result<PdfPageEdit, Fault>| serde_json::from_str::<Value>(&edit.expect("edit").payload).unwrap()["x"].as_f64().unwrap();
    assert_eq!(x(typed_move("1,5", "de")), 1.5);
    assert_eq!(x(typed_move("1.5", "en")), 1.5);
    assert_eq!(x(typed_move("-0,25", "de")), -0.25);
    for (value, locale) in [("1,5", "en"), ("1.5", "de"), ("1,5,5", "de"), ("1.5.5", "en"), ("zwei", "de"), ("NaN", "en")] {
        let fault = typed_move(value, locale).expect_err(value);
        assert!(matches!(fault.code.as_str(), "stdio.pdf.number-invalid" | "stdio.pdf.argument-not-finite"), "{value} {locale}: {}", fault.code.as_str());
    }
    assert_eq!(format_pdf_number(1.5, Some(Locale::De)), "1,5");
    assert_eq!(format_pdf_number(1.5, Some(Locale::En)), "1.5");
    assert_eq!(format_pdf_number(1.5, None), "1.5");
    assert_eq!(format_pdf_number(612.0, Some(Locale::De)), "612");
    assert_eq!(parse_pdf_number("0,5", Some(Locale::De)), Some(0.5));
    assert_eq!(parse_pdf_number("0,5", None), None);
    assert_eq!(canonical_quad("0 0 612,5 792", Some(Locale::De)).unwrap(), "0 0 612.5 792");
    assert!(canonical_quad("0 0 612,5 792", Some(Locale::En)).is_err());
    let oracle: f64 = serde_json::from_str("612.5").unwrap();
    assert_eq!(parse_pdf_number("612,5", Some(Locale::De)), Some(oracle));
}

#[test]
fn a_german_session_shows_inspector_numbers_with_a_comma_in_a_text_field() {
    let _ui_arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let mut snapshot = sample();
    snapshot.pages[0].media_box = [0.0, 0.0, 612.5, 792.0];
    snapshot.pages[0].crop_box = Some([1.5, 2.5, 600.25, 780.0]);
    snapshot.pages[0].bleed_box = Some([0.5, 0.5, 611.5, 791.5]);
    snapshot.pages[0].trim_box = Some([3.5, 3.5, 609.0, 788.5]);
    snapshot.pages[0].art_box = Some([10.5, 10.5, 600.5, 780.5]);
    let shown = |locale| {
        let node = render_inspector(&snapshot, 0, Some("p0:paper"), &semio_plugin::TreeWindows::unhosted(), "s.stdio.pdf@1.7/*#editor", semio_plugin::UiPublicationRevision(1), locale).expect("inspector");
        semio_plugin::artifact_app_laws::observe_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node), |tree| {
            fn text(node: &semio_ui_contract::BuiltNode, out: &mut String) {
                out.push_str(&format!("{:?} {:?}\n", node.component, node.accessibility));
                node.children.iter().for_each(|child| text(child, out));
            }
            let mut out = String::new();
            text(tree, &mut out);
            out
        })
    };
    let (german, english) = (shown(Locale::De), shown(Locale::En));
    assert!(german.contains("0 0 612,5 792") && german.contains("Medienrahmen"), "{german}");
    assert!(english.contains("0 0 612.5 792") && english.contains("Media box"), "{english}");
    for (de, en) in [("1,5 2,5 600,25 780", "1.5 2.5 600.25 780"), ("0,5 0,5 611,5 791,5", "0.5 0.5 611.5 791.5"), ("3,5 3,5 609 788,5", "3.5 3.5 609 788.5"), ("10,5 10,5 600,5 780,5", "10.5 10.5 600.5 780.5")] {
        assert!(german.contains(de) && !german.contains(en), "{de}");
        assert!(english.contains(en) && !english.contains(de), "{en}");
    }
    assert!(!german.contains("blurDecimalQuad"), "{german}");
    assert_eq!(canonical_quad("1,5 2,5 600,25 780", Some(Locale::De)).unwrap(), "1.5 2.5 600.25 780");
}

#[test]
fn fault_notices_cover_every_raised_code_in_both_languages() {
    let notices = pdf_fault_notices();
    let declared = notices.iter().map(|(code, _)| *code).collect::<std::collections::BTreeSet<_>>();
    assert_eq!(declared.len(), notices.len());
    assert!(declared.contains("stdio.snapshot-edit.unsupported-path"));
    for kind in PdfFault::ALL {
        assert!(declared.contains(kind.code()), "no notice for {}", kind.code());
    }
    for (code, label) in notices {
        let (en, de) = (label.resolve(semio_ui_locale::Terminology::Native, Locale::En), label.resolve(semio_ui_locale::Terminology::Native, Locale::De));
        assert!(!en.trim().is_empty() && !de.trim().is_empty() && en != de, "{code}");
        assert_eq!(en.matches('{').count(), de.matches('{').count(), "{code} placeholders");
    }
    for code in SaveCause::CODES { assert!(PdfFault::ALL.iter().any(|kind| kind.code() == code), "a declined Save carries {code}, which has no notice"); }
    assert_eq!(SaveCause::CODES.iter().collect::<std::collections::BTreeSet<_>>().len(), SaveCause::CODES.len());
    assert_eq!(cancelled("pages"), PdfFault::PagesCancelled);
    assert_eq!(refuse(PdfFault::ArgumentMissing, "x").code.as_str(), "stdio.pdf.argument-missing");
}

#[test]
fn layouts_leave_titles_to_the_localized_window_labels_and_the_canvas_has_a_name() {
    fn titles(node: &semio_plugin::WindowLayoutNode, found: &mut Vec<Option<String>>) {
        match node {
            semio_plugin::WindowLayoutNode::Window { title, .. } => found.push(title.clone()),
            semio_plugin::WindowLayoutNode::Stack { children, .. } | semio_plugin::WindowLayoutNode::Split { children, .. } => children.iter().for_each(|child| titles(child, found)),
        }
    }
    let mut found = Vec::new();
    titles(&document_layout(WINDOW_KIND_ID).root, &mut found);
    assert_eq!(found.len(), 11);
    let tablet = tablet_layout(WINDOW_KIND_ID);
    titles(&tablet.layout.root, &mut found);
    assert_eq!((tablet.id.as_str(), found.len()), ("pdf-tablet", 22));
    assert!(matches!(&tablet.layout.root, semio_plugin::WindowLayoutNode::Split { children, .. } if children.len() == 2), "one side pane beside the page");
    assert!(found.iter().all(Option::is_none), "{found:?}");
    for locale in Locale::ALL {
        let labels = pdf_editor_labels(locale);
        assert_eq!(labels.locale(), locale);
        assert!(!labels.canvas_name.as_str().is_empty() && !labels.canvas_description.as_str().is_empty());
        assert!(labels.unknown_body.fill(&[("body", "zz")]).to_string().contains("zz"));
    }
    assert_eq!(pdf_editor_labels(Locale::En).canvas_name.as_str(), "Page canvas");
    assert_eq!(pdf_editor_labels(Locale::De).canvas_name.as_str(), "Seitenfläche");
    assert_eq!(pdf_editor_labels(Locale::De).untitled.as_str(), "Ohne Titel");
    let surface = render_window(&sample(), Locale::De).expect("canvas");
    assert_eq!(surface.accessibility.label.as_ref().map(|label| label.0.as_str()), Some("Seitenfläche"));
}

fn insert_text_args(page: f64, locale: Option<&str>) -> semio_framework_value::DslValue {
    use semio_framework_value::DslValue;
    let mut entries = vec![("page", DslValue::float(page)), ("y", DslValue::float(8.0)), ("text", DslValue::String("Added".into())), ("height", DslValue::float(14.0))];
    match locale {
        Some(locale) => entries.extend([("field", DslValue::String("x".into())), ("value", DslValue::String(if locale == "de" { "4,5" } else { "4.5" }.into())), ("locale", DslValue::String(locale.into()))]),
        None => entries.push(("x", DslValue::float(4.5))),
    }
    args(entries)
}

fn range_notice(fault: &Fault, locale: Locale) -> String {
    let notices = pdf_fault_notices();
    let (_, label) = notices.iter().find(|(code, _)| *code == fault.code.as_str()).expect("a notice for the fault code");
    label.resolve(semio_ui_locale::Terminology::Native, locale).replace("{page}", fault.param("page").expect("page param")).replace("{last}", fault.param("last").expect("last param"))
}

#[test]
fn insert_text_on_page_one_of_a_one_page_document_succeeds_in_every_language() {
    for locale in [None, Some("en"), Some("de")] {
        let mut snapshot = sample();
        let before = snapshot.pages[0].text();
        apply(&mut snapshot, edit_from_action("insert-text", Some(&insert_text_args(1.0, locale))).expect("page 1 is one-based"));
        assert!(snapshot.pages[0].text().contains("Added") && !before.contains("Added"), "{locale:?}");
        let added = objects(&snapshot).into_iter().find(|object| object.kind == ObjectKind::Text && object.text == "Added").expect("the inserted text is a page object");
        assert!((added.x - 4.5).abs() < 1e-9, "{locale:?}");
        assert!(canvas_layers(&snapshot, &in_column(&snapshot), None, semio_ui_locale::Locale::En).contains(&added.id), "the canvas scene shows the inserted text right after the edit");
    }
}

#[test]
fn page_numbers_outside_the_document_are_refused_with_the_localized_valid_range() {
    for (page, locale, expected) in [
        (0.0, Locale::En, "Page 0 does not exist. Enter a page number from 1 to 1."),
        (2.0, Locale::En, "Page 2 does not exist. Enter a page number from 1 to 1."),
        (0.0, Locale::De, "Seite 0 existiert nicht. Geben Sie eine Seitenzahl von 1 bis 1 ein."),
        (2.0, Locale::De, "Seite 2 existiert nicht. Geben Sie eine Seitenzahl von 1 bis 1 ein."),
    ] {
        let snapshot = sample();
        let tag = if locale == Locale::De { "de" } else { "en" };
        let edit = edit_from_action("insert-text", Some(&insert_text_args(page, Some(tag)))).expect("the number parses; the range is the document's");
        let fault = apply_payload(&snapshot, &edit.action, &edit.payload).expect_err("outside 1..=1");
        assert_eq!(fault.code.as_str(), "stdio.pdf.page-number-out-of-range");
        assert_eq!(range_notice(&fault, locale), expected);
        assert!(emit_page_edit(&snapshot, &edit.action, &edit.payload).is_err());
    }
}

#[test]
fn stale_remove_page_cannot_remove_the_last_page() {
    let removal = || edit_from_action("remove-page", Some(&args(vec![("page", semio_framework_value::DslValue::float(1.0))]))).unwrap();
    let mut snapshot = sample();
    snapshot.pages.push(PdfPage::new(60.0, 80.0));
    apply(&mut snapshot, removal());
    assert_eq!(snapshot.pages.len(), 1);
    assert_eq!(snapshot.pages[0].width(), 60.0);
    let before = snapshot.clone();
    let stale = removal();
    assert!(apply_payload(&snapshot, &stale.action, &stale.payload).is_err());
    assert!(emit_page_edit(&snapshot, &stale.action, &stale.payload).is_err());
    assert!(batch_pages(&snapshot, "delete", &[0]).is_err());
    assert_eq!(snapshot, before);
}

#[test]
fn page_number_conversion_is_one_based_and_total_over_every_page_action() {
    assert_eq!((page_index(3, 1), page_index(3, 3), page_index(3, 4), page_index(3, 0)), (Ok(0), Ok(2), Err(PageNumberRange { number: 4, last: 3 }), Err(PageNumberRange { number: 0, last: 3 })));
    assert_eq!(page_number(0), 1);
    let mut snapshot = sample();
    apply(&mut snapshot, edit_from_action("insert-page", Some(&args(vec![("page", semio_framework_value::DslValue::float(2.0)), ("width", semio_framework_value::DslValue::float(50.0)), ("height", semio_framework_value::DslValue::float(60.0))]))).unwrap());
    assert_eq!(snapshot.pages.len(), 2);
    let beyond = edit_from_action("insert-page", Some(&args(vec![("page", semio_framework_value::DslValue::float(4.0)), ("width", semio_framework_value::DslValue::float(50.0)), ("height", semio_framework_value::DslValue::float(60.0))]))).unwrap();
    assert_eq!(apply_payload(&snapshot, &beyond.action, &beyond.payload).expect_err("only 1..=3 slots").param("last"), Some("3"));
    let moved = edit_from_action("move-page", Some(&args(vec![("page", semio_framework_value::DslValue::float(1.0)), ("x", semio_framework_value::DslValue::float(3.0))]))).unwrap();
    assert_eq!(apply_payload(&snapshot, &moved.action, &moved.payload).expect_err("target 3 of 2").code.as_str(), "stdio.pdf.page-number-out-of-range");
}

/// 🛡️ LAW: a catalog or trailer entry the typed document model owns (`/Pages`, `/Root`, `/Size`, ...) is refused instead of overwritten, and removing a named destination or embedded file that does not exist is refused instead of silently doing nothing.
#[test]
fn structural_entries_and_missing_removals_are_refused() {
    let snapshot = sample();
    let text = |value: &str| semio_framework_value::DslValue::String(value.into());
    for (action, key) in [("set-catalog-entry", "Pages"), ("set-catalog-entry", "Type"), ("set-trailer-entry", "Root"), ("set-trailer-entry", "Size"), ("set-trailer-entry", "Info"), ("set-trailer-entry", "ID")] {
        let edit = edit_from_action(action, Some(&args(vec![("object", text(key)), ("text", text("Foo"))]))).unwrap();
        assert!(apply_payload(&snapshot, &edit.action, &edit.payload).is_err(), "{action} {key} must be refused");
    }
    for (family, key) in [("catalog", "Pages"), ("trailer", "Root")] {
        let edit = edit_from_action("set-entry", Some(&args(vec![("object", text(family)), ("extra", text(key)), ("text", text("Foo"))]))).unwrap();
        assert!(apply_payload(&snapshot, &edit.action, &edit.payload).is_err(), "set-entry {family} {key} must be refused");
    }
    for action in ["remove-named-destination", "remove-embedded-file"] {
        let edit = edit_from_action(action, Some(&args(vec![("object", text("does-not-exist"))]))).unwrap();
        assert!(apply_payload(&snapshot, &edit.action, &edit.payload).is_err(), "{action} of an unknown name must be refused");
    }
    let edit = edit_from_action("set-catalog-entry", Some(&args(vec![("object", text("Marker")), ("text", text("Yes"))]))).unwrap();
    assert!(apply_payload(&snapshot, &edit.action, &edit.payload).is_ok());
}

/// 🛡️ LAW: an open action of kind `page` needs its page, text-only viewer preferences need no `x`, and the clear-capable document verbs refuse an omitted `text` instead of deleting the entry.
#[test]
fn omitted_arguments_are_refused_instead_of_clearing() {
    let snapshot = sample();
    let text = |value: &str| semio_framework_value::DslValue::String(value.into());
    for action in ["set-language", "set-page-layout", "set-page-mode", "set-metadata"] {
        assert!(edit_from_action(action, Some(&args(vec![]))).is_err(), "{action} without text must be refused");
        let cleared = edit_from_action(action, Some(&args(vec![("text", text(""))]))).expect("an explicit empty text clears");
        assert!(apply_payload(&snapshot, &cleared.action, &cleared.payload).is_ok());
    }
    assert!(edit_from_action("set-open-action", Some(&args(vec![("object", text("page"))]))).is_err());
    let direction = edit_from_action("set-viewer-preferences", Some(&args(vec![("object", text("direction")), ("text", text("R2L"))]))).expect("text-only key without x");
    assert!(apply_payload(&snapshot, &direction.action, &direction.payload).is_ok());
    assert!(edit_from_action("set-viewer-preferences", Some(&args(vec![("object", text("direction"))]))).is_err());
    assert!(edit_from_action("set-viewer-preferences", Some(&args(vec![("object", text("direction")), ("text", text(""))]))).is_ok());
    assert!(edit_from_action("set-viewer-preferences", Some(&args(vec![("object", text("fitWindow"))]))).is_err());
    let numeric = args(vec![("object", text("fitWindow")), ("x", semio_framework_value::DslValue::int(1))]);
    let fitted = edit_from_action("set-viewer-preferences", Some(&numeric)).expect("numeric key without text");
    let mutations = apply_payload(&snapshot, &fitted.action, &fitted.payload).unwrap();
    assert!(matches!(mutations.as_slice(), [PdfMutation::SetViewerPreferences(SetViewerPreferences { preferences: Some(value) })] if value.fit_window));
    let command = edit_command_definitions().into_iter().find(|command| command.id == "set-viewer-preferences").unwrap();
    assert_eq!(command.args.iter().filter(|arg| arg.required).map(|arg| arg.id.as_str()).collect::<Vec<_>>(), ["object"]);
}

/// 🪪 LAW: the two document-id inputs each carry the other id, and the page label prefix input carries the governing label style, so committing one input never drops its sibling.
#[test]
fn document_inputs_carry_their_sibling_values() {
    use crate::standards::v1_7::subsets::base::schema::snapshot::{PdfPageLabelRange, PdfPageLabelStyle};
    let mut snapshot = sample();
    snapshot.document_id = Some([b"first".to_vec(), b"second".to_vec()]);
    snapshot.page_labels = vec![PdfPageLabelRange { start_index: 0, style: Some(PdfPageLabelStyle::RomanLower), prefix: Some("P-".into()), start: 1 }];
    let fields = inspector::page_fields(&snapshot, 0);
    let field = |id: &str| fields.iter().find(|field| field.id == id).unwrap_or_else(|| panic!("field {id}"));
    assert_eq!((field("pdf-doc-id-permanent").value.as_str(), field("pdf-doc-id-permanent").text.as_deref()), ("first", Some("second")));
    assert_eq!((field("pdf-doc-id-changing").value.as_str(), field("pdf-doc-id-changing").text.as_deref()), ("second", Some("first")));
    assert_eq!((field("pdf-page-label-prefix").value.as_str(), field("pdf-page-label-prefix").text.as_deref()), ("P-", Some("romanLower")));
}

#[test]
fn page_requests_of_an_unchanged_canvas_reuse_the_prepared_pages_and_any_changed_input_replaces_them() {
    let doc = sample();
    let view = ViewState::default();
    let viewport = (1024.0, 768.0);
    let requests = semio_plugin::WindowResourceRequests { window_id: "window", body_key: BODY_KEY, requests: &[] };
    let render = |doc: &PdfSnapshot, selected: &[String], locale: Locale| format!("{:?}", render_view_retaining(0, doc, selected, &view, viewport, Vec::new(), locale, &requests).unwrap());
    let reference = |doc: &PdfSnapshot, selected: &[String], locale: Locale| {
        let paint = canvas_paint(doc, &in_column(doc), selected.iter().map(String::as_str), locale);
        let description = paint.description(locale);
        format!("{:?}", semio_plugin::scene_surface_with_resources(BODY_KEY, semio_ui_contract::SurfaceKind::Canvas2d, &scene_for_view(doc, paint.layers, &view, viewport, Vec::new()), pdf_editor_labels(locale).canvas_name.as_str(), Some(description.as_str()), &requests).unwrap())
    };
    let first = render(&doc, &[], Locale::En);
    assert_eq!(first, reference(&doc, &[], Locale::En));
    let retained = paged_canvas_identity().unwrap();
    assert_eq!(render(&doc, &[], Locale::En), first);
    assert_eq!(paged_canvas_identity(), Some(retained));
    let selected = vec!["p0:paper".to_string()];
    assert_eq!(render(&doc, &selected, Locale::En), reference(&doc, &selected, Locale::En));
    let after_selection = paged_canvas_identity().unwrap();
    assert_ne!(after_selection, retained);
    assert_eq!(render(&doc, &selected, Locale::De), reference(&doc, &selected, Locale::De));
    let after_locale = paged_canvas_identity().unwrap();
    assert_ne!(after_locale, after_selection);
    let mut edited = doc.clone();
    edited.pages.push(PdfPage::new(100.0, 100.0));
    assert_eq!(render(&edited, &selected, Locale::De), reference(&edited, &selected, Locale::De));
    assert_ne!(paged_canvas_identity().unwrap(), after_locale);
    let other_window = semio_plugin::WindowResourceRequests { window_id: "other", body_key: BODY_KEY, requests: &[] };
    let before_window = paged_canvas_identity().unwrap();
    render_view_retaining(0, &edited, &selected, &view, viewport, Vec::new(), Locale::De, &other_window).unwrap();
    assert_ne!(paged_canvas_identity().unwrap(), before_window);
    render_view_retaining(usize::MAX, &edited, &selected, &view, viewport, Vec::new(), Locale::De, &requests).unwrap();
    assert_eq!(paged_canvas_identity(), None);
}

fn view_controls_fixture() -> Value {
    serde_json::from_str(semio_framework_test_fixtures::fixture_text!("../../🧪️view-controls.json")).unwrap()
}

fn work_document(fixture: &Value) -> PdfSnapshot {
    let mut snapshot = PdfSnapshot::default();
    for _ in 0..fixture["work"]["pages"].as_u64().unwrap() {
        let mut page = PdfPage::new(200.0, 300.0);
        page.content.push(PdfOp::BeginText);
        page.content.push(PdfOp::SetFont { name: "F1".into(), size: 12.0 });
        page.content.push(PdfOp::SetTextMatrix { matrix: [1.0, 0.0, 0.0, 1.0, 15.0, 250.0] });
        page.content.push(PdfOp::ShowText { text: PdfTextString::text(fixture["work"]["text"].as_str().unwrap()) });
        page.content.push(PdfOp::EndText);
        snapshot.pages.push(page);
    }
    snapshot
}

fn collect_names(node: &semio_ui_contract::BuiltNode, names: &mut std::collections::BTreeMap<String, String>) {
    if let Some(label) = node.accessibility.label.as_ref() {
        names.insert(node.key.as_str().to_string(), label.0.as_str().to_string());
    }
    node.children.iter().for_each(|child| collect_names(child, names));
}

fn collect_layouts(node: &semio_ui_contract::BuiltNode, found: &mut std::collections::BTreeMap<String, (semio_ui_contract::LayoutSpec, String)>) {
    let title = match &node.component {
        semio_ui_contract::Component::Container(props) => props.label.as_ref().map_or_else(String::new, |label| label.0.as_str().to_string()),
        _ => String::new(),
    };
    found.insert(node.key.as_str().to_string(), (node.layout.clone(), title));
    node.children.iter().for_each(|child| collect_layouts(child, found));
}

/// 📐️ A short pane scrolls, every control row wraps, the page number is a few digits wide and text fields carry a visible label.
#[test]
fn the_view_controls_wrap_scroll_and_label_their_fields() {
    use semio_ui_contract::{LayoutSpec, ScrollAxes, Sizing, SpaceToken};
    let fixture = view_controls_fixture();
    let _ui_arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    for (locale, code) in [(Locale::En, "en"), (Locale::De, "de")] {
        let node = render_view_controls("s.stdio.pdf@1.7/*#editor", &ViewState::default(), 3, 1.0, None, &PLACEMENT_KINDS, locale).expect("view controls");
        assert!(matches!(&node.layout, LayoutSpec::Scroll(scroll) if scroll.axes == ScrollAxes::Vertical), "{:?}", node.layout);
        let mut found = std::collections::BTreeMap::new();
        collect_layouts(&node, &mut found);
        semio_plugin::artifact_app_laws::observe_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node), |_| {});
        for id in fixture["layout"]["wrapped"].as_array().unwrap() {
            let layout = found.get(id.as_str().unwrap()).map(|(layout, _)| layout);
            assert!(matches!(layout, Some(LayoutSpec::Stack(stack)) if stack.wrap), "{id}: {layout:?}");
        }
        for id in fixture["layout"]["narrow"].as_array().unwrap() {
            let layout = found.get(id.as_str().unwrap()).map(|(layout, _)| layout);
            assert!(matches!(layout, Some(LayoutSpec::Leaf(leaf)) if leaf.width == Sizing::Fixed(SpaceToken::Xxl)), "{id}: {layout:?}");
        }
        for (id, label) in fixture["layout"]["labelled"][code].as_object().unwrap() {
            assert_eq!(found.get(id).map(|(_, title)| title.as_str()), label.as_str(), "{code} {id}");
        }
    }
}

#[test]
fn every_view_control_is_named_in_both_languages_under_a_stable_id() {
    let fixture = view_controls_fixture();
    let _ui_arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    for (locale, code) in [(Locale::En, "en"), (Locale::De, "de")] {
        let node = render_view_controls("s.stdio.pdf@1.7/*#editor", &ViewState::default(), 3, 1.0, None, &PLACEMENT_KINDS, locale).expect("view controls");
        let mut names = std::collections::BTreeMap::new();
        semio_plugin::artifact_app_laws::observe_and_retire_fixture_tree(semio_plugin::built_to_component_tree(node), |node| collect_names(node, &mut names));
        for (id, name) in fixture["controls"][code].as_object().unwrap() {
            assert_eq!(names.get(id).map(String::as_str), name.as_str(), "{code} {id}");
        }
    }
    for case in fixture["status"].as_array().unwrap() {
        let number = |key: &str| case[key].as_u64().unwrap() as usize;
        let search = SearchProgress { hits: number("hits"), scanned: number("scanned"), total: number("total") };
        let active = case["active"].as_u64().map(|at| at as usize);
        assert_eq!(match_status(Some(search), active, Locale::En), case["en"].as_str().unwrap());
        assert_eq!(match_status(Some(search), active, Locale::De), case["de"].as_str().unwrap());
    }
}

#[test]
fn text_selection_controls_keep_their_payload_when_find_edits_are_unavailable() {
    fn control<'a>(node: &'a semio_ui_contract::BuiltNode, id: &str) -> Option<&'a semio_ui_contract::BuiltNode> {
        if node.key.as_str() == id { return Some(node); }
        node.children.iter().find_map(|child| control(child, id))
    }
    let fixture = view_controls_fixture();
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let controller = "s.stdio.pdf@1.7/*#editor";
    let view = ViewState { placement: TEXT_TOOL.into(), ..ViewState::default() };
    for (locale, code) in [(Locale::En, "en"), (Locale::De, "de")] {
        for edits in [true, false] {
            let mode = if edits { FindEditing::Unavailable } else { FindEditing::Hidden };
            let tree = render_view_controls_of(mode, controller, &view, 3, 1.0, None, &PLACEMENT_KINDS, 0, locale).unwrap();
            semio_plugin::artifact_app_laws::observe_and_retire_fixture_tree(semio_plugin::built_to_component_tree(tree), |root| {
                for case in fixture["textSelection"].as_array().unwrap() {
                    let id = case["id"].as_str().unwrap();
                    let found = control(root, id);
                    if !edits && case["editorOnly"] == true {
                        assert!(found.is_none(), "{code} {id}");
                        continue;
                    }
                    let node = found.unwrap_or_else(|| panic!("{code} {id}"));
                    assert_eq!(node.accessibility.label.as_ref().map(|label| label.0.as_str()), case[code].as_str());
                    let binding = node.bindings.iter().find(|binding| binding.trigger == ui::Trigger::Activate).unwrap();
                    assert_eq!(binding.action.scope.as_str(), controller);
                    assert_eq!(binding.action.name.as_str(), "text-selection");
                    assert_eq!(serde_json::to_value(binding.args.as_ref().unwrap()).unwrap(), json!({ "text": case["text"] }));
                }
            });
        }
    }
}

#[test]
fn the_search_runs_once_per_revision_and_query_in_chunks_and_a_newer_query_drops_the_older_scan() {
    let fixture = view_controls_fixture();
    let snapshot = work_document(&fixture);
    let (query, newer) = (fixture["work"]["query"].as_str().unwrap(), fixture["work"]["newerQuery"].as_str().unwrap());
    let before = index_work();
    let spent = || {
        let work = index_work();
        (work.pages_placed - before.pages_placed, work.pages_scanned - before.pages_scanned)
    };
    let source = |tail, instance, document| {
        let mut revision = [9; 32];
        revision[31] = tail;
        Some(DocumentIndexSource { instance, document, revision })
    };
    let first = source(1, 5, "index-test");
    for expected in fixture["work"]["chunks"].as_array().unwrap() {
        let progress = with_document_index(&snapshot, &in_column(&snapshot), first, "", |index| index.advance(&snapshot, query, false, SEARCH_CHUNK_PAGES));
        let expected = expected.as_u64().unwrap();
        assert_eq!((progress.scanned as u64, progress.hits as u64), (expected, expected));
        assert_eq!(spent(), (expected, expected));
    }
    for _ in 0..3 {
        with_document_index(&snapshot, &in_column(&snapshot), first, "", |index| {
            let hits = index.results(&snapshot, query, false).1.to_vec();
            assert_eq!(hits.len(), snapshot.pages.len());
            assert!(hits.iter().enumerate().all(|(page, hit)| hit.page == page && fixture["work"]["text"].as_str().unwrap().match_indices(query).any(|(at, _)| at == hit.offset)));
            assert_eq!(indexed_hit_layers(index, &snapshot, &hits, Some(0)).len(), hits.len());
        });
    }
    assert_eq!(spent(), (100, 100), "rendering again neither places nor scans a page");
    with_document_index(&snapshot, &in_column(&snapshot), first, "", |index| index.advance(&snapshot, query, true, SEARCH_CHUNK_PAGES));
    let restarted = with_document_index(&snapshot, &in_column(&snapshot), first, "", |index| index.advance(&snapshot, newer, false, SEARCH_CHUNK_PAGES));
    assert_eq!(restarted.scanned, SEARCH_CHUNK_PAGES);
    assert_eq!(spent(), (100, 100 + 2 * SEARCH_CHUNK_PAGES as u64), "a newer query drops the older scan and reuses every placed page");
    with_document_index(&snapshot, &in_column(&snapshot), source(2, 5, "index-test"), "", |index| index.advance(&snapshot, newer, false, SEARCH_CHUNK_PAGES));
    assert_eq!(spent().0, 100 + SEARCH_CHUNK_PAGES as u64, "another revision places its own pages");
    with_document_index(&snapshot, &in_column(&snapshot), source(2, 5, "other-document"), "", |index| index.advance(&snapshot, newer, false, SEARCH_CHUNK_PAGES));
    with_document_index(&snapshot, &in_column(&snapshot), source(2, 6, "other-document"), "", |index| index.advance(&snapshot, newer, false, SEARCH_CHUNK_PAGES));
    assert_eq!(spent().0, 100 + 3 * SEARCH_CHUNK_PAGES as u64);
    with_document_index(&snapshot, &in_column(&snapshot), None, "", |index| index.advance(&snapshot, newer, false, 1));
    let preserved = with_document_index(&snapshot, &in_column(&snapshot), source(2, 6, "other-document"), "", |index| index.advance(&snapshot, newer, false, 0));
    assert_eq!(preserved.scanned, SEARCH_CHUNK_PAGES);
}

#[test]
fn a_view_change_over_an_unchanged_document_paints_it_no_second_time() {
    let doc = sample();
    let requests = semio_plugin::WindowResourceRequests { window_id: "window", body_key: BODY_KEY, requests: &[] };
    let before = paged_canvas_paints();
    for view in [ViewState::default(), ViewState { mode: ZoomMode::Factor(2.0), ..ViewState::default() }, ViewState { query: "a".into(), ..ViewState::default() }] {
        render_view_retaining(0, &doc, &[], &view, (1024.0, 768.0), Vec::new(), Locale::En, &requests).unwrap();
    }
    assert_eq!(paged_canvas_paints() - before, 1);
}

#[test]
fn only_a_step_along_the_document_leaves_its_lists_unchanged() {
    let (_, snapshot) = navigation_fixture();
    let view = ViewState { page: 1, ..ViewState::default() };
    let step = |intent: ViewIntent| only_navigates(&view, &reduce_view(&snapshot, &view, &intent, (832.0, 632.0), &[]));
    for intent in [ViewIntent::NextPage, ViewIntent::PreviousPage, ViewIntent::GoToPage(0), ViewIntent::ZoomIn, ViewIntent::FitPage] {
        assert!(step(intent.clone()), "{intent:?}");
    }
    for intent in [ViewIntent::SetQuery("a".into()), ViewIntent::ToggleSpread] {
        assert!(!step(intent.clone()), "{intent:?}");
    }
}

#[test]
fn find_layer_change_clears_the_previous_active_result() {
    use crate::standards::v1_7::subsets::base::schema::snapshot::PdfOptionalContent;
    let (_, mut snapshot) = navigation_fixture();
    snapshot.optional_content = Some(PdfOptionalContent {
        groups: vec![PdfOptionalContentGroup { id: "group".into(), name: "Layer".into(), intent: Vec::new(), usage: Vec::new() }],
        ..Default::default()
    });
    let view = ViewState { query: "needle".into(), replacement: "next".into(), active: Some(2), match_case: true, ..ViewState::default() };
    let toggled = reduce_view(&snapshot, &view, &ViewIntent::ToggleLayer("group".into()), (832., 632.), &[]);
    assert_eq!(toggled.layers, "group");
    assert!(!only_navigates(&view, &toggled));
    assert_eq!(toggled.query, "needle");
    assert_eq!(toggled.replacement, "next");
    assert!(toggled.match_case);
    assert_eq!(toggled.active, None);
    let unknown = reduce_view(&snapshot, &view, &ViewIntent::ToggleLayer("gone".into()), (832., 632.), &[]);
    assert_eq!(unknown.layers, view.layers);
    assert_eq!(unknown.active, view.active);
}

#[test]
fn page_steps_stop_at_the_first_and_last_page() {
    let (_, snapshot) = navigation_fixture();
    let step = |page: usize, intent: ViewIntent| reduce_view(&snapshot, &ViewState { page, ..ViewState::default() }, &intent, (832.0, 632.0), &[]).page;
    assert_eq!((step(0, ViewIntent::PreviousPage), step(0, ViewIntent::NextPage), step(2, ViewIntent::NextPage), step(2, ViewIntent::PreviousPage)), (0, 1, 2, 1));
}

#[test]
fn a_click_on_a_page_becomes_one_insert_at_that_point_and_selected_objects_delete_from_the_end() {
    let fixture = view_controls_fixture();
    let case = &fixture["placement"];
    let numbers = |value: &serde_json::Value| value.as_array().unwrap().iter().map(|number| number.as_f64().unwrap()).collect::<Vec<_>>();
    let (media, click) = (numbers(&case["media"]), numbers(&case["click"]));
    let media = [media[0], media[1], media[2], media[3]];
    for (rotation, expected) in case["userPoint"].as_object().unwrap() {
        let viewport = PageViewport::new(media, None, rotation.parse().unwrap(), None, 0.0);
        let user = viewport.user_point(click[0], click[1]);
        assert_eq!(vec![user.0, user.1], numbers(expected), "rotation {rotation}");
        assert_eq!(viewport.point(user.0, user.1), (click[0], click[1]), "rotation {rotation}");
    }
    let snapshot = PdfSnapshot { pages: vec![PdfPage::new(media[2], media[3])], ..PdfSnapshot::default() };
    for (kind, action) in case["kinds"].as_object().unwrap() {
        assert_eq!(placement_call(&snapshot, &in_column(&snapshot), kind, click[0], click[1]).map(|(name, _)| name), action.as_str(), "{kind}");
        assert!(placement_call(&snapshot, &in_column(&snapshot), kind, -1.0, -1.0).is_none(), "{kind} outside every page");
    }
    assert!(placement_call(&snapshot, &in_column(&snapshot), "page", click[0], click[1]).is_none());
    let selected: Vec<String> = case["selected"].as_array().unwrap().iter().map(|id| id.as_str().unwrap().into()).collect();
    let deleted: Vec<_> = case["deleted"].as_array().unwrap().iter().map(|target| semio_framework_value::DslValue::from(serde_json::json!({ "page": target[0], "object": target[1] }))).collect();
    assert_eq!(deletion_calls(&selected), deleted);
}

#[path = "🧳️carry-export/🦀️.rs"]
mod carry_export;

#[path = "🖐️manipulation/🦀️.rs"]
mod canvas_manipulation;

/// 📣️ An opened file's object window says, in the reader's language and short enough not to be clipped, that Save keeps removed content and how to erase it.
#[test]
fn an_opened_file_says_that_save_keeps_removed_content() {
    let cases: Vec<Value> = serde_json::from_str(include_str!("🧪️retained-content-notice.json")).expect("notice fixture");
    let row = |entries: Vec<PdfDictEntry>| vec![crate::standards::v1_7::subsets::base::schema::snapshot::PdfIndirectObject { id: ObjRef { num: 1, gen: 0 }, value: PdfObject::Dict(entries) }];
    for case in cases {
        let signed = case["signed"].as_bool().unwrap_or(false);
        let objects = if !case["opened"].as_bool().expect("opened") { Vec::new() } else if signed {
            row(vec![PdfDictEntry::new("ByteRange", PdfObject::Array(Vec::new())), PdfDictEntry::new("Contents", PdfObject::Str(Vec::new()))])
        } else {
            row(Vec::new())
        };
        let locale = if case["locale"] == "de" { Locale::De } else { Locale::En };
        let note = retained_content_note(&objects, locale);
        assert!(note.is_none_or(|note| note.len() <= 220), "{case}: {note:?}");
        assert!(removal_notice(locale).len() <= 200, "{locale:?}");
        match case["contains"].as_str() {
            Some(expected) => assert!(note.is_some_and(|note| note.contains(expected)), "{case}: {note:?}"),
            None => assert_eq!(note, None, "{case}"),
        }
    }
}

/// ⬛️ A Save never writes a file that still holds content marked for redaction.
#[test]
fn a_save_is_declined_while_redaction_marks_are_not_applied() {
    let snapshot = PdfSnapshot { pages: vec![crate::standards::v1_7::subsets::base::schema::snapshot::PdfPage::new(100.0, 100.0)], ..PdfSnapshot::default() };
    assert!(<crate::editor::pdf17::Pdf17Editor as semio_plugin::ArtifactEditor>::encode_natural_file(&snapshot).is_ok());
    let mut marked = snapshot.clone();
    marked.pages[0].annotations.push(PdfAnnotation::new([10.0, 10.0, 50.0, 30.0], crate::standards::v1_7::subsets::base::schema::snapshot::PdfAnnotationKind::Redact { quad_points: Vec::new(), interior_color: None, overlay_text: None, repeat: false, default_appearance: None, quadding: 0 }));
    let refused = <crate::editor::pdf17::Pdf17Editor as semio_plugin::ArtifactEditor>::encode_natural_file(&marked).expect_err("marked content must not be saved");
    assert!(refused.to_string().contains("stdio.pdf.save-declined-redaction"), "{refused}");
}

#[path = "🔤️font-file/🦀️.rs"]
mod font_file;

#[path = "🆚️compare.rs"]
mod compare;

#[path = "♿️accessibility.rs"]
mod accessibility;

#[test]
fn continue_find_serializes_only_its_declared_cursor() {
    let action = view_action_definitions().into_iter().find(|action| action.id == CONTINUE_FIND).unwrap();
    assert_eq!(action.args.iter().map(|arg| arg.id.as_str()).collect::<Vec<_>>(), ["text"]);
    assert!(!action.in_palette);
    let value = semio_framework_value::DslValue::from(json!({"text": "18446744073709551615:4294967295", "windowId": "pdf.view", "windowKindId": "pdf.view"}));
    let edit = edit_from_action(CONTINUE_FIND, Some(&value)).unwrap();
    assert_eq!(serde_json::from_str::<Value>(&edit.payload).unwrap(), json!({"text": "18446744073709551615:4294967295"}));
    assert!(edit_from_action(CONTINUE_FIND, Some(&semio_framework_value::DslValue::from(json!({"text": "01:1"})))).is_err());
    assert!(edit_from_action(CONTINUE_FIND, None).is_err());
}

#[test]
fn attachment_edits_and_downloads_require_a_unique_identity() {
    let mut snapshot = sample();
    let set = json!({"object": "note", "text": "note.txt", "extra": "hello"});
    apply(&mut snapshot, edit_from_action("set-embedded-file", Some(&semio_framework_value::DslValue::from(set.clone()))).unwrap());
    let action = |snapshot: &PdfSnapshot, id, operation| emit_page_edit(snapshot, "attachment", &json!({"object": id, "extra": operation, "text": "new description"}).to_string());
    let missing = action(&snapshot, "missing", "download").err().unwrap();
    assert!(missing.to_string().contains("stdio.pdf.attachment.missing"));
    assert!(action(&snapshot, "note", "download").is_ok());
    assert!(action(&snapshot, "note", "describe").is_ok());
    let duplicate = snapshot.embedded_files[0].clone();
    snapshot.embedded_files.push(duplicate);
    for operation in ["download", "describe"] {
        let fault = action(&snapshot, "note", operation).err().unwrap();
        assert!(fault.to_string().contains("stdio.pdf.attachment.ambiguous"));
    }
    for (operation, payload) in [("set-embedded-file", set), ("remove-embedded-file", json!({"object": "note"}))] {
        let fault = emit_page_edit(&snapshot, operation, &payload.to_string()).err().unwrap();
        assert!(fault.to_string().contains("stdio.pdf.attachment.ambiguous"));
    }
    assert_eq!(snapshot.embedded_files.len(), 2);
}
