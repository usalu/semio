//! 🧫️ Individually authored Count relational provider under the same caller control.
use pack::snapshot::ArtifactSqliteSnapshot as _;
use super::Snapshot;
use semio_os_kernel as store;
use semio_os_kernel::os_pack as pack;
use store::sqlite_snapshot::{*, artifact::{Cell, Projection}};
const SQL: &str = include_str!("🗄️.sql");
fn invalid(message: &'static str) -> ValueError { ValueError::new(ValueRefusalKind::InvalidValue, message) }
fn decimal(value: i32, bytes: &mut [u8;11]) -> &str {
    let mut magnitude = value.unsigned_abs(); let mut start = bytes.len();
    loop { start -= 1; bytes[start] = b'0' + (magnitude % 10) as u8; magnitude /= 10; if magnitude == 0 { break; } }
    if value < 0 { start -= 1; bytes[start] = b'-'; }
    std::str::from_utf8(&bytes[start..]).expect("decimal i32 contains only ASCII")
}
fn fixed_deflate_bound(bytes: usize) -> usize { (bytes * 9 + 10).div_ceil(8) }
fn compressed_segment_bound(raw: usize) -> usize { 2 + 20 + fixed_deflate_bound(raw) + 4 }
fn binary_bound() -> usize {
    let manifest = 1 + 32 + 20 + 10 + 20 + 20 + 20 + 10 + 10 + 10 + 10;
    pack::format::HEADER_SIZE + compressed_segment_bound(1) + compressed_segment_bound(10)
        + compressed_segment_bound(manifest) + 2 + 10 + 4 + pack::format::FOOTER_SIZE
}
fn bound(source: &Snapshot, encoding: SnapshotEncoding, control: &mut SqliteSnapshotControl<'_>) -> Result<(), ValueError> {
    control.checkpoint(SqliteSnapshotPhase::EncodeNative, 0, 1)?;
    if SQL.len()>control.limits().max_schema_bytes{return Err(ValueError::new(ValueRefusalKind::OwnershipLimit,"Count native forecast exceeds the authored schema allowance"));}
    control.check_rows(1)?;
    let mut digits = [0;11];
    let bytes = match encoding { SnapshotEncoding::Text => 10 + decimal(source.count, &mut digits).len(), SnapshotEncoding::Binary => binary_bound() };
    if bytes > control.limits().max_file_bytes { return Err(ValueError::new(ValueRefusalKind::OwnershipLimit, "Count native forecast exceeds the file ceiling")); }
    if bytes > control.allocation_remaining_bytes() { return Err(ValueError::new(ValueRefusalKind::OwnershipLimit, "Count prospective native output exceeds the caller allowance")); }
    control.check_value_bytes(8)?;
    control.checkpoint(SqliteSnapshotPhase::EncodeNative, 1, 1)
}
impl store::serialization::ArtifactSqliteSnapshotHost for Snapshot {
    
    
    
    fn decode_sqlite_snapshot_native(payload:&store::io::IoPayload,control:&mut SqliteSnapshotControl<'_>,native_owner:&mut store::NativeSnapshotDecodeOwner<'_,'_>,output:&mut Option<store::os_store::serialization::SnapshotReceivingOutput<Self>>)->store::os_store::serialization::SnapshotReceivingOutcome {
        if let Err(error)=(||{control.checkpoint(SqliteSnapshotPhase::DecodeNative,0,1)?;control.check_rows(1)?;control.check_value_bytes(8)})(){return semio_framework_value::RetainedWorkOutcome{result:Err(SqliteStageFailure::NotStarted(error)),work:0}}
        match payload{
            store::io::IoPayload::Text(_)=>store::decode_sqlite_snapshot_raw_native(payload,&mut |text,slot,owner|store::native_snapshot_turn(|work|work.measured(owner.native(),|native|{
                let empty=native.scoped_stage(|native|{native.begin_stage(text.len())?;let mut empty=true;for character in text.chars(){empty&=character.is_whitespace();native.advance(character.len_utf8())?;}Ok::<_,ValueError>(empty)})?;
                *slot=Some(if empty{Self::default()}else{semio_framework_pack_json::from_json_str_controlled(text,semio_framework_pack_json::JsonMemberPolicy::Reject,native)?});
                Ok::<(),ValueError>(())
            })),control,native_owner,output),
            store::io::IoPayload::Binary(_)=>store::decode_sqlite_snapshot_prefixed_record_native(payload,&[],Self::__dsl_spec_producer(),&mut |record,slot,native|{*slot=Some(Self::__dsl_from_record_controlled(record,native)?);Ok(())},control,native_owner,output),
        }
    }
    fn encode_sqlite_snapshot_native(&self,encoding:SnapshotEncoding,control:&mut SqliteSnapshotControl<'_>,owner:&mut store::NativeSnapshotEncodeOwner<'_, '_>,output:&mut Option<store::os_store::serialization::SnapshotReceivingOutput<store::io::IoPayload>>)->store::os_store::serialization::SnapshotReceivingOutcome{
        if let Err(error)=bound(self,encoding,control){return semio_framework_value::RetainedWorkOutcome{result:Err(SqliteStageFailure::NotStarted(error)),work:0}}
        match encoding{
            SnapshotEncoding::Text=>store::encode_sqlite_snapshot_raw_native(encoding,&mut |_limit,slot,owner|store::native_snapshot_turn(|work|work.measured_encode(owner.native(),|native|{
                let mut digits=[0;11];let digits=decimal(self.count,&mut digits);let length=10+digits.len();
                native.begin_stage(length)?;native.charge(length)?;let mut text=String::new();
                text.try_reserve_exact(length).map_err(|_|ValueError::new(ValueRefusalKind::AllocationFailed,"Count JSON output allocation failed"))?;
                for part in ["{\"count\":",digits,"}"]{text.push_str(part);native.advance(part.len())?;}
                *slot=Some(text);Ok::<(),ValueError>(())
            })),control,owner,output),
            SnapshotEncoding::Binary=>store::encode_sqlite_snapshot_prefixed_record_native(&[],Self::__dsl_spec_producer(),&mut |native|self.__dsl_to_record_controlled(native),control,owner,output),
        }
    }
    fn preflight_sqlite_snapshot_encoding(&self,encoding:SnapshotEncoding,control:&mut SqliteSnapshotControl<'_>)->Result<(),ValueError>{bound(self,encoding,control)}
}
impl pack::snapshot::ArtifactSqliteSnapshot for Snapshot {
const SQLITE_SCHEMA: &'static str = SQL;
fn to_sqlite_database(&self, control: &mut SqliteSnapshotControl<'_>) -> Result<SqliteDatabase,ValueError> {
        control.checkpoint(SqliteSnapshotPhase::ProjectSnapshot,0,1)?; control.check_rows(1)?; control.check_value_bytes(16)?;
        let mut projection=Projection::new(SQL,control)?;
        projection.insert_key("fixture_counter",1,&[Cell::Integer(i64::from(self.count))])?;
        projection.checkpoint_total(1)?; projection.finish()
    }
fn from_sqlite_database(database:&SqliteDatabase,control:&mut SqliteSnapshotControl<'_>)->Result<Self,ValueError> {
        control.checkpoint(SqliteSnapshotPhase::ReconstructSnapshot,0,1)?;
        control.check_database(database,SqliteSnapshotPhase::ReconstructSnapshot)?;
        validate_sqlite_database_schema_controlled(database,SQL,SqliteSnapshotPhase::ReconstructSnapshot,control)?;
        let row=database.table("fixture_counter")?.single_row()?;
        if row.rowid!=1 || row.values.len()!=2 || row.integer(0)?!=1 { return Err(invalid("Count requires the literal singleton entity identity")); }
        let count=i32::try_from(row.integer(1)?).map_err(|_|invalid("Count is outside the authored i32 domain"))?;
        control.checkpoint(SqliteSnapshotPhase::ReconstructSnapshot,1,1)?; Ok(Self{count})
    }
}
