use super::*;

#[test]
fn exclusive_key_matches_neutral_vectors() {
    let fixture:Value=serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let base:Value=serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    let mut policy=base["policy"].clone();policy["memory"]["maximumQuiet"]=json!(16);
    let now=1_000_000;
    let host=json!({"version":1,"atMs":now,"platform":"darwin","cores":32,"totalMegabytes":65536,"availableMegabytes":60000,"pressure":"normal","swapUsedMegabytes":0,"swapOutMegabytesPerSecond":0,"load":1,"openFiles":1,"openFilesMaximum":100000,"attachedImages":null});
    for row in fixture["cases"].as_array().unwrap(){
        let grants:Vec<Value>=row["grants"].as_array().unwrap().iter().map(|item|{let mut grant=json!({"id":item["id"],"operation":"run","jobs":1,"cpu":1,"reservedMegabytes":item["reserved"].as_u64().unwrap_or(256),"admittedAtMs":item["admitted"].as_u64().unwrap_or(0),"observedMegabytes":item["observed"].as_u64().unwrap_or(256),"pid":1,"startMs":1,"bootAtMs":1});if let Some(key)=item.get("key"){grant["exclusiveKey"]=key.clone();}grant}).collect();
        let waiters:Vec<Value>=row["waiters"].as_array().unwrap().iter().enumerate().map(|(index,item)|{
            let mut request=json!({"id":item["id"],"operation":"run","priority":item["priority"].as_str().unwrap_or("batch"),"minimumJobs":1,"preferredJobs":1,"fixedMegabytes":256,"perJobMegabytes":0,"cpuPerJob":1});
            if let Some(key)=item.get("key"){request["exclusiveKey"]=key.clone();}
            if let Some(holder)=item.get("holder"){request["holder"]=holder.clone();request["elastic"]=item["elastic"].clone();}
            let mut waiter=json!({"request":request,"arrivedAtMs":now-1000+index,"pid":1,"startMs":1});
            if item["grow"]==true{waiter["grow"]=json!(true);waiter["upgrade"]=json!(true);}
            waiter
        }).collect();
        let result=evaluate(&policy,&host,&grants,&waiters,now as f64,&||false).unwrap();
        for (id,expected) in row["expected"].as_object().unwrap(){
            let actual=result["decisions"].as_array().unwrap().iter().find(|value|value["id"]==id.as_str()).unwrap();
            assert_eq!(json!([actual["verdict"],actual["reason"]]),*expected,"{}:{id}",row["id"]);
        }
    }
}
