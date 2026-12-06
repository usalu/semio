//! 🧬 Extracts the local definitions reachable from each frequently used host-capacity shape.
use serde_json::{json,Map,Value};
use std::{collections::BTreeSet,env,fs,path::PathBuf};

fn references(value:&Value,out:&mut BTreeSet<String>){
    let Some(fields)=value.as_object() else{return};
    if let Some(reference)=fields.get("$ref").and_then(Value::as_str){
        let local=reference.strip_prefix("#/definitions/").expect("host-capacity definitions use local references");
        out.insert(local.split('/').next().expect("referenced definition").to_owned());
    }
    for map in ["properties","patternProperties","definitions","dependencies"]{
        if let Some(entries)=fields.get(map).and_then(Value::as_object){
            for child in entries.values(){references(child,out);}
        }
    }
    for key in ["items","allOf","anyOf","oneOf","additionalItems","additionalProperties","propertyNames","contains","not","if","then","else"]{
        if let Some(child)=fields.get(key){
            if let Some(items)=child.as_array(){items.iter().for_each(|item|references(item,out));}
            else{references(child,out);}
        }
    }
}

fn main(){
    let path=PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap()).join("../../🔣️.json");
    println!("cargo:rerun-if-changed={}",path.display());
    let document:Value=serde_json::from_slice(&fs::read(path).unwrap()).expect("host capacity schema");
    let output=PathBuf::from(env::var_os("OUT_DIR").unwrap());
    for name in ["Policy","Request","Plan","Host","EstimateStore"] {
        let mut pending=BTreeSet::from([name.to_owned()]);
        let mut selected=Map::new();
        while let Some(key)=pending.pop_first(){
            if selected.contains_key(&key){continue;}
            let schema=document["definitions"].get(&key).expect("missing capacity definition");
            references(schema,&mut pending);
            selected.insert(key,schema.clone());
        }
        let root=json!({"$schema":document["$schema"],"$ref":format!("#/definitions/{name}"),"definitions":selected});
        fs::write(output.join(format!("{name}.json")),serde_json::to_vec(&root).unwrap()).unwrap();
    }
}
