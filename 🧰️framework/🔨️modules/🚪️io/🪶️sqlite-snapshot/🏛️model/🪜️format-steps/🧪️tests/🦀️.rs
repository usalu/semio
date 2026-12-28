use super::*;

fn law() -> serde_json::Value {
    serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).expect("format step fixture")
}

fn database(law: &serde_json::Value, case: &serde_json::Value) -> SqliteDatabase {
    let layout = case["layout"].as_u64().unwrap() as usize;
    let mut database = SqliteDatabase::from_schema(law["steps"][layout - 1].as_str().unwrap()).unwrap();
    database.tables.retain(|table| case["tables"].get(&table.name).is_some());
    for table in &mut database.tables {
        table.rows = case["tables"][&table.name].as_array().unwrap().iter().map(|row| {
            let values: Vec<SqliteValue> = row.as_array().unwrap().iter().map(|value| match value {
                serde_json::Value::String(text) => SqliteValue::Text(text.as_str().into()),
                serde_json::Value::Null => SqliteValue::Null,
                number => SqliteValue::Integer(number.as_i64().unwrap()),
            }).collect();
            SqliteRow { rowid: row[0].as_i64().unwrap(), values }
        }).collect();
    }
    if let Some(step) = case["step"].as_i64() {
        let name = law["stepTable"].as_str().unwrap();
        database.tables.push(SqliteTable { name: name.into(), sql: step_schema(name), rows: vec![SqliteRow { rowid: 1, values: vec![SqliteValue::Integer(1), SqliteValue::Integer(step)] }] });
    }
    database
}

#[test]
fn a_later_step_reads_earlier_files_and_an_earlier_build_refuses_later_ones() {
    let law = law();
    let steps: Vec<&str> = law["steps"].as_array().unwrap().iter().map(|step| step.as_str().unwrap()).collect();
    let name = law["stepTable"].as_str().unwrap();
    require_additive_sqlite_format(steps[0], steps[1]).unwrap();
    assert!(require_additive_sqlite_format(steps[1], steps[0]).is_err());
    for case in law["reads"].as_array().unwrap() {
        let database = database(&law, case);
        let reader = case["reader"].as_u64().unwrap() as usize;
        let read = read_sqlite_format_steps(&database, &steps[..reader], name, SqliteDatabaseLimits::default());
        match case["refusal"].as_str() {
            Some("newer") => assert!(read.unwrap_err().message.starts_with(NEWER_FORMAT), "{}", case["name"]),
            Some(_) => assert!(!read.unwrap_err().message.starts_with(NEWER_FORMAT), "{}", case["name"]),
            None => {
                let read = read.expect("readable");
                assert_eq!(read.tables.len(), case["rows"].as_object().unwrap().len(), "{}", case["name"]);
                for table in &read.tables {
                    let rows = case["rows"][&table.name].as_array().unwrap();
                    assert_eq!(table.rows.len(), rows.len(), "{}", case["name"]);
                    for (row, expected) in table.rows.iter().zip(rows) {
                        assert_eq!(row.values.len(), expected.as_array().unwrap().len(), "{}", case["name"]);
                    }
                }
            }
        }
    }
    for case in law["writes"].as_array().unwrap() {
        let newest = database(&law, case);
        let written = write_sqlite_format_steps(newest, &steps, name).unwrap();
        let declared = written.tables.iter().find(|table| table.name == name).map(|table| table.rows[0].integer(1).unwrap());
        assert_eq!(declared.unwrap_or(1), case["written"].as_i64().unwrap(), "{}", case["name"]);
        read_sqlite_format_steps(&written, &steps, name, SqliteDatabaseLimits::default()).expect("own file reads");
    }
}
