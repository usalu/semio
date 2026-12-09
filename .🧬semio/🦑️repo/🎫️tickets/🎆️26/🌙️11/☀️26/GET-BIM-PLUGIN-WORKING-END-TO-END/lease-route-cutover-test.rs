#[test]
fn lease_command_is_disjoint_from_collection() {
    for row in fixture("lease-route.json")["cases"].as_array().unwrap() {
        let args: Vec<String> = row["args"].as_array().unwrap().iter().map(|value| value.as_str().unwrap().to_owned()).collect();
        let actual = match parse(&args) { None => "unclaimed", Some(Err(())) => "refuse", Some(Ok(request)) if request.lease => "lease", Some(Ok(_)) => "collect" };
        assert_eq!(actual, row["route"].as_str().unwrap(), "{row}");
    }
}

