use super::*;

#[test]
fn the_warm_setup_requires_an_exact_request_and_current_physical_receipt() {
    struct Scratch(std::path::PathBuf);
    impl Drop for Scratch {
        fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); }
    }

    let fixture: Value = serde_json::from_str(include_str!("native-warm-setup.json")).unwrap();
    for row in fixture["requests"].as_array().unwrap() {
        let arguments = row["args"].as_array().unwrap().iter().map(|arg| arg.as_str().unwrap().to_owned()).collect::<Vec<_>>();
        assert_eq!(selects(&arguments, "--language", &|_| None), row["accept"] == true, "{row}");
    }
    let setup = ["tools", "setup", "toolchains", "go"].map(str::to_owned);
    for row in fixture["warmScope"].as_array().unwrap() {
        let env = |name: &str| {
            assert_eq!(name, "SEMIO_TOOL_SETUP_WARM_SCOPE");
            row["value"].as_str().map(str::to_owned)
        };
        assert_eq!(selects(&setup, "--language", &env), row["accept"] == true, "{row}");
    }
    let generated = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(std::path::PathBuf::from).unwrap_or_else(std::env::temp_dir);
    let scratch = Scratch(generated.join(format!("warm-setup-{}", std::process::id())));
    fs::create_dir_all(&scratch.0).unwrap();
    let base = scratch.0.canonicalize().unwrap();
    let pins: Value = serde_json::from_str(PINS).unwrap();
    let pin = pins.pointer("/go/tool/version").unwrap().as_str().unwrap();
    for (index, row) in fixture["receipts"].as_array().unwrap().iter().enumerate() {
        let tools = base.join(index.to_string());
        fs::create_dir_all(tools.join("bin")).unwrap();
        fs::create_dir_all(tools.join("receipts")).unwrap();
        let program = tools.join("bin/go");
        fs::write(&program, "sample go").unwrap();
        let stamp = file_stamp(&Workspace::new(&tools).unwrap(), "bin/go", &|| false).unwrap();
        let now: u64 = 120_000_000;
        let age = row["ageMs"].as_i64().unwrap();
        let verified = now.checked_add_signed(-age).unwrap();
        let mut receipt = json!({"version":1,"id":"go","pin":pin,"found":pin,"location":program,"fingerprint":stamp,"verifiedAtMs":verified});
        match row["case"].as_str().unwrap() {
            "relative location" => receipt["location"] = json!("bin/go"),
            "other program" => receipt["location"] = json!(tools.join("bin/other")),
            "fingerprint" => receipt["fingerprint"] = json!("1:1"),
            "pin" => receipt["pin"] = json!("1.0.0"),
            "temporary directory" => fs::create_dir_all(tools.join("nested/.prepare-abandoned")).unwrap(),
            _ => {}
        }
        fs::write(tools.join("receipts/go.json"), receipt.to_string()).unwrap();
        let observed = read(&tools, &program, pin, now, "en", &|| false);
        assert_eq!(observed.is_some(), row["accept"] == true, "{row}");
        if let Some(report) = observed {
            assert_eq!(report.exit, 0);
            let minutes = row["minutes"].as_u64().unwrap();
            assert_eq!(report.lines, [
                "Setting up 1 pinned tool(s).".to_owned(),
                format!("go {pin} was verified {minutes} min ago and its receipt is current; not verified again. / go {pin} wurde vor {minutes} min geprüft und sein Beleg ist aktuell; wird nicht erneut geprüft."),
            ]);
        }
        assert!(read(&tools, &program, pin, now, "en", &|| true).is_none());
    }
}
