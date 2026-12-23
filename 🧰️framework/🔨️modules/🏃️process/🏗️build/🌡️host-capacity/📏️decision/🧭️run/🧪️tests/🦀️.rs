//! 🧪️ Compares native requests and tool plans against the retained public preparer.
use super::*;

fn policy() -> Policy {
    Policy::from_build_policy(include_bytes!("../../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json")).unwrap()
}

fn label(error: &Error) -> &str {
    match error {
        Error::Deferred => "deferred",
        Error::InvalidUnit => "invalid-unit",
        Error::NoCommand => "no-command",
        Error::Positive(flag) => flag.trim_start_matches('-'),
        Error::InteractiveMemory => "interactive-memory",
        Error::ElasticSpeculativeMemory => "elastic-memory",
        Error::UnknownOperation(_) => "unknown-operation",
        Error::UnknownClass(_) => "unknown-class",
        Error::InvalidRequest(_) => "request-bounds",
        _ => panic!("{error}"),
    }
}

#[test]
fn capacity_run_requests_match_the_retained_public_preparation() {
    let policy = policy();
    let cases: Vec<Value> = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let expected: Value = serde_json::from_str(include_str!("prepared.json")).unwrap();
    let cwd = std::env::temp_dir().join("capacity cwd – literal");
    for row in cases {
        let name = row["name"].as_str().unwrap();
        let args = row["args"].as_array().unwrap().iter().map(|arg| OsString::from(arg.as_str().unwrap())).collect::<Vec<_>>();
        let priority = row["priority"].as_str().map(OsStr::new);
        match prepare(&args, &cwd, "fixture-1234", priority, &policy) {
            Err(error) => assert_eq!(row["expect"], label(&error), "{name}: {error}"),
            Ok(prepared) => {
                let proof = &expected[name];
                assert_eq!(row["expect"], "request", "{name}");
                assert_eq!(prepared.cwd(), cwd);
                let actual = prepared.argv().iter().map(|item| item.to_str().unwrap()).collect::<Vec<_>>();
                assert_eq!(serde_json::to_value(actual).unwrap(), proof["argv"], "{name}");
                assert_eq!(serde_json::from_str::<Value>(&prepared.request.wire().unwrap()).unwrap(), proof["request"], "{name}");
                let plan = prepared.request.plan(row["total"].as_u64().unwrap(), row["grantedJobs"].as_u64().unwrap(), &policy).unwrap();
                assert_eq!(serde_json::from_str::<Value>(&plan.wire().unwrap()).unwrap(), proof["plan"], "{name}");
                if prepared.unit_sized {
                    let boundary=args.iter().position(|word|word=="--").unwrap();
                    assert_eq!(explicit_memory(&args[..boundary]),None);
                }
                let fresh = matches!(prepared.reservation, ReservationMode::Exact {requires_fresh:true, ..});
                assert_eq!(fresh, proof["authority"] == "fresh", "{name}");
                assert!(prepared.request.plan(16384, 0, &policy).is_err());
                assert!(prepared.request.plan(16384, prepared.request.preferred_jobs + 1, &policy).is_err());
            }
        }
    }
}

#[test]
fn cross_platform_command_argv_and_working_directory_are_os_values() {
    #[cfg(unix)]
    let literal = {
        use std::os::unix::ffi::OsStringExt;
        OsString::from_vec(vec![b'x', 0x80])
    };
    #[cfg(windows)]
    let literal = {
        use std::os::windows::ffi::OsStringExt;
        OsString::from_wide(&[b'x' as u16, 0xd800])
    };
    let args = [OsString::from("--"), OsString::from("valid-tool"), literal.clone(), OsString::new()];
    let cwd = std::env::temp_dir().join(literal);
    let output = prepare(&args, &cwd, "fixture-1234", None, &policy()).unwrap();
    let command = output.command();
    assert_eq!(command.get_current_dir(), Some(cwd.as_path()));
    assert_eq!(command.get_program(), OsStr::new("valid-tool"));
    assert_eq!(command.get_args().collect::<Vec<_>>(), args[2..].iter().map(OsString::as_os_str).collect::<Vec<_>>());
}

