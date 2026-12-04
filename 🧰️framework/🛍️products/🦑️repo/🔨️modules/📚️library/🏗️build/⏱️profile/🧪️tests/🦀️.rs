use super::*;

#[test]
fn native_summary_matches_the_authored_span_vectors_and_table() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    for case in fixture["summaries"].as_array().unwrap() {
        let records = case["records"].as_array().unwrap().iter().map(|row| Frame {
            id:row["id"].as_u64().unwrap() as u32,parent:row["parent"].as_u64().unwrap() as u32,
            depth:row["depth"].as_u64().unwrap() as u32,phase:row["phase"].as_str().unwrap().into(),
            start:row["start"].as_f64().unwrap(),end:row["end"].as_f64(),detail:None,
        }).collect();
        let result = summarize(records,case["total"].as_f64().unwrap(),7,123_000.);
        assert_eq!(result.covered,case["expect"]["covered"].as_f64().unwrap());
        assert_eq!(result.uncovered,case["expect"]["uncovered"].as_f64().unwrap());
        for (row,wanted) in result.rows.iter().zip(case["expect"]["rows"].as_array().unwrap()) {
            assert_eq!(row.phase,wanted[0]);
            assert_eq!(row.depth,wanted[1].as_u64().unwrap() as u32);
            assert_eq!([row.start,row.duration,row.own], [2,3,4].map(|index| wanted[index].as_f64().unwrap()));
        }
        let mut wire = Vec::new();
        table(&result,&mut wire).unwrap();
        assert!(wire.starts_with(b"#repo-profile\tversion=1\tpid=7\tunit=ms\n#seq\tdepth\tphase\tstart\tduration\tself\tdetail\n"));
        assert!(wire.ends_with(format!("uncovered\t{:.1}\n",result.uncovered).as_bytes()));
    }
}
