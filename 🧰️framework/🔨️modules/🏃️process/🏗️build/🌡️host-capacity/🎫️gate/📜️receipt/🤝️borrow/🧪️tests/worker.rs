use super::*;

fn plan(executable: &Path) -> Launch<'_> {
    Launch {
        executable, worker: "fixture-worker", directory: Path::new("held-ledger"),
        parent: "parent-1234", plan: "verified-plan",
        directory_env: "SEMIO_BOUND_LEDGER_FIXTURE", grant_env: "SEMIO_BOUND_GRANT_FIXTURE", plan_env: "SEMIO_BOUND_PLAN_FIXTURE",
    }
}

#[test]
fn the_exact_bound_child_overrides_ambient_values() {
    let fixture = std::env::var_os("SEMIO_SUPPLEMENT_WORKER_FIXTURE");
    let executable = fixture.as_ref().map(std::path::PathBuf::from).unwrap_or_else(|| std::env::current_exe().unwrap());
    let mut command = plan(&executable).command("unit-1234", 700).unwrap();
    assert_eq!(command.get_args().collect::<Vec<_>>(), ["fixture-worker", "unit-1234", "700", "0"]);
    let values = command.get_envs().map(|(key, value)| (key.to_str().unwrap(), value.unwrap().to_str().unwrap())).collect::<std::collections::BTreeMap<_, _>>();
    assert_eq!(values, std::collections::BTreeMap::from([
        ("SEMIO_BOUND_LEDGER_FIXTURE", "held-ledger"),
        ("SEMIO_BOUND_GRANT_FIXTURE", "parent-1234"),
        ("SEMIO_BOUND_PLAN_FIXTURE", "verified-plan"),
    ]));
    if fixture.is_some() {
        let output = command.output().unwrap();
        assert!(output.status.success(), "{:?}", output);
        assert_eq!(output.stdout, b"held worker input\n");
    }
}

#[test]
fn the_worker_cannot_target_its_parent_or_request_a_zero_booking() {
    let plan = plan(Path::new("unused"));
    assert!(plan.command("parent-1234", 700).is_err());
    assert!(plan.command("unit-1234", 0).is_err());
    assert!(plan.command("../unit-1234", 700).is_err());
}
