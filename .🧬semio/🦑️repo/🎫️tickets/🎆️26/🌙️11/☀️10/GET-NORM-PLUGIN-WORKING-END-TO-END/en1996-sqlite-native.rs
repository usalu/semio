use semio_s_artifact_norm_en1996_model::{En1996Snapshot, ImposedCategory, LoadCaseSituation};
use semio_framework_test_original_snapshot_owners as caller;
use semio_os_kernel::sqlite_snapshot::{SnapshotEncoding, SqliteDatabaseLimits, SqliteSnapshotControl};
use pack::snapshot::ArtifactSqliteSnapshot as _;

#[test]
fn fixture_and_changed_wall_survive_borrowed_and_relational_admission() {
    let mut snapshot: En1996Snapshot = semio_framework_pack_json::from_json_str(
        include_str!(env!("NORM_SQLITE_FIXTURE")), semio_framework_pack_json::JsonMemberPolicy::Reject
    ).unwrap();
    for changed in [false, true] {
        if changed {
            let wall = &mut snapshot.walls[0];
            wall.web_spacing_m = 1.75;
            wall.load_cases[0].design_situation = LoadCaseSituation::Seismic;
            wall.load_cases[0].imposed_category = ImposedCategory::H;
        }
        let limits = SqliteDatabaseLimits {max_columns:108,max_tables:18,..Default::default()};
        let database = caller::with_sqlite_recipient(limits, &mut |_| true, |c|snapshot.to_sqlite_database(c)).unwrap();
        assert_eq!(caller::with_sqlite_recipient(limits, &mut |_| true, |c|En1996Snapshot::from_sqlite_database(&database,c)).unwrap(), snapshot);
        for format in [SnapshotEncoding::Binary, SnapshotEncoding::Text] {
            let wire = caller::encode_native(&snapshot, format, &mut SqliteSnapshotControl::new(&mut |_| true, limits)).unwrap();
            let decoded = caller::decode_native::<En1996Snapshot>(&wire,&mut SqliteSnapshotControl::new(&mut |_| true,limits)).unwrap();
            assert_eq!(decoded, snapshot);
            for short in [SqliteDatabaseLimits{max_tables:17,..limits},SqliteDatabaseLimits{max_columns:107,..limits}] {
                assert!(caller::decode_native::<En1996Snapshot>(&wire,&mut SqliteSnapshotControl::new(&mut |_| true,short)).is_err());
            }
        }
    }
}