#[test]
fn invalid_policy_or_noncanonical_gate_identity_is_refused() {
    assert!(matches!(Policy::from_build_policy(b"[]"), Err(Error::InvalidPolicy(_))));
    assert!(matches!(Policy::from_host_policy(b"{}"), Err(Error::InvalidPolicy(_))));
    assert!(matches!(prepare(&["--".into(), "true".into()], Path::new("."), "../foreign", None, &policy()), Err(Error::InvalidRequest(_))));
}

#[test]
fn request_faults_use_the_selected_language(){
    assert_eq!(Error::InvalidUnit.usage_message("en").as_deref(),Some("Capacity option --unit requires <crate>|<target>|<final|library>"));
    assert_eq!(Error::Positive("--cpu").usage_message("de").as_deref(),Some("Die Kapazitätsoption --cpu erwartet eine positive ganze Zahl."));
    assert!(Error::NoCommand.usage_message("fr").is_none());
    assert!(Error::Deferred.usage_message("en").is_none());
}

#[test]
fn syntax_faults_are_resolved_before_admission_policy_or_telemetry(){
    let cases: Vec<Value> = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    for case in cases {
        let args:Vec<_>=serde_json::from_value::<Vec<String>>(case["args"].clone()).unwrap().into_iter().map(OsString::from).collect();
        let parsed=RunArguments::parse(&args);
        match case["expect"].as_str().unwrap(){
            "request" | "unknown-operation" | "request-bounds"=>assert!(parsed.is_ok(),"{}",case["name"]),
            expected=>assert_eq!(parsed.err().as_ref().map(label),Some(expected),"{}",case["name"]),
        }
    }
}

#[test]
fn registered_fixed_tools_keep_their_own_command_and_policy_booking(){
    let policy=policy();
    let cases:Vec<Value>=serde_json::from_str(include_str!("fixed-tools.json")).unwrap();
    let mut command=Command::new("go");
    command.arg("version").current_dir(std::env::temp_dir()).env_clear().env("A","B");
    for row in cases{
        let operation=row["operation"].as_str().unwrap();
        let kind=row["kind"].as_str().unwrap();
        assert_eq!(policy.accepts_fixed_tool(operation,kind),!row["result"].is_null());
        if row["result"].is_null(){continue;}
        let request=policy.fixed_tool("fixture-tool",operation,kind,row["priority"].as_str().map(OsStr::new),row["total"].as_u64().unwrap_or(65536)).unwrap();
        let prepared=Prepared::for_tool(request,&command).unwrap();
        let actual:Value=serde_json::from_str(&prepared.request.wire().unwrap()).unwrap();
        assert_eq!(actual["fixedMegabytes"],row["fixed"]);
        assert_eq!(actual["cpuPerJob"],row["cpu"]);
        assert_eq!(actual["priority"],row["result"]);
        assert_eq!(actual["minimumMegabytes"],row["minimum"]);
        assert_eq!(actual["prerequisite"]==true,row["prerequisite"]==true);
        assert_eq!(prepared.argv(),[OsString::from("go"),OsString::from("version")]);
        assert_eq!(prepared.cwd(),std::env::temp_dir());
        assert_eq!(prepared.reservation,ReservationMode::Policy);
    }
}

