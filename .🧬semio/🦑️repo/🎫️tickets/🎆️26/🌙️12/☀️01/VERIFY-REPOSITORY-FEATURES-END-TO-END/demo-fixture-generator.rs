use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::demo_xlsx_snapshot;
fn main() { let d = demo_xlsx_snapshot(); std::fs::write(std::env::args().nth(1).unwrap(), pack::snapshot::ArtifactDsl::print_dsl(&d)).unwrap(); std::fs::write(std::env::args().nth(2).unwrap(), pack::snapshot::ArtifactPack::encode_pack(&d)).unwrap(); }
