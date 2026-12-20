//! 📉️ Projects the current admission and warden observations into the bounded status response.

use serde_json::{Value,json};

pub(super) fn project(snapshot:&Value,disk:&Value,warden:&Value,now:u64,maximum_age:u64)->Value {
    let host=&snapshot["host"];
    let evaluation=&snapshot["evaluation"];
    let sampled=host["atMs"].as_u64().unwrap_or_default();
    let count=|key:&str|snapshot[key].as_array().map_or(0,Vec::len);
    let disk=disk.as_object().map(|_|json!({
        "atMs":disk["atMs"], "enabled":disk["enabled"], "level":disk["level"],
        "freeBytes":disk["volume"]["freeBytes"]
    }));
    let warden=warden.as_object().map(|_|json!({
        "atMs":warden["atMs"], "level":warden["level"], "mode":warden["mode"]
    }));
    json!({
        "version":1, "sampleAtMs":sampled, "sampleAgeMs":now.saturating_sub(sampled),
        "sampleFresh":now.checked_sub(sampled).is_some_and(|age|age<=maximum_age),
        "counters":host["counters"], "cores":host["cores"], "load":host["load"], "pressure":host["pressure"],
        "totalMegabytes":host["totalMegabytes"], "availableMegabytes":host["availableMegabytes"],
        "floorMegabytes":evaluation["floorMegabytes"], "headroomMegabytes":evaluation["headroomMegabytes"],
        "runningGrants":count("grants"), "waitingRequests":count("waiters"), "disk":disk, "warden":warden
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn summary_projects_only_the_current_capacity_sample() {
        let schema:Value=serde_json::from_str(include_str!("🧬️schema/🔣️.json")).unwrap();
        let cases:Value=serde_json::from_str(include_str!("🧪️tests/🔣️.json")).unwrap();
        for case in cases.as_array().unwrap() {
            let actual=project(&case["source"],&case["disk"],&case["warden"],
                case["now"].as_u64().unwrap(),case["maximumAge"].as_u64().unwrap());
            assert_eq!(actual,case["expected"],"{}",case["name"]);
            assert!(crate::session_store::validates(&actual,&schema,&schema),"{}",case["name"]);
            assert!(serde_json::to_vec(&actual).unwrap().len()<1024);
        }
    }
}
