//! 📥️ The browser export path of the layout editor, natively: `exportPdf` through the registered, instance-bound app publishes one segmented download that the host drains into a whole pdf.
//!
//! The law rides the editor fixture layer (`unit_tests::context`) and therefore the plugin typed-operation turn API; it lives at the `export-pdf` command node, mounted by the commands companion, and moved here from the export engine crate, whose companion laws drive the export jobs on an original caller and no longer depend on the editor fixtures.

include!("../../../../⚙️engine/📤️export/🧪️tests/🔬️unit/📕️pdf-structure/🦀️.rs");

/// 🌐️ The browser path, natively: `exportPdf` through the registered, instance-bound app, the host's
/// continuation turns, result page ACK and chunk drain of the shared fixture settlement, which hands back the one downloaded file.
async fn original_layout_export_download(command:semio_s_artifact_layout_layout_editor::LayoutCommand)->(String,String,Option<String>,Vec<u8>){original_layout_document_export_download(None,command).await}

/// 📖️ The same path for an opened example document instead of the demo a fresh app holds.
async fn original_layout_document_export_download(document:Option<&str>,command:semio_s_artifact_layout_layout_editor::LayoutCommand)->(String,String,Option<String>,Vec<u8>){
    use semio_s_artifact_layout_layout_editor_commands::modes::edit::windows::blueprint::config::LayoutBlueprintWindowConfigOwner;
    use semio_plugin::app::TypedOperationResultLane;
    use semio_plugin::{artifact_app_laws, ActionMeta, PluginApp, ViewModel, ViewWindowInstance, WindowConfigOwner};
    const INSTANCE: u32 = 1;
    let format=command.command_id();
    let mut app = semio_s_artifact_layout_layout_editor::unit_tests::context::layout_app_with_registry().await;
    app.bind_instance_id(INSTANCE).await;
    if let Some(dsl)=document{
        let booted=app.0.document_text().await.expect("fresh document text");
        let files=store::os_store::text_format::ArtifactTextFiles{dsl:dsl.into(),ops:booted.ops};
        semio_plugin::artifact_app_laws::load_document_text(&mut app.0,&files,&mut semio_plugin::artifact_app_laws::fixture_identity(),app.1.cx()).await.expect("example document opens");
    }
    let before=app.0.document_pack().await.expect("original document pack before export");
    let view = ViewModel { window_instances: vec![ViewWindowInstance { id: "layout-blueprint".into(), window_kind_id: LayoutBlueprintWindowConfigOwner::WINDOW_KIND_ID.into() }], ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) };
    let meta = ActionMeta { view_state: view.for_window_instance("layout-blueprint").map(std::sync::Arc::new), ..artifact_app_laws::meta("local") };
    let result = semio_plugin::artifact_app_laws::dispatch_original_fixture_command(&mut app.0, &command, &meta, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.unwrap_or_else(|fault| panic!("{format} dispatch: {fault:?}"));
    assert!(result.mutations.is_empty(), "an export never mutates the document");
    let receipt = artifact_app_laws::settle_registered_typed_operation(&mut app.0, INSTANCE, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut artifact_app_laws::fixture_identity(), app.1.cx()).await.unwrap_or_else(|fault| panic!("{format} never settled: {fault:?}"));
    assert!(!receipt.lanes.contains(&TypedOperationResultLane::Fault), "{format} faulted");
    let mut downloads = receipt.downloads.into_iter();
    let (Some(download), None) = (downloads.next(), downloads.next()) else { panic!("{format} publishes exactly one download") };
    let (filename, mime_type, encoding, assembled) = (download.filename, download.mime_type, download.encoding, download.data);
    let after=app.0.document_pack().await.expect("original document pack after export");
    assert_eq!(before.pack,after.pack,"export preserves original document bytes");
    assert_eq!(before.spr,after.spr,"export preserves original document revision");
    app.close_fixture();
    (filename,mime_type,encoding,assembled)
}

