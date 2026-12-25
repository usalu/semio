//! 📐️ The actual CAD editor and viewer app roster, and the declaration's route to queryable SQLite files.

extern crate semio_os_kernel as store;
#[path = "../../🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧰️export/🦀️.rs"]
mod export;
pub(super) use export::{file, oracle};
use semio_framework_test_fixtures::fixture_path;
use semio_os_kernel::sqlite_snapshot::{SqliteDatabaseLimits, SnapshotEncoding};
use semio_s_artifact_cad_cad_model::standards::v1::subsets::any::io::sqlite::snapshot::CadSnapshot;
fn fixture()->CadSnapshot{let laws:serde_json::Value=serde_json::from_str(&std::fs::read_to_string(fixture_path!("../../🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/🔣️.json")).expect("CAD SQLite laws")).unwrap();semio_framework_pack_json::from_json_str(&laws["snapshot"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap()}
fn dialect()->semio_framework_artifact_reference::ArtifactDialect{semio_framework_artifact_reference::ArtifactDialect{artifact_kind:"s.cad.cad".into(),standard:"1".into(),subset:"*".into()}}
use semio_plugin::{PluginApp,VcsArtifactApp,EditorApp,ViewerApp,plugin_app_close_prelude::*};
use semio_plugin_reactor_app::__semio_dispatch_PluginApp;
semio_framework_dispatch_macros::dyn_enum_close!{
 /// 📐️ The actual CAD editor and viewer app roster.
 pub(super) enum SqliteApps:PluginApp{
  Editor(VcsArtifactApp<EditorApp<semio_s_artifact_cad_cad_editor::CadPlayApp>,semio_s_artifact_stdio_semio::SemioMembers>),
  Viewer(VcsArtifactApp<ViewerApp<semio_s_artifact_cad_cad_viewer::CadViewer>,semio_s_artifact_stdio_semio::SemioMembers>),
 }
}
#[semio_framework_async_macros::async_test]
async fn sqlite_snapshot_cad_parent_actual_native_declaration_routes_queryable_files(){
 semio_plugin::PluginBuilder::<_, SqliteApps>::new("cad").label(semio_plugin::LocalizedLabel::native("CAD owned SQLite", "Eigenes CAD-SQLite")).version("0.0.1").package_id("semio:cad").artifact(semio_s_artifact_cad_cad::declaration().unwrap()).try_build().unwrap();let codec=store::os_store::codec_registry::document_codec(semio_s_artifact_cad_cad_model::snapshot::CAD_DOCUMENT_SCHEMA).await.unwrap().unwrap();assert!(codec.snapshot_sqlite.is_some());let expected=fixture();
 for encoding in[SnapshotEncoding::Binary,SnapshotEncoding::Text]{let bytes=async{let original_file_dialect=&dialect();let original_file_input=&expected;let original_file_encoding=encoding;let original_file_limits=SqliteDatabaseLimits::default();let original_file_progress:&mut dyn FnMut(store::sqlite_snapshot::SqliteSnapshotProgress)->bool=&mut |_|true;store::io::testing::with_snapshot_file_decoding(store::io::testing::ORIGINAL_FILE_CALLER,original_file_limits,original_file_progress,async|sqlite_control,native_owner|store::io::io_mechanism::io_export_sqlite_snapshot(original_file_dialect,original_file_input,original_file_encoding,sqlite_control,native_owner).await).await}.await.unwrap().value;assert!(bytes.starts_with(b"SQLite format 3\0"));let actual=async{let original_file_dialect=&dialect();let original_file_input=&bytes;let original_file_limits=SqliteDatabaseLimits::default();let original_file_progress:&mut dyn FnMut(store::sqlite_snapshot::SqliteSnapshotProgress)->bool=&mut |_|true;store::io::testing::with_snapshot_file_encoding(store::io::testing::ORIGINAL_FILE_CALLER,original_file_limits,original_file_progress,async|sqlite_control,native_owner|store::io::io_mechanism::io_import_sqlite_snapshot::<CadSnapshot>(original_file_dialect,original_file_input,sqlite_control,native_owner).await).await}.await.unwrap().value;assert_eq!(actual,expected);}
}
