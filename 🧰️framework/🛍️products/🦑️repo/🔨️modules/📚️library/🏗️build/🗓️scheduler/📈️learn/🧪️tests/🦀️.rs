//! 🧪️ Compares native job estimates against the shared retained-source fixture.
use super::*;

const NOW:u64=3_000_000_000;

fn bytes(row:&Value)->Option<Vec<u8>>{
    match row["mode"].as_str().unwrap() {
        "missing"=>None,
        "malformed"=>Some(b"{not-json".to_vec()),
        mode=>{
            let samples:Vec<_>=row["samples"].as_array().unwrap().iter().map(|sample|{
                let at=(NOW as i64-sample[0].as_i64().unwrap()) as u64;
                let mut value=json!({"atMs":at,"ratioBasisPoints":10000,"activeMilliseconds":1000});
                if !sample[1].is_null(){value["peakMegabytes"]=sample[1].clone();}
                value
            }).collect();
            let class=row["class"].as_str().unwrap();
            Some(json!({"version":1,"measure":mode,"classes":{(class):{"samples":samples}}}).to_string().into_bytes())
        }
    }
}

#[test]
fn shared_measured_and_unmeasured_scheduler_limits_match() {
    let rows:Vec<Value>=serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for row in rows {
        let class=row["class"].as_str().unwrap();
        let floor=row["floor"].as_u64().unwrap();
        let result=from_history(class,floor,bytes(&row).as_deref(),NOW).unwrap();
        assert_eq!(result.class,class,"{}",row["name"]);
        assert_eq!(result.floor_megabytes,floor,"{}",row["name"]);
        assert_eq!(result.learned_peak_megabytes,row["learned"].as_u64(),"{}",row["name"]);
        assert_eq!(result.limit_megabytes,row["limit"].as_u64().unwrap(),"{}",row["name"]);
        assert!(result.document().get("learnedPeakMegabytes").is_some()==!row["learned"].is_null());
    }
}

#[test]
fn scheduler_estimate_actor() {
    let Ok(data)=std::env::var("SEMIO_SCHEDULER_ESTIMATE_TEST")else{return;};
    let row:Value=serde_json::from_str(&data).unwrap();
    let result=from_directory(Path::new(row["directory"].as_str().unwrap()),row["class"].as_str().unwrap(),
        row["floor"].as_u64().unwrap(),NOW).unwrap();
    println!("estimate={}",result.document());
}
