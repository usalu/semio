use super::*;

#[test]
fn prerequisite_emergency_admission_matches_shared_vectors() {
    let fixture:Value=serde_json::from_str(include_str!("prerequisite.json")).unwrap();
    let base:Value=serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).unwrap();
    let lending:Value=serde_json::from_str(include_str!("../🤲️lend/🧫️fixtures/🔣️.json")).unwrap();
    let world=lending["worlds"].as_array().unwrap().iter().find(|row|row["name"].as_str().unwrap_or("").starts_with("16 GB machine, the parent holds 5500")).unwrap();
    let mut policy=base["policy"].clone();policy["memory"]["maximumQuiet"]=lending["policy"]["maximumQuiet"].clone();
    let mut host=world["host"].clone();host["availableMegabytes"]=json!(4096-233);
    let now=world["nowMs"].as_u64().unwrap();
    for row in fixture["cases"].as_array().unwrap(){
        let mut ledger=world["ledger"].as_array().unwrap().clone();
        for (index,operation) in row["active"].as_array().unwrap().iter().enumerate(){
            ledger.push(json!({"id":format!("active000{index}"),"operation":operation,"jobs":1,"cpu":1,"reservedMegabytes":1536,"admittedAtMs":now-1000,"observedMegabytes":900,"priority":"interactive","pid":4300,"bootAtMs":1700000000000u64,"label":"graph-farm","holder":"showholder1","session":"other"}));
        }
        let waiters:Vec<Value>=row["waiters"].as_array().unwrap().iter().enumerate().map(|(index,item)|{
            let mut waiter=world["queue"][0].clone();waiter["session"]=item["session"].clone();waiter["arrivedAtMs"]=json!(now-1000+index as u64);
            let request=&mut waiter["request"];request["id"]=item["id"].clone();request["operation"]=item["operation"].clone();request["label"]=item["id"].clone();request["elastic"]=json!(false);request["prerequisite"]=json!(true);waiter
        }).collect();
        let result=evaluate(&policy,&host,&ledger,&waiters,now as f64,&||false).unwrap();
        for (id,expected) in row["expected"].as_object().unwrap(){
            let actual=result["decisions"].as_array().unwrap().iter().find(|value|value["id"]==id.as_str()).unwrap();
            assert_eq!(actual["verdict"],*expected,"{}:{id}",row["name"]);
        }
    }
}
