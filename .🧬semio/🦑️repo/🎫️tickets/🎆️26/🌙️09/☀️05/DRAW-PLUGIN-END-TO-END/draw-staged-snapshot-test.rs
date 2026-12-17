use crate::io::binary::snapshot as binary;
use crate::io::text::snapshot as text;
use crate::raster_blob::{BlobReference, RasterReference};
use crate::raster_blob_wire::DrawingRasterBlobReference;
use pack::snapshot::ArtifactSqliteSnapshot;
use store::sqlite_snapshot::{SqliteDatabaseLimits, SqliteSnapshotControl};

fn main() {
    let source = RasterReference {
        width: 1600,
        height: 1600,
        blob: BlobReference { version: 1, root: [0xab; 32], size: 10_240_000, pages: 157 },
    };
    let mut doc = DrawingSnapshot::default();
    doc.id = "blob-archive".into();
    doc.assets.insert("a-blob", DrawingImageAsset::from_blob(DrawingRasterBlobReference::from_reference(source).unwrap()));
    doc.assets.insert("b-inline", DrawingImageAsset { width: 1, height: 1, samples: vec![[1, 2, 3, 4]].into(), blob: None });
    let encoded = binary::encode(&doc);
    assert!(encoded.len() < 1024);
    let restored = binary::decode(&encoded).expect("restore Draw binary pack");
    assert_eq!(restored, doc);
    let restored = text::parse_dsl(&text::print_dsl(&doc)).expect("restore Draw DSL");
    assert_eq!(restored, doc);
    let mut progress = |_| true;
    let database = doc.to_sqlite_database(&mut SqliteSnapshotControl::new(&mut progress, SqliteDatabaseLimits::default())).expect("project Draw SQLite");
    let restored = DrawingSnapshot::from_sqlite_database(&database, &mut SqliteSnapshotControl::new(&mut progress, SqliteDatabaseLimits::default())).expect("restore Draw SQLite");
    assert_eq!(restored, doc);
    assert_eq!(restored.raster_blob_references().collect::<Result<Vec<_>, _>>().unwrap(), vec![source.blob]);
    println!("Actual Draw binary, DSL and SQLite projections round-tripped compact blob and inline assets in one document, binary {} bytes.", encoded.len());
}
