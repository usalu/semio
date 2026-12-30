from pathlib import Path
import json
import os
import subprocess
import tempfile

ticket = Path(__file__).resolve().parent
root = next(p for p in ticket.parents if (p / "🧰️framework").is_dir())
base = root / "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧊️renderer/📦️kernel-runtime/🏊️kernel-pool/🛰️background-settle"
cases = json.loads((base / "retained-terminal-cases.json").read_text())
assert {row["action"] for row in cases} == {"none", "cancel-before", "cancel-after", "window", "retire", "refuse", "foreign", "duplicate"}
rustc = next(iter(Path.home().glob(".rustup/toolchains/nightly*/bin/rustc*")))
code = r'''
extern crate self as semio_renderer_wgpu_kernel_protocol;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TypedOperationResultToken { pub receiver:u32, pub operation:u64, pub generation:u64, pub sequence:u32, pub attempt:u8 }
mod host {
    #[path = "WINDOW"] pub mod window_custody;
    #[path = "CUSTODY"] pub mod operation_custody;
}
use host::{operation_custody as custody,window_custody::WindowRegistry};
use std::sync::Arc;
fn main() {
    for (index,(action,issued,live)) in CASES.iter().enumerate() {
        let instance=91_200 + index as u32;
        let owner=Arc::new(());let foreign=Arc::new(());let windows=WindowRegistry::default();
        assert!(custody::activate(instance,&owner,"app"));
        assert!(custody::birth(instance,&owner,"app",42,3));
        assert!(custody::bind_window(instance,&owner,"app",42,3,windows.issue(instance,"window").unwrap()));
        if *action=="cancel-before" { custody::cancel(instance,&owner,"app",42,3); }
        let token=TypedOperationResultToken{receiver:instance,operation:42,generation:if *action=="foreign"{4}else{3},sequence:5,attempt:2};
        let witness=custody::retained_terminal(token);
        assert_eq!(witness.is_some(),*issued,"{action}");
        if let Some(w)=witness.as_ref() {
            assert!(!w.matches(&foreign,token));
            let mut changed=token;changed.sequence+=1;assert!(!w.matches(&owner,changed));
            changed=token;changed.attempt+=1;assert!(!w.matches(&owner,changed));
        }
        match *action {
            "cancel-after"=>custody::cancel(instance,&owner,"app",42,3),
            "window"=>windows.revoke(),
            "retire"=>custody::retire(instance,&owner),
            "refuse"=>custody::refuse(instance),
            "duplicate"=>assert!(custody::retained_terminal(token).is_none()),
            _=>{}
        }
        assert_eq!(witness.as_ref().is_some_and(|w|w.matches(&owner,token)),*live,"{action}");
        drop(witness);custody::retire(instance,&owner);
    }
    println!("production custody methods passed all neutral cases");
}
'''
rows = ",".join(f'("{r["action"]}",{str(r["issued"]).lower()},{str(r["live"]).lower()})' for r in cases)
code = code.replace("WINDOW", str(base / "window-custody.rs")).replace("CUSTODY", str(base / "custody.rs")).replace("CASES", "[" + rows + "]")
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=generated) as temp:
    source = Path(temp) / "test.rs"
    binary = Path(temp) / "test"
    source.write_text(code)
    subprocess.run([str(rustc), "--edition=2021", "-Awarnings", str(source), "-o", str(binary)], check=True)
    subprocess.run([str(binary)], check=True)