#[test]
fn fresh_cargo_requests_and_nominal_plans_match_the_public_gate() {
    let policy=policy();
    let fixture:Value=serde_json::from_str(include_str!("cargo-tools.json")).unwrap();
    for row in fixture["cases"].as_array().unwrap() {
        let expected=&row["expected"];
        let total=row["totalMegabytes"].as_u64().unwrap();
        let words:Vec<String>=serde_json::from_value(row["args"].clone()).unwrap();
        let jobs=cargo::preferred_jobs(&words,row["environment"]["CARGO_BUILD_JOBS"].as_str(),row["cores"].as_u64().unwrap());
        let id=expected["base"]["id"].as_str().unwrap();
        let priority=row["environment"][Policy::priority_environment()].as_str().map(OsStr::new);
        let sized=policy.size_cargo(id,priority,total,jobs,expected["learned"]["ratioBasisPoints"].as_u64().unwrap(),
            expected["learned"]["rampMilliseconds"].as_u64().unwrap(),expected["measured"]==true,cargo::unit_megabytes(&cargo::lineage(&words).unwrap()),cargo::reduced_start(&cargo::lineage(&words).unwrap())).unwrap();
        assert_eq!(serde_json::from_str::<Value>(&sized.base.wire().unwrap()).unwrap(),expected["base"],"{}",row["id"]);
        assert_eq!(serde_json::from_str::<Value>(&sized.request.wire().unwrap()).unwrap(),expected["request"],"{}",row["id"]);
        for (key,jobs) in [("one",1),("preferred",sized.request.preferred_jobs)] {
            let plan=sized.request.plan(total,jobs,&policy).unwrap();
            assert_eq!(serde_json::from_str::<Value>(&plan.wire().unwrap()).unwrap(),expected[key],"{}",row["id"]);
        }
    }
}

#[test]
fn a_cargo_request_requires_only_its_first_unit() {
    let policy=policy();
    let cases:Value=serde_json::from_str(include_str!("../../../🧪️tests/🦀️cargo-grant/🧫️fixtures/reduced-start.json")).unwrap();
    for row in cases["cases"].as_array().unwrap() {
        let words:Vec<String>=vec![row["subcommand"].as_str().unwrap().to_owned(),"-p".into(),"demo".into(),"-j1".into()];
        let lineage=cargo::lineage(&words).unwrap();
        let unit=cargo::unit_megabytes(&lineage);
        let mut policy_document=policy.document().clone();
        policy_document["operations"].as_array_mut().unwrap().iter_mut().filter(|row|row["name"]=="cargo").for_each(|operation|{operation["fixedMegabytes"]=row["fixedMegabytes"].clone();});
        policy_document["kinds"]["build"]["megabytes"]=row["declaredPerJobMegabytes"].clone();
        let sized=Policy::from_document(policy_document).unwrap().size_cargo("reduced-1234",None,16384,1,10000,60000,false,unit,cargo::reduced_start(&lineage)).unwrap();
        let wire:Value=serde_json::from_str(&sized.request.wire().unwrap()).unwrap();
        let expected=&row["expected"];
        assert_eq!(wire["perJobMegabytes"],expected["perJobMegabytes"],"{}",row["name"]);
        assert_eq!(wire["minimumMegabytes"],expected["minimumMegabytes"],"{}",row["name"]);
        assert!(wire.get("floorMegabytes").is_none(),"{}",row["name"]);
        assert_eq!(sized.request.minimum_booking().unwrap(),expected["minimumMegabytes"].as_u64().unwrap(),"{}",row["name"]);
    }
}

#[test]
fn a_check_unit_is_charged_the_learned_subcommand_unit_and_every_other_subcommand_the_typical_one() {
    let policy=policy();
    let price=|args:&[&str]|{
        let words:Vec<String>=args.iter().map(|word|word.to_string()).collect();
        let jobs=cargo::preferred_jobs(&words,None,10);
        policy.size_cargo("unit-price-1",None,16384,jobs,3000,60000,false,cargo::unit_megabytes(&cargo::lineage(&words).unwrap()),cargo::reduced_start(&cargo::lineage(&words).unwrap())).unwrap().request.per_job_megabytes
    };
    let (check,typical)=(cargo::unit_megabytes(&["cargo".to_owned(),"cargo:check".to_owned()]),cargo::typical_megabytes());
    assert!(check<typical);
    assert_eq!(price(&["check","-p","demo","-j4"]),check);
    for subcommand in ["build","test","clippy"] { assert_eq!(price(&[subcommand,"-p","demo","-j4"]),typical,"{subcommand}"); }
    assert_eq!(cargo::unit_megabytes(&["cargo".to_owned()]),typical);
}