#[semio_framework_async_macros::async_test]
async fn export_pdf_publishes_a_segmented_download_the_host_can_drain_into_a_whole_pdf(){let(filename,mime,encoding,assembled)=original_layout_export_download(semio_s_artifact_layout_layout_editor::LayoutCommand::ExportPdf(semio_s_artifact_layout_layout_editor_commands::export_pdf::ExportPdf{page_id:None,pages:None})).await;assert_eq!(filename,"Demo.pdf");assert_eq!(mime,"application/pdf");assert_eq!(encoding.as_deref(),Some("base64"));let pdf=semio_s_artifact_layout_layout_engine_export::testkit::decode_base64(std::str::from_utf8(&assembled).unwrap()).unwrap();assert_eq!(assert_pdf_structure(&pdf),5,"font stream, two original page streams, the unicode CMap and the encoding CMap");assert!(String::from_utf8_lossy(&pdf).contains("/Count 2 >>"));}

#[semio_framework_async_macros::async_test]
async fn every_registered_layout_export_uses_the_actual_retained_host_download(){
 use semio_s_artifact_layout_layout_editor::LayoutCommand;
 use semio_s_artifact_layout_layout_engine_export::LayoutExportKind;
 use semio_s_artifact_layout_layout_editor_commands::{export_png::ExportPng,export_svg::ExportSvg,export_pdf::ExportPdf,export_step::ExportStep,export_idml::ExportIdml,export_package::ExportPackage,export_dxf::ExportDxf,export_dwg::ExportDwg,export_json::ExportJson};
 for(kind,command)in[(LayoutExportKind::Png,LayoutCommand::ExportPng(ExportPng{page_id:None,pages:None,scale:None,dpi:None})),(LayoutExportKind::Svg,LayoutCommand::ExportSvg(ExportSvg{page_id:None,pages:None})),(LayoutExportKind::Pdf,LayoutCommand::ExportPdf(ExportPdf{page_id:None,pages:None})),(LayoutExportKind::Step,LayoutCommand::ExportStep(ExportStep{page_id:None})),(LayoutExportKind::Idml,LayoutCommand::ExportIdml(ExportIdml{})),(LayoutExportKind::Package,LayoutCommand::ExportPackage(ExportPackage{})),(LayoutExportKind::Dxf,LayoutCommand::ExportDxf(ExportDxf{})),(LayoutExportKind::Dwg,LayoutCommand::ExportDwg(ExportDwg{})),(LayoutExportKind::Json,LayoutCommand::ExportJson(ExportJson{}))]{
  let(filename,mime,encoding,assembled)=original_layout_export_download(command).await;assert!(filename.ends_with(kind.extension()));assert_eq!(mime,kind.mime_type());assert_eq!(encoding.as_deref(),kind.binary().then_some("base64"));let bytes=if kind.binary(){semio_s_artifact_layout_layout_engine_export::testkit::decode_base64(std::str::from_utf8(&assembled).unwrap()).unwrap()}else{assembled};assert!(!bytes.is_empty());match kind{LayoutExportKind::Png=>assert!(bytes.starts_with(b"\x89PNG\r\n\x1a\n")),LayoutExportKind::Svg=>assert!(std::str::from_utf8(&bytes).unwrap().contains("<svg")),LayoutExportKind::Pdf=>{assert_pdf_structure(&bytes);},LayoutExportKind::Step=>assert!(bytes.starts_with(b"ISO-10303-21;")),LayoutExportKind::Idml|LayoutExportKind::Package=>assert!(bytes.starts_with(b"PK\x03\x04")),LayoutExportKind::Dxf=>assert!(std::str::from_utf8(&bytes).unwrap().contains("SECTION")),LayoutExportKind::Dwg=>assert!(bytes.starts_with(b"AC1024")),LayoutExportKind::Json=>{let document:serde_json::Value=serde_json::from_slice(&bytes).unwrap();assert_eq!(document["pages"].as_array().unwrap().len(),2);}}
 }
}

