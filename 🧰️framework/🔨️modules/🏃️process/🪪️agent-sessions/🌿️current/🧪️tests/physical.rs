//! 🧪️ Exposes the normal native session selection to the independent physical runner.
use semio_framework_agent_sessions::scheduled_session;
use serde_json::{json,Value};
use std::path::Path;

#[test]
fn scheduled_session_probe_fixture() {
    let Ok(data)=std::env::var("SEMIO_SCHEDULED_SESSION_PROBE") else{return;};
    let subject:Value=serde_json::from_str(&data).unwrap();
    let cwd=Path::new(subject["cwd"].as_str().unwrap());
    let environment=|key:&str|subject["environment"][key].as_str().map(str::to_owned);
    let first=scheduled_session(cwd,&environment,|program|std::process::Command::new(program)).unwrap();
    if subject["repeatAfterRemoval"]==true {
        let registry=Path::new(subject["environment"]["SEMIO_AGENT_SESSION_DIRECTORY"].as_str().unwrap());
        let (tree,id)=first.address.split_once('.').unwrap();
        std::fs::remove_file(registry.join(tree).join(format!("{id}.json"))).unwrap();
        assert_eq!(first,scheduled_session(cwd,&environment,|program|std::process::Command::new(program)).unwrap());
    }
    let (variable,address)=first.child_environment();
    println!("scheduled-session={}",json!({"agentId":first.agent_id,"address":first.address,
        "weight":first.weight,"environment":{(variable):address}}));
}
