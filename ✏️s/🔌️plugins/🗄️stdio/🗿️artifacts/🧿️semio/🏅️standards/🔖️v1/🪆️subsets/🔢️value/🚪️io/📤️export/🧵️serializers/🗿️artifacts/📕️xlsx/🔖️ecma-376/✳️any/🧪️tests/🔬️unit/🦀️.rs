use super::*;
use semio_s_artifact_stdio_semio_value_model::schema::snapshot::{SemioValue, SemioValueEntry, STDIO_SEMIOVALUE_DOCUMENT_SCHEMA};
use calamine::{Data, Reader, Xlsx};
use semio_s_artifact_stdio_semio_value_import::deserializers::artifacts::xlsx::v_ecma_376::any::SemioValueFromXlsx;
use semio_plugin::ArtifactDeserializer;
use semio_s_artifact_stdio_xlsx_base_io::standards::v_ecma_376::subsets::base::io::export::serializers::encode_xlsx;

fn row(name: &str, floors: i64, area: &str, heated: bool) -> SemioValue {
    let entry = |key: &str, value| SemioValueEntry { key: key.into(), value };
    SemioValue::Map { entries: vec![entry("name", SemioValue::Str { value: name.into() }), entry("floors", SemioValue::Int { lexeme: floors.to_string() }), entry("area", SemioValue::Float { lexeme: area.into() }), entry("heated", SemioValue::Bool { value: heated })] }
}

fn value() -> SemioValueSnapshot {
    SemioValueSnapshot { schema: STDIO_SEMIOVALUE_DOCUMENT_SCHEMA.into(), root: SemioValue::List { items: vec![row("Lobby", 1, "42.5", true), row("Büro Süd", 3, "-0.25", false)] }, nodes: Vec::new() }
}

#[semio_framework_async_macros::async_test]
async fn value_round_trips_through_xlsx_and_calamine_agrees() {
    let workbook = SemioValueToXlsx::serialize(&value()).await.expect("value->xlsx");
    assert_eq!(SemioValueFromXlsx::deserialize(&workbook).await.expect("xlsx->value"), value());
    let mut book: Xlsx<_> = Xlsx::new(std::io::Cursor::new(encode_xlsx(&workbook).expect("encode"))).expect("calamine opens");
    let range = book.worksheet_range("Sheet1").expect("sheet");
    let rows: Vec<Vec<Data>> = range.rows().map(<[Data]>::to_vec).collect();
    assert_eq!(rows[0], ["name", "floors", "area", "heated"].map(|key| Data::String(key.into())));
    assert_eq!(rows[2], [Data::String("Büro Süd".into()), Data::Float(3.0), Data::Float(-0.25), Data::Bool(false)]);
}