#[test]
fn supplemental_requests_match_the_compiler_booking() {
    let cases: Value = serde_json::from_str(include_str!("growth-requests.json")).unwrap();
    for row in cases.as_array().unwrap() {
        let extra = row["extra"].as_u64().unwrap();
        let floor = row["floor"].as_u64().unwrap();
        let result = Request::supplemental("growth-1234", row["parent"].as_str(), extra, floor);
        if row["invalid"] == true {
            assert!(result.is_err(), "{row}");
            continue;
        }
        let request = result.unwrap();
        let wire: Value = serde_json::from_str(&request.wire().unwrap()).unwrap();
        assert_eq!(wire["label"], row["label"]);
        assert_eq!(wire["operation"], "cargo-growth");
        assert_eq!(wire["fixedMegabytes"], extra);
        assert_eq!(wire["perJobMegabytes"], 0);
        assert_eq!(wire["minimumMegabytes"].as_u64(), (floor > 0).then_some(extra));
        assert_eq!(wire["floorMegabytes"].as_u64(), (floor > 0).then_some(floor));
        assert_eq!(request.minimum_booking().unwrap(), if floor > 0 { floor } else { extra });
    }
}

#[test]
fn queued_since_is_carried_to_the_wire_and_a_future_time_is_refused() {
    let policy = policy();
    let cwd = std::env::temp_dir();
    let args = |extra: &str| ["--memory=1024", extra, "--", "tool"].map(OsString::from).to_vec();
    let plain = prepare(&args("--cpu=1"), &cwd, "fixture-1234", None, &policy).unwrap();
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as u64;
    let recent = now - 1000;
    let again = prepare(&args(&format!("--queued-since={recent}")), &cwd, "fixture-1234", None, &policy).unwrap();
    let wire = |prepared: &Prepared| serde_json::from_str::<Value>(&prepared.request.wire().unwrap()).unwrap();
    assert!(wire(&plain).get("queuedSinceMs").is_none());
    let mut expected = wire(&plain);
    expected["queuedSinceMs"] = recent.into();
    assert_eq!(wire(&again), expected);
    assert_eq!(prepare(&args("--queued-since=99999999999999"), &cwd, "fixture-1234", None, &policy).err(), Some(Error::Positive("--queued-since")));
    assert_eq!(prepare(&args("--queued-since=0"), &cwd, "fixture-1234", None, &policy).err(), Some(Error::Positive("--queued-since")));
}

#[test]
fn graph_plan_bookings_accept_only_what_the_sizing_allows() {
    let policy = policy();
    let cases: Vec<Value> = serde_json::from_str(include_str!("graph-paid.json")).unwrap();
    for row in cases {
        let name = row["name"].as_str().unwrap();
        let amount = |key: &str| row[key].as_u64();
        let accepted = Request::graph_plan("graph-1234", GraphPlanSizing {
            wanted_megabytes: amount("asked").unwrap(), minimum_megabytes: amount("minimum"), floor_megabytes: amount("floor"),
            queued_since_ms: amount("since"), expected_milliseconds: amount("expectedMs"),
        }).and_then(|request| {
            if let Some(label) = row.get("label") {
                assert_eq!(&serde_json::from_str::<Value>(&request.wire()?).unwrap()["label"], label, "{name}");
            }
            assert_eq!(request.minimum_booking()?, amount("floor").or(amount("minimum")).or(amount("asked")).unwrap(), "{name}");
            request.graph_plan_booking(16384, amount("paid").unwrap(), &policy)
        }).is_ok();
        assert_eq!(accepted, row["accepted"], "{name}");
    }
}

