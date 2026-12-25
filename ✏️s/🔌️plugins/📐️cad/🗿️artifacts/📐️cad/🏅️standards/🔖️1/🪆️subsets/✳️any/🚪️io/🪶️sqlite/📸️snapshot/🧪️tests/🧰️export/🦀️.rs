//! 🧰️ The SQLite file of a CAD snapshot and the independent `bun:sqlite` process the laws read it with.
use semio_framework_test_original_snapshot_owners as original_owners;
use semio_os_kernel::sqlite_snapshot::{export_sqlite_database, SqliteDatabase, SqliteDatabaseLimits};
use semio_s_artifact_cad_cad_model::standards::v1::subsets::any::io::sqlite::snapshot::CadSnapshot;
use pack::snapshot::ArtifactSqliteSnapshot as _;
pub(crate) fn database(value:&CadSnapshot)->SqliteDatabase{original_owners::with_sqlite_recipient(SqliteDatabaseLimits::default(),&mut |_|true,|sqlite_control|value.to_sqlite_database(sqlite_control)).unwrap()}
pub(crate) fn file(value:&CadSnapshot)->Vec<u8>{export_sqlite_database(&database(value),SqliteDatabaseLimits::default(),&mut |_|true).unwrap()}
pub(crate) fn oracle(script:&str,input:&[u8])->Vec<u8>{use std::{io::Write,process::{Command,Stdio}};let mut child=Command::new("bun").args(["-e",script]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();child.stdin.take().unwrap().write_all(input).unwrap();let output=child.wait_with_output().unwrap();assert!(output.status.success(),"{}",String::from_utf8_lossy(&output.stderr));output.stdout}
