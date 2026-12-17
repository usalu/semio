fn main() {
    let args: Vec<_> = std::env::args_os().collect();
    let root = Path::new(&args[1]);
    if args[2]=="--generate" {
        catalogues::write(root);
        return;
    }
    let now = args[2].to_str().unwrap().parse().unwrap();
    let cases: Vec<Value> = serde_json::from_slice(&std::fs::read(&args[3]).unwrap()).unwrap();
    for case in cases {
        let argv: Vec<_> = case["args"].as_array().unwrap().iter().map(|value|value.as_str().unwrap().to_owned()).collect();
        let expected = if case["pressureHistory"] == true {Some(arguments::Mode::PressureHistory)}
            else {case["json"].as_bool().map(|json|if json{arguments::Mode::Json}else{arguments::Mode::Text})};
        assert_eq!(arguments::status_arguments(&argv),expected,"{}",case["name"]);
    }
    let count = std::cell::Cell::new(0);
    let canceled = || {
        count.set(count.get() + 1);
        count.get() > 5
    };
    assert!(pressure_history::warden_pressure_history(root,now,&canceled).is_none());
    assert_eq!(pressure_history::warden_pressure_history(&root.join("missing"),now,&||false).unwrap()["checkpoints"],json!([]));
    let report = pressure_history::warden_pressure_history(root,now,&||false).unwrap();
    assert!(shape(&WARDEN,"PressureHistory",&report));
    println!("{report}");
}
