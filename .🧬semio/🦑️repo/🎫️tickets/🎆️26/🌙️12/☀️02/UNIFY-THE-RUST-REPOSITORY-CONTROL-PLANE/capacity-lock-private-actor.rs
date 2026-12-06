//! 🔒️ Private actor for cross-process capacity ledger conformance.
use semio_framework_capacity_ledger::LedgerTransaction;
use serde_json::{json, Value};
use std::io::{self, BufRead, Write};
use std::path::PathBuf;

fn main() {
    let mut args=std::env::args_os().skip(1);
    let Some(first)=args.next() else { std::process::exit(2) };
    if first=="--init" {
        let Some(root)=args.next() else { std::process::exit(2) };
        if LedgerTransaction::initialize(&PathBuf::from(root)).is_err() { std::process::exit(1); }
        return;
    }
    let root=PathBuf::from(first);
    if LedgerTransaction::try_acquire(&root).is_err() {
        println!("{}",json!({"ready":false,"error":"unknown-store"}));
        return;
    }
    println!("{}",json!({"ready":true}));
    let mut held:Option<LedgerTransaction>=None;
    let admitted=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as u64;
    for line in io::stdin().lock().lines() {
        let Ok(line)=line else { break };
        let Ok(request)=serde_json::from_str::<Value>(&line) else { break };
        let result=match request["op"].as_str().unwrap_or("") {
            "acquire" if held.is_some()=>"already-held",
            "acquire"=>match LedgerTransaction::try_acquire(&root) {
                Ok(Some(lock))=>{held=Some(lock);"acquired"},
                Ok(None)=>"busy",Err(_)=>"error",
            },
            "release" if held.is_some()=>{held=None;"released"},
            "release"=>"not-held",
            "holds"=>if held.is_some(){"held"}else{"not-held"},
            "write"=>match held.as_mut(){
                None=>"not-held",
                Some(lock)=>{let value=json!({"id":"test_grant","revision":1,"operation":"command","jobs":1,"cpu":1,"reservedMegabytes":64,"observedMegabytes":0,"pid":std::process::id(),"startMs":admitted,"bootAtMs":0,"admittedAtMs":admitted,"label":request["value"]});
                    if lock.write_grant("test_grant",value.to_string().as_bytes()).is_ok(){"written"}else{"error"}}
            },
            "exit"=>{println!("{}",json!({"result":"bye"}));break},
            _=>"invalid",
        };
        println!("{}",json!({"result":result}));
        if io::stdout().flush().is_err(){break}
    }
}
