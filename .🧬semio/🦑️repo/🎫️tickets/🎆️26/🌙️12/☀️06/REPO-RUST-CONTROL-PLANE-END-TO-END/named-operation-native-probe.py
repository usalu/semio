from pathlib import Path
import json
import os
import subprocess
import tempfile

repo=Path.cwd()
ticket=Path(__file__).resolve().parent
release=ticket/"🗑️generated/ia-U7YPEZ/files"
observation=repo/"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/📐️observation/🦀️.rs"
fixture=observation.parents[3]/"🚀️offload/🔬️checkout-test/🧭️replica/🧪️tests/🔣️setup.json"
toolchain=Path.home()/".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin"
link=toolchain/"lib/rustlib/aarch64-apple-darwin/bin/rust-lld"
rust=f"#[path={json.dumps(str(observation),ensure_ascii=False)}] mod worker;\n"+r'''
#![allow(dead_code)]
extern crate self as semio_framework_filesystem_workspace;
use std::io;
use std::path::Path;
use std::time::SystemTime;
#[derive(PartialEq)]
pub enum IndexedRead { Observed }
#[derive(PartialEq)]
pub struct Stamp { pub modified:Option<SystemTime>,pub directory:bool }
impl Stamp {
    pub fn physical_identity(&self)->(u64,u64) { unreachable!() }
    pub fn link_count(&self)->u64 { unreachable!() }
}
pub struct Workspace;
impl Workspace {
    pub fn new(_root:&Path)->io::Result<Self> { unreachable!() }
    pub fn root_identity(&self)->io::Result<(u64,u64)> { unreachable!() }
    pub fn entry_facts(&self,_path:&str,_stop:&dyn Fn()->bool)->io::Result<Option<Stamp>> { unreachable!() }
    pub fn observe_entry_bytes(&self,_path:&str,_max:u64,_stamp:&Stamp,_stop:&dyn Fn()->bool,_receive:&mut dyn FnMut(&[u8]))->io::Result<IndexedRead> { unreachable!() }
}

#[test]
fn exact_native_setup_record_projection() {
    use serde_json::{json, Value};
    let directory=std::env::var("SEMIO_SETUP_PROBE_ROOT").expect("probe scratch");
    let fixtures=std::env::var("SEMIO_SETUP_PROBE_FIXTURES").expect("probe vectors");
    let vectors:Value=serde_json::from_slice(&std::fs::read(fixtures).unwrap()).unwrap();
    let now=1_700_000_000_000_u64;
    let folder=Path::new(&directory);
    std::fs::write(folder.join("pool.json"),b"{}").unwrap();
    for case in vectors.as_array().unwrap() {
        let age=case["ageMs"].as_i64();
        let declared=age.map(|value|(now as i64-value) as u64);
        let write=json!({
            "version":case["version"].as_u64().unwrap_or(1),
            "origin":case["recordOrigin"].as_str().unwrap_or("g1-peer"),
            "platform":case["platform"].as_str().unwrap_or("windows"),
            "state":case["state"].as_str().unwrap_or("ready"),
            "ready":case["ready"].as_bool().unwrap_or(true),
            "refreshing":case["refreshing"].as_bool().unwrap_or(false),
            "beatMilliseconds":30000,
            "updatedMs":declared,
        });
        std::fs::write(folder.join("ready.json"),write.to_string()).unwrap();
        let row=worker::observe(folder,"g1-peer",now);
        let native=serde_json::to_value(row).unwrap();
        let held=case["recordOrigin"].is_null()&&case["version"].is_null();
        assert_eq!(native["recordUpdatedMs"].as_u64(),declared.filter(|_|held),"{}",case["id"]);
        if matches!(case["id"].as_str(),Some("boundary-fresh-replica-heartbeat"|"future")) {
            assert_eq!(native["liveness"],"ready");
        }
    }
}
'''
rust=rust.replace("#![allow(dead_code)]\n","")
assert fixture.is_file(),fixture
with tempfile.TemporaryDirectory(prefix="setup-",dir=ticket/"🗑️generated") as scratch:
 exe=Path(scratch)/"test"
 command=[str(toolchain/"bin/rustc"),"--edition=2021","--test","-Awarnings","-Cdebuginfo=0","-Zunstable-options","-Clinker-flavor=darwin-lld",f"-Clinker={link}",f"-Ldependency={release}", "--extern",f"serde={release/'libserde-840d814a47448221.rlib'}","--extern",f"serde={release/'libserde-840d814a47448221.rmeta'}","--extern",f"serde_json={release/'libserde_json-456b6909a53a04c5.rlib'}","--extern",f"serde_json={release/'libserde_json-456b6909a53a04c5.rmeta'}","-o",str(exe),"-"]
 sdk="/Library/Developer/CommandLineTools/SDKs/MacOSX26.5.sdk"
 subprocess.run(command,input=rust,text=True,env={**os.environ,"SDKROOT":sdk},check=True)
 subprocess.run([exe,"--nocapture"],env={**os.environ,"SEMIO_SETUP_PROBE_ROOT":scratch,"SEMIO_SETUP_PROBE_FIXTURES":str(fixture)},check=True)
