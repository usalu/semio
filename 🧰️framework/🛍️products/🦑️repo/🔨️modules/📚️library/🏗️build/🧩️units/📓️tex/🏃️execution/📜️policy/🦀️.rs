//! 📜️ Projects the authored TeX action arguments and reproducibility environment.

use serde_json::Value;
use std::sync::LazyLock;

pub const SCHEMA:&str=include_str!("../🔣️.json");
pub static CONTRACT:LazyLock<Value>=LazyLock::new(||serde_json::from_str(SCHEMA).expect("TeX action schema"));

pub fn rules()->&'static Value{&CONTRACT["definitions"]["Rules"]["const"]}

pub fn arguments(document:&str,output:&str)->Vec<String>{
    rules()["arguments"].as_array().unwrap().iter().map(|argument|match argument.as_str().unwrap(){
        "{source}"=>document,"{out}"=>output,other=>other,
    }.to_owned()).collect()
}

pub fn environment()->[(&'static str,&'static str);2]{
    [("SOURCE_DATE_EPOCH",rules()["epoch"].as_str().unwrap()),("FORCE_SOURCE_DATE",rules()["forceSourceDate"].as_str().unwrap())]
}