#[semio_framework_async_macros::async_test]
async fn every_layout_export_finishes_for_the_brochure(){
 use semio_s_artifact_layout_layout_editor::LayoutCommand;
 use semio_s_artifact_layout_layout_engine_export::LayoutExportKind;
 use semio_s_artifact_layout_layout_editor_commands::{export_png::ExportPng,export_svg::ExportSvg,export_pdf::ExportPdf,export_step::ExportStep,export_idml::ExportIdml,export_package::ExportPackage,export_dxf::ExportDxf,export_dwg::ExportDwg,export_json::ExportJson};
 for(kind,command)in[(LayoutExportKind::Png,LayoutCommand::ExportPng(ExportPng{page_id:None,pages:None,scale:None,dpi:None})),(LayoutExportKind::Svg,LayoutCommand::ExportSvg(ExportSvg{page_id:None,pages:None})),(LayoutExportKind::Pdf,LayoutCommand::ExportPdf(ExportPdf{page_id:None,pages:None})),(LayoutExportKind::Step,LayoutCommand::ExportStep(ExportStep{page_id:None})),(LayoutExportKind::Idml,LayoutCommand::ExportIdml(ExportIdml{})),(LayoutExportKind::Package,LayoutCommand::ExportPackage(ExportPackage{})),(LayoutExportKind::Dxf,LayoutCommand::ExportDxf(ExportDxf{})),(LayoutExportKind::Dwg,LayoutCommand::ExportDwg(ExportDwg{})),(LayoutExportKind::Json,LayoutCommand::ExportJson(ExportJson{}))]{
  let(filename,_,_,assembled)=original_layout_document_export_download(Some(semio_s_artifact_layout_layout_examples::brochure::PRIMARY_TEXT),command).await;
  assert!(filename.ends_with(kind.extension())&&!assembled.is_empty(),"{filename}");
 }
}

/// 🔲️ Text no built-in font covers never refuses an export, and preflight names it once per story at its frame.
#[semio_framework_async_macros::async_test]
async fn characters_without_a_font_export_as_boxes_and_are_reported_once_per_story(){
 use semio_s_artifact_layout_layout_editor::LayoutCommand;
 use semio_s_artifact_layout_layout_editor_commands::{export_png::ExportPng,export_svg::ExportSvg,export_pdf::ExportPdf};
 use semio_s_artifact_layout_layout_editor_panels::preflight::run_layout_preflight;
 const UNCOVERED:&str="Ω Ж 日本 العربية \u{e000} A\u{20dd} \u{1f9d1}\u{20dd}";
 let brochure=semio_s_artifact_layout_layout_examples::brochure::PRIMARY_TEXT.replace("The Lindenhof Pavilion",UNCOVERED);
 for command in [LayoutCommand::ExportPdf(ExportPdf{page_id:None,pages:None}),LayoutCommand::ExportPng(ExportPng{page_id:None,pages:None,scale:None,dpi:None}),LayoutCommand::ExportSvg(ExportSvg{page_id:None,pages:None})]{
  let(filename,_,_,assembled)=original_layout_document_export_download(Some(&brochure),command).await;assert!(!assembled.is_empty(),"{filename}");
 }
 let mut document=semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
 let story=document.pages[0].frames.iter().find_map(|frame|match frame{semio_s_artifact_layout_layout_model::Frame::Text{story_id,..}=>Some(story_id.clone()),_=>None}).expect("the demo text frame");
 document.stories.iter_mut().find(|row|row.id==story).expect("demo story").content=UNCOVERED.into();
 use semio_ui_locale::AppLabels;
 let labels=semio_s_artifact_layout_layout_editor_panels::terminology::LayoutLabels::labels(semio_ui_locale::Locale::En,semio_ui_locale::Terminology::Native);
 let issues=(0..100_000).find_map(|_|{let issues=run_layout_preflight(&document,labels);issues.iter().all(|issue|issue.code!="text.checking").then_some(issues)}).expect("the text check finishes");
 let found:Vec<_>=issues.iter().filter(|issue|issue.code=="text.no_font").collect();
 assert_eq!(found.len(),1,"{found:?}");
 assert!(found[0].severity=="warning"&&found[0].object_id.is_some()&&found[0].message.contains('\u{e000}'),"{:?}",found[0]);
 assert!(issues.iter().all(|issue|issue.code!="text.unchecked"),"{issues:?}");
}
