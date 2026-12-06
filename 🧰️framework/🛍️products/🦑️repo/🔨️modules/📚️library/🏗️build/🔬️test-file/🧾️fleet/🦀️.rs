//! 🧾️ Verifies the human fleet test verdict over the existing authenticated response.

use semio_framework_schema_validator::{parse_bounded_buffer,JsonBufferBounds,JsonValue,OwnedJsonSchemaValidator};
use serde_json::{json,Value};
use std::{collections::BTreeSet,ffi::OsString,io::{self,Read,Write},sync::LazyLock};

const TEST_SCHEMA:&str=semio_framework_repo_test_file_contract::PLAN_SCHEMA;
static CONTRACT:LazyLock<Value>=LazyLock::new(||serde_json::from_str(include_str!("🔣️.json")).expect("fleet receipt contract"));
static ORIGINAL:LazyLock<JsonValue>=LazyLock::new(||parse_bounded_buffer(TEST_SCHEMA,JsonBufferBounds::for_bytes(TEST_SCHEMA.len()),&||false)
    .expect("authored TestFile schema"));
static REQUEST:LazyLock<OwnedJsonSchemaValidator>=LazyLock::new(||{
    let request=json!({"definitions":CONTRACT["definitions"],"$ref":"#/definitions/Request"});
    OwnedJsonSchemaValidator::compile(&request.to_string()).expect("fleet receipt request")
});
static RESULT:LazyLock<OwnedJsonSchemaValidator>=LazyLock::new(||{
    let schema:Value=serde_json::from_str(TEST_SCHEMA).expect("authored TestFile schema");
    let result=json!({"definitions":schema["definitions"],"$ref":"#/definitions/Result"});
    OwnedJsonSchemaValidator::compile(&result.to_string()).expect("authored fleet TestFile result")
});

fn protocol()->&'static Value{&CONTRACT["definitions"]["Protocol"]["const"]}
fn maximum_bytes()->usize{protocol()["maximumBytes"].as_u64().expect("fleet receipt bytes") as usize}

fn verified(request:&JsonValue)->bool{
    let result=&request["result"];
    if RESULT.validate_value(result).is_err()||result["status"].as_str()!=Some("passed"){return false;}
    let requested:BTreeSet<_>=request["requested"].as_array().expect("validated requested files").iter()
        .filter_map(JsonValue::as_str).collect();
    if requested.is_empty(){return false;}
    let rows=result["files"].as_array().expect("validated TestFile results");
    let counts=&result["counts"];
    if counts["passed"].as_f64()!=Some(rows.len() as f64)
        || ["failed","skipped","notRun"].iter().any(|name|counts[*name].as_f64()!=Some(0.)){return false;}
    let mut identities=BTreeSet::new();
    let mut received=BTreeSet::new();
    for row in rows{
        if row["status"].as_str()!=Some("passed")||row["unverified"].as_array().is_some_and(|unverified|!unverified.is_empty()){return false;}
        let file=row["file"].as_str().expect("validated TestFile path");
        if !requested.contains(file)||!identities.insert((file,row["mode"].as_str(),row["table"].as_str(),row["suite"].as_str())){
            return false;
        }
        received.insert(file);
    }
    received==requested
}

fn decide(raw:&[u8])->Option<Value>{
    let request=parse_bounded_buffer(std::str::from_utf8(raw).ok()?,JsonBufferBounds::for_bytes(maximum_bytes()),&||false).ok()?;
    REQUEST.validate_value(&request).ok()?;
    if request["schema"]!=*ORIGINAL{return None;}
    Some(json!({"version":protocol()["version"],"verified":verified(&request)}))
}

/// 🔎️ Projects the exact receipt verdict without acquiring a worker or publishing output.
pub fn try_run(args:&[OsString])->Option<i32>{
    let [argument]=args else{return None};
    if argument!=protocol()["argument"].as_str()?{return None;}
    let mut input=Vec::new();
    if io::stdin().lock().take(maximum_bytes() as u64+1).read_to_end(&mut input).is_err()||input.len()>maximum_bytes(){return Some(2);}
    let Some(result)=decide(&input) else{return Some(2)};
    Some(if writeln!(io::stdout().lock(),"{result}").is_ok(){0}else{1})
}

#[cfg(test)]
#[test]
fn fixture_decisions_match_the_exact_test_file_schema(){
    let cases:Value=serde_json::from_str(include_str!("🧪️cases.json")).unwrap();
    for row in cases.as_array().unwrap(){
        let input=format!(r#"{{"version":1,"schema":{},"requested":{},"result":{}}}"#,TEST_SCHEMA,row["requested"],row["result"]);
        assert_eq!(decide(input.as_bytes()),Some(json!({"version":1,"verified":row["verified"]})),"{}",row["id"]);
    }
}