background = (base / "🦀️.rs").read_text()
handoff = background[background.index("pub struct RetainedTerminalPage"):background.index("/// 📬️ What an instance")]
publication = background[background.index("#[derive(Default)]\npub struct BackgroundPublication"):background.index("/// 🧵️ The turns")]
terminals = background[background.index("fn capture_operation_terminals("):background.index("/// 📥 Retains the complete query result")]
publish = background[background.index("fn publish(instance:"):background.index("/// 🏁️ Publishes the completions")]
code = r'''
extern crate self as semio_renderer_wgpu_kernel_protocol;
extern crate self as semio_renderer_wgpu_host_base;
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct TypedOperationResultToken { pub receiver:u32,pub operation:u64,pub generation:u64,pub sequence:u32,pub attempt:u8 }
#[derive(Clone)] pub struct TypedOperationResultPage {pub token:TypedOperationResultToken,pub lane:u8,pub body:Vec<u8>}
pub fn wake_host(){}
mod host {
    #[path="WINDOW"] pub mod window_custody;
    #[path="CUSTODY"] pub mod operation_custody;
    pub mod background {
        use std::{collections::BTreeMap,sync::{Mutex,MutexGuard,OnceLock}};
        mod protocol { pub struct AppFrame; }
        pub struct Effect;
        const PUBLISHED_FRAMES_MAXIMUM:usize=256;
        __HANDOFF__
        __PUBLICATION__
        #[derive(Default)] struct Publications { rows:BTreeMap<u32,BackgroundPublication> }
        impl Publications { fn publication_mut(&mut self,instance:u32)->&mut BackgroundPublication {self.rows.entry(instance).or_default()} }
        fn publications()->MutexGuard<'static,Publications> {static P:OnceLock<Mutex<Publications>>=OnceLock::new();P.get_or_init(Default::default).lock().unwrap()}
        __TERMINALS__
        __PUBLISH__
        pub fn run() {
            use std::sync::Arc;
            use super::{operation_custody as custody,window_custody::WindowRegistry};
            let instance=91_350; let owner=Arc::new(());let windows=WindowRegistry::default();
            assert!(custody::activate(instance,&owner,"app"));assert!(custody::birth(instance,&owner,"app",42,3));
            assert!(custody::bind_window(instance,&owner,"app",42,3,windows.issue(instance,"window").unwrap()));
            let token=crate::TypedOperationResultToken{receiver:instance,operation:42,generation:3,sequence:5,attempt:2};
            publish(instance,vec![],vec![crate::TypedOperationResultPage{token,lane:9,body:vec![7,8]}],vec![],None);
            let publication=publications().rows.remove(&instance).unwrap();
            assert_eq!(publication.typed_results.len(),1);assert_eq!(publication.retained_handoffs.len(),1);
            let handoff=&publication.retained_handoffs[0];assert_eq!(handoff.page().token,token);assert_eq!(handoff.page().body,[7,8]);
            assert!(handoff.matches(&owner));windows.revoke();assert!(!handoff.matches(&owner));
            drop(publication);custody::retire(instance,&owner);
            let instance=91_351;let owner=Arc::new(());let windows=WindowRegistry::default();
            assert!(custody::activate(instance,&owner,"app"));assert!(custody::birth(instance,&owner,"app",42,3));
            assert!(custody::bind_window(instance,&owner,"app",42,3,windows.issue(instance,"window").unwrap()));
            let token=crate::TypedOperationResultToken{receiver:instance,operation:42,generation:3,sequence:5,attempt:2};
            custody::cancel(instance,&owner,"app",42,3);
            publish(instance,vec![],vec![crate::TypedOperationResultPage{token,lane:9,body:vec![9]}],vec![],None);
            let publication=publications().rows.remove(&instance).unwrap();
            assert_eq!(publication.typed_results.len(),1);assert!(publication.retained_handoffs.is_empty());
            drop(publication);custody::retire(instance,&owner);
            let instance=91_352;let owner=Arc::new(());let windows=WindowRegistry::default();
            assert!(custody::activate(instance,&owner,"app"));assert!(custody::birth(instance,&owner,"app",42,3));
            assert!(custody::bind_window(instance,&owner,"app",42,3,windows.issue(instance,"window").unwrap()));
            let token=crate::TypedOperationResultToken{receiver:instance,operation:42,generation:3,sequence:5,attempt:2};
            publish(instance,vec![],vec![crate::TypedOperationResultPage{token,lane:9,body:vec![9]},crate::TypedOperationResultPage{token,lane:10,body:vec![10]}],vec![],None);
            let publication=publications().rows.remove(&instance).unwrap();
            assert_eq!(publication.typed_results.len(),2);assert_eq!(publication.retained_handoffs.len(),1);
            assert!(!publication.retained_handoffs[0].matches(&owner));
            drop(publication);custody::retire(instance,&owner);
        }
    }
}
fn main(){host::background::run();println!("production background publication preserves and revokes its exact page handoff");}
'''
code = code.replace("WINDOW", str(base / "window-custody.rs")).replace("CUSTODY", str(base / "custody.rs"))
code = code.replace("__HANDOFF__", handoff).replace("__PUBLICATION__", publication).replace("__TERMINALS__", terminals).replace("__PUBLISH__", publish)
with tempfile.TemporaryDirectory(dir=generated) as temp:
    source = Path(temp) / "test.rs"
    binary = Path(temp) / "test"
    source.write_text(code)
    subprocess.run([str(rustc), "--edition=2021", "-Awarnings", str(source), "-o", str(binary)], check=True)
    subprocess.run([str(binary)], check=True)
