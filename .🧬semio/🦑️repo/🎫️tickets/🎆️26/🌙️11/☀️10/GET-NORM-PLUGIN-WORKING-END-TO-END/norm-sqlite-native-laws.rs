use pack::snapshot::ArtifactSqliteSnapshot as _;
use semio_framework_test_original_snapshot_owners as caller;
use semio_os_kernel::sqlite_snapshot::{SnapshotEncoding, SqliteDatabaseLimits, SqliteSnapshotControl};

#[test]
fn authored_sqlite_and_native_forms_round_trip_at_exact_schema_limits() {
    let snapshot = fixture();
    let limits = SqliteDatabaseLimits {max_columns:MAX_COLUMNS,max_tables:TABLES,max_schema_bytes:SCHEMA_BYTES,..Default::default()};
    let database = caller::with_sqlite_recipient(limits, &mut |_| true, |c|snapshot.to_sqlite_database(c)).unwrap();
    assert_eq!(caller::with_sqlite_recipient(limits,&mut |_| true,|c|Snapshot::from_sqlite_database(&database,c)).unwrap(), snapshot);
    for format in [SnapshotEncoding::Binary, SnapshotEncoding::Text] {
        let wire = caller::encode_native(&snapshot, format, &mut SqliteSnapshotControl::new(&mut |_| true, limits)).unwrap();
        assert_eq!(caller::decode_native::<Snapshot>(&wire,&mut SqliteSnapshotControl::new(&mut |_| true,limits)).unwrap(), snapshot);
        for short in [SqliteDatabaseLimits{max_tables:TABLES-1,..limits},SqliteDatabaseLimits{max_columns:MAX_COLUMNS-1,..limits},SqliteDatabaseLimits{max_schema_bytes:SCHEMA_BYTES-1,..limits}] {
            assert!(caller::decode_native::<Snapshot>(&wire,&mut SqliteSnapshotControl::new(&mut |_| true,short)).is_err());
        }
    }
}
