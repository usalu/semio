#[path = "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🦀️.rs"]
mod decision;
use serde_json::{json,Value};
fn main(){
 let fixture:Value=serde_json::from_str(include_str!("heavy-headroom.json")).unwrap();
 let policy:Value=serde_json::from_str(include_str!("../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json")).unwrap();
 let now=1000000000.0;
 let host=json!({"version":1,"atMs":now,"platform":"darwin","cores":10,"totalMegabytes":fixture["totalMegabytes"],"availableMegabytes":fixture["availableMegabytes"],"pressure":"normal","swapUsedMegabytes":0,"swapOutMegabytesPerSecond":0,"load":0,"openFiles":1000,"openFilesMaximum":245760,"unmanaged":[]});
 let queue:Vec<Value>=fixture["requests"].as_array().unwrap().iter().enumerate().map(|(i,r)|json!({"request":r,"arrivedAtMs":now-10000.0+i as f64,"pid":i+1,"startMs":1})).collect();
 let out=decision::evaluate(&policy["hostCapacity"],&host,&[],&queue,now,&||false).unwrap();
 let mut actual=serde_json::Map::new();for row in out["decisions"].as_array().unwrap(){actual.insert(row["id"].as_str().unwrap().to_string(),json!({"verdict":row["verdict"],"jobs":row["jobs"],"reservedMegabytes":row["reservedMegabytes"]}));}
 assert_eq!(Value::Object(actual.clone()),fixture["expected"]);println!("{}",Value::Object(actual));
}