#[test]
fn run_operations_carry_the_reduced_start_of_the_policy_and_only_below_their_booking() {
    let policy = policy();
    for operation in ["run", "run-many", "affected"] {
        let request = policy.request("fixture-1234", operation, None, 1).unwrap();
        assert_eq!(request.minimum_megabytes, Some(2304), "{operation}");
        assert_eq!(request.booking(1).unwrap(), 3584, "{operation}");
        let wire: Value = serde_json::from_str(&request.wire().unwrap()).unwrap();
        assert_eq!(wire["minimumMegabytes"], 2304, "{operation}");
    }
    assert_eq!(policy.request("fixture-1234", "cargo", None, 1).unwrap().minimum_megabytes, None);
}

#[test]
fn a_cargo_request_carries_the_duration_its_class_learned_so_the_head_of_the_line_can_name_a_shadow() {
    let policy=policy();
    let words:Vec<String>=vec!["check".into(),"-p".into(),"demo".into(),"-j1".into()];
    let lineage=cargo::lineage(&words).unwrap();
    let sized=policy.size_cargo("expected-1234",None,16384,1,10000,60000,false,cargo::unit_megabytes(&lineage),cargo::reduced_start(&lineage)).unwrap();
    let plain:Value=serde_json::from_str(&sized.request.wire().unwrap()).unwrap();
    assert!(plain.get("expectedMilliseconds").is_none(),"an unlearned class names no duration");
    let learned:Value=serde_json::from_str(&sized.request.clone().expecting(Some(95_000)).wire().unwrap()).unwrap();
    assert_eq!(learned["expectedMilliseconds"],95_000);
    assert_eq!(learned["rampMilliseconds"],plain["rampMilliseconds"]);
}

/// 🏷️ The class and pausable flags of `capacity run` against the shared vectors (the TypeScript command reads the same flags).
/// @see ./class-flags.json
#[test]
fn class_and_pausable_flags_equal_the_shared_vectors() {
    let policy = policy();
    let cases: Vec<Value> = serde_json::from_str(include_str!("class-flags.json")).unwrap();
    let cwd = std::env::temp_dir().join("capacity cwd");
    for row in cases {
        let name = row["name"].as_str().unwrap();
        let args = row["args"].as_array().unwrap().iter().map(|arg| OsString::from(arg.as_str().unwrap())).collect::<Vec<_>>();
        let priority = row["priority"].as_str().map(OsStr::new);
        match prepare(&args, &cwd, "fixture-1234", priority, &policy) {
            Err(error) => {
                assert_eq!(row["error"], label(&error), "{name}");
                for language in ["en", "de"] { assert_eq!(row["message"][language], error.usage_message(language).unwrap(), "{name}"); }
            }
            Ok(prepared) => {
                let wire: Value = serde_json::from_str(&prepared.request.wire().unwrap()).unwrap();
                assert_eq!(row["expect"]["priority"], wire["priority"], "{name}");
                assert_eq!(row["expect"]["pausable"].as_bool().unwrap(), wire["pausable"].as_bool().unwrap_or(false), "{name}");
                assert_eq!(row["expect"]["elastic"].as_bool().unwrap_or(false), wire["elastic"].as_bool().unwrap_or(false), "{name}");
                if wire["elastic"]==true { assert_eq!(wire["minimumMegabytes"], 2048); assert_eq!(wire["perJobMegabytes"], 2048); }
            }
        }
    }
}

