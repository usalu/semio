use super::{build_plan, Plan};

#[test]
fn the_build_plan_is_read_from_the_declared_background_class() {
    let schema: serde_json::Value = serde_json::from_str(include_str!("../🧬️schema/🔣️.json")).unwrap();
    let class = &schema["definitions"]["Classes"]["const"][schema["definitions"]["Roles"]["const"]["build"].as_str().unwrap()];
    let expected = Plan { nice: class["nice"].as_i64().unwrap() as i32, background: class["darwin"]["processType"] == "Background", idle_io: class["linux"]["ioSchedulingClass"] == "idle" };
    assert_eq!(build_plan(), expected);
    assert_eq!(expected, Plan { nice: 10, background: true, idle_io: true });
}

#[cfg(unix)]
#[test]
fn a_lowered_child_runs_at_the_nice_value_of_the_class_while_this_process_keeps_its_own() {
    use super::lower_build;
    use std::process::Command;
    let own = Command::new("sh").args(["-c", "ps -o ni= -p $PPID"]).output().unwrap();
    let mut child = Command::new("sh");
    child.args(["-c", "ps -o ni= -p $$"]);
    lower_build(&mut child);
    let lowered = child.output().unwrap();
    assert!(lowered.status.success());
    assert_eq!(String::from_utf8_lossy(&lowered.stdout).trim(), build_plan().nice.to_string());
    assert_ne!(String::from_utf8_lossy(&own.stdout).trim(), build_plan().nice.to_string());
}
