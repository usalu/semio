//! 🧪️ Verifies inherited nominal plan custody against the neutral matrix.
use super::*;

#[test]
fn carried_plan_requires_physical_authority() {
    let cases:Vec<Value>=serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for case in cases {
        let mut row=json!({"id":"owned-1234","jobs":1,"cpu":2,"retainReservation":case["retained"],"reservedMegabytes":case["booked"]});
        if !case["issued"].is_null() { row["plan"]=case["issued"].clone(); }
        let carried=(!case["carried"].is_null()).then(||case["carried"].to_string());
        assert_eq!(resolve_plan(&row,carried.as_deref()).is_ok(),case["expected"]==true,"{}",case["name"]);
    }
}

#[test]
fn only_plain_or_fixed_native_parents_with_plan_authority_are_borrowable() {
    let corpus:Value=serde_json::from_str(include_str!("borrowable-parent.json")).unwrap();
    for case in corpus["cases"].as_array().unwrap() {
        let mut grant=corpus["base"].clone();
        for (field,value) in case["patch"].as_object().unwrap() {
            if value.is_null() { grant.as_object_mut().unwrap().remove(field); } else { grant[field]=value.clone(); }
        }
        assert_eq!(borrowable_parent(&grant),case["borrowable"]==true,"{}",case["name"]);
    }
}

#[test]
fn refusals_name_their_cause() {
    let rows=[(json!({"id":"parent-1234","retainReservation":false,"jobs":1,"cpu":1,"reservedMegabytes":8}),"no authority to borrow")];
    for (row,text) in rows {
        let error=resolve_plan(&row,None).unwrap_err();
        assert_eq!(error.kind(),io::ErrorKind::InvalidData);
        assert!(error.to_string().contains(text),"{error}");
    }
}

#[test]
fn compiler_book_requires_monotonic_funded_authority() {
    let rows: Vec<Value> = serde_json::from_str(include_str!("compiler-book.json")).unwrap();
    for row in rows {
        let grant = if row["lent"] == true {
            json!({"revision": row["revision"], "lentSinceMs": 1})
        } else {
            json!({"revision": row["revision"]})
        };
        let observed = checked_revision(&grant, row["floor"].as_u64().unwrap(), row["preempted"] == true, row["funded"] == true);
        assert_eq!(observed.ok(), (row["accepted"] == true).then(|| row["revision"].as_u64().unwrap()), "{}", row["name"]);
    }
}