#[test]
fn reshaped_requests_equal_the_vectors_of_the_python_oracle() {
    let rows: Vec<Value> = serde_json::from_str(include_str!("../../../🧶️reshape/🧪️tests/🧬️vectors.json")).unwrap();
    let field = |row: &Value, name: &str| row[name].as_u64();
    for row in rows {
        let name = row["name"].as_str().unwrap();
        let shape = |value: &Value| {
            let mut request = Request::supplemental("reshapevector1", None, 1, 1).unwrap();
            request.minimum_jobs = field(value, "minimumJobs").unwrap();
            request.preferred_jobs = field(value, "preferredJobs").unwrap();
            request.fixed_megabytes = field(value, "fixedMegabytes").unwrap();
            request.per_job_megabytes = field(value, "perJobMegabytes").unwrap();
            request.minimum_megabytes = field(value, "minimumMegabytes");
            request.floor = field(value, "floorMegabytes");
            request
        };
        let actual = shape(&row["request"]).reshaped(row["limit"].as_u64().unwrap(), row["hard"].as_u64().unwrap());
        match (&row["expected"], actual) {
            (Value::Null, None) => {}
            (expected, Some(actual)) => {
                let expected = shape(expected);
                assert_eq!((actual.minimum_jobs, actual.preferred_jobs, actual.fixed_megabytes, actual.per_job_megabytes, actual.minimum_megabytes, actual.floor),
                    (expected.minimum_jobs, expected.preferred_jobs, expected.fixed_megabytes, expected.per_job_megabytes, expected.minimum_megabytes, expected.floor), "{name}");
            }
            (expected, actual) => panic!("{name}: expected {expected}, got {:?}", actual.map(|row| row.fixed_megabytes)),
        }
    }
}

#[test]
fn a_cargo_request_larger_than_the_host_is_shaped_to_it_and_never_refused() {
    let policy = policy();
    for total in [4096_u64, 8192, 16384] {
        let request = policy.size_cargo("shapecargo0001", None, total, 8, 10_000, 1000, false, 64_000, 512).unwrap().request;
        assert!(request.booking(request.minimum_jobs).unwrap() <= policy.limit(total), "{total}: {:?}", request.booking(request.minimum_jobs));
        assert!(request.minimum_booking().unwrap() <= policy.limit(total), "{total}");
    }
}

#[test]
fn an_offloaded_cargo_request_books_the_orchestrator_and_a_wrapper_per_job_in_one_job() {
    let policy=policy();
    let cases:Value=serde_json::from_str(include_str!("../../../🦀️cargo-grant/🧪️tests/🛰️offload-grant/🧫️cases.json")).unwrap();
    let declared=policy.document()["operations"].as_array().unwrap().iter().find(|row|row["name"]=="cargo").unwrap()["fixedMegabytes"].as_u64().unwrap();
    let orchestration=cargo::orchestration_floor(declared,None);
    let mut offloaded=0;
    for row in cases["cases"].as_array().unwrap() {
        let words:Vec<String>=serde_json::from_value(row["arguments"].clone()).unwrap();
        let slots=row["environment"][cargo::fleet_slots_variable()].as_str();
        let sized=policy.offloaded_cargo("offload-1234",None,&words,slots,row["cores"].as_u64().unwrap());
        let Some(grant)=cargo::offload_grant(&words,slots,row["cores"].as_u64().unwrap(),orchestration) else {
            assert!(sized.is_none(),"{}",row["name"]);
            continue;
        };
        offloaded+=1;
        let sized=sized.expect("an offloadable ask is sized");
        let wire:Value=serde_json::from_str(&sized.request.wire().unwrap()).unwrap();
        let whole=orchestration+grant.jobs*grant.per_job_megabytes;
        let least=orchestration+grant.jobs.min(cargo::offload_minimum_jobs())*grant.per_job_megabytes;
        assert_eq!((wire["minimumJobs"].as_u64(),wire["preferredJobs"].as_u64(),wire["perJobMegabytes"].as_u64(),wire["fixedMegabytes"].as_u64()),(Some(1),Some(1),Some(0),Some(whole)),"{}",row["name"]);
        assert_eq!(wire["minimumMegabytes"].as_u64(),(least<whole).then_some(least),"{}",row["name"]);
        assert_eq!(sized.request.offload_jobs(whole),Some(grant.jobs),"{}",row["name"]);
        assert_eq!(sized.request.offload_jobs(least),Some(grant.jobs.min(cargo::offload_minimum_jobs())),"{}",row["name"]);
        assert!(sized.request.offload().is_some()&&sized.base.offload()==sized.request.offload(),"{}",row["name"]);
    }
    assert!(offloaded>=5);
}
