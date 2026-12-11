from pathlib import Path
import difflib
import json

root = Path.cwd()
ticket = Path(__file__).parent
gate = Path("🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🎫️gate")
child = gate / "🧒️child/🦀️.rs"
tests = gate / "🧒️child/🧪️tests/🦀️.rs"
receipt = gate / "📜️receipt/🦀️.rs"
learning = gate / "🚪️selection/learning.rs"
run = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/⌨️command/🏃️run/🦀️.rs")
changes = {}


def edit(path, old, new):
    text = changes.get(path, (root / path).read_text())
    assert text.count(old) == 1, (path, old)
    changes[path] = text.replace(old, new)


edit(child, '''    with_child(held, launch, command, |command, held| {
        start()?;
        run_admitted(command, &|| held.stop())
    })
}''', '''    run_booked_configured(held,launch,command,|_,_|Ok(()),start)
}

/// 🧷 Configures a child after verified grant projection and before its final custody check.
pub fn run_booked_configured(held:&impl HeldAdmission,launch:Launch<'_>,command:Command,
    configure:impl FnOnce(&mut Command,u64)->io::Result<()>,start:&dyn Fn()->io::Result<()>) -> Result<i32,Error> {
    with_child_configured(held,launch,command,configure,|command,held|{
        start()?;
        run_admitted(command,&||held.stop())
    })
}''')
edit(child, '''    let scope=CommandScope{held,launch};
    match scope.prepare(&mut command){
        Ok(_)=>execute(command,held).map(status).map_err(Error::Process),
        Err(ScopeError::Stopped(reason))=>Ok(status(Settlement::Stopped(reason))),
        Err(ScopeError::Child(error))=>Err(error),
    }
}''', '''    with_child_configured(held,launch,command,|_,_|Ok(()),execute)
}

fn with_child_configured<H:HeldAdmission>(held:&H,launch:Launch<'_>,mut command:Command,
    configure:impl FnOnce(&mut Command,u64)->io::Result<()>,execute:impl FnOnce(Command,&H)->io::Result<Settlement>,
)->Result<i32,Error>{
    let scope=CommandScope{held,launch};
    let ready=(||{
        let jobs=scope.prepare(&mut command)?;
        configure(&mut command,jobs).map_err(|error|ScopeError::Child(Error::Process(error)))?;
        scope.checked()?;
        Ok(())
    })();
    match ready {
        Ok(())=>execute(command,held).map(status).map_err(Error::Process),
        Err(ScopeError::Stopped(reason))=>Ok(status(Settlement::Stopped(reason))),
        Err(ScopeError::Child(error))=>Err(error),
    }
}''')
edit(child, 'held:&H,launch:Launch<\'_>,mut command:Command,execute:impl FnOnce(Command,&H)->io::Result<Settlement>,', 'held:&H,launch:Launch<\'_>,command:Command,execute:impl FnOnce(Command,&H)->io::Result<Settlement>,')

edit(receipt, 'self.execute(plan,minimum,command,policy,observe,stop,start,false).map(|(code,_)|code)', 'self.execute(plan,minimum,command,policy,observe,stop,|_,_|Ok(()),start,false).map(|(code,_)|code)')
edit(receipt, 'self.execute(plan,minimum,command,policy,observe,stop,start,true)', 'self.execute(plan,minimum,command,policy,observe,stop,|_,_|Ok(()),start,true)')
edit(receipt, '    /// 🧭️ Holds a single reservation across a tool\'s optional probe and final command.', '''    /// 🧷 Executes one configured child under the same owned receipt and settlement lifecycle.
    pub fn run_configured(self,plan:&str,minimum:Minimum,command:Command,policy:&MonitorPolicy,
        observe:&(dyn Fn(u64)->Option<HolderSample>+Sync),stop:&(dyn Fn()->Option<Stop>+Sync),
        configure:impl FnOnce(&mut Command,u64)->io::Result<()>,start:&dyn Fn()->io::Result<()>,measure:bool,
    )->Result<(i32,Option<Finished>),ExecuteError>{
        self.execute(plan,minimum,command,policy,observe,stop,configure,start,measure)
    }

    /// 🧭️ Holds a single reservation across a tool's optional probe and final command.''')
edit(receipt, '        start: &dyn Fn() -> io::Result<()>, measure: bool,\n    ) -> Result<(i32, Option<Finished>), ExecuteError> {', '        configure:impl FnOnce(&mut Command,u64)->io::Result<()>, start: &dyn Fn() -> io::Result<()>, measure: bool,\n    ) -> Result<(i32, Option<Finished>), ExecuteError> {')
edit(receipt, '''        let outcome = match &self.nominal {
            Some(nominal) => child::run_booked(&runtime,child::Launch {minimum,nominal:Some(nominal),parallel:nominal.variable>0},command,&announce),
            None => child::run_with_start(&runtime,minimum,command,&announce),
        };''', '''        let launch=child::Launch{minimum,nominal:self.nominal.as_ref(),parallel:self.nominal.as_ref().is_none_or(|value|value.variable>0)};
        let outcome=child::run_booked_configured(&runtime,launch,command,configure,&announce);''')

edit(learning, '    Child(Command),', "    Child(Command,Box<dyn FnOnce(&mut Command,u64)->io::Result<()>+'a>),")
edit(learning, 'self.learn(directory,gate,Work::Child(command),policy,observe,pressure,stop,start)', 'self.run_configured_learning(directory,gate,command,policy,observe,pressure,stop,|_,_|Ok(()),start)')
edit(learning, '    /// 📸 Measures a captured Cargo command through final settlement, using the actual child status.', '''    /// 🧷 Configures an owned child after its verified grant is bound.
    pub fn run_configured_learning(self,directory:&Path,gate:&GatePolicy,command:Command,policy:&MonitorPolicy,
        observe:&(dyn Fn(u64)->Option<HolderSample>+Sync),pressure:&(dyn Fn()->Option<bool>+Sync),
        stop:&(dyn Fn()->Option<Stop>+Sync),configure:impl FnOnce(&mut Command,u64)->io::Result<()>,
        start:&dyn Fn()->io::Result<()>,
    )->Result<(i32,bool),ExecuteError>{
        self.learn(directory,gate,Work::Child(command,Box::new(configure)),policy,observe,pressure,stop,start)
    }

    /// 📸 Measures a captured Cargo command through final settlement, using the actual child status.''')
edit(learning, 'Work::Child(command)=>self.run_with_start(command,policy,observe,stop,start).map(|code|(code,false)),', 'Work::Child(command,configure)=>self.receipt.run_configured(&self.wire_plan,self.minimum,command,policy,observe,stop,configure,start,false).map(|(code,_)|(code,false)),')
edit(learning, '''            Work::Child(command)=>{
                let (code,done)=self.receipt.run_observed(&self.wire_plan,self.minimum,command,policy,&holder,stop,&announce)?;''', '''            Work::Child(command,configure)=>{
                let (code,done)=self.receipt.run_configured(&self.wire_plan,self.minimum,command,policy,&holder,stop,configure,&announce,true)?;''')

edit(run, '''        Launch::Cargo{mut command,arguments,base,lineage}=>{
            if let Err(error)=arguments.configure(&mut command,granted.plan.jobs,granted.compiler_megabytes()) {
                if !granted.receipt.retire(&monitor).map_err(|reason|reason.to_string())? {
                    return Err(format!("{error}; Cargo capacity ownership changed during retirement"));
                }
                return Err(error.to_string());
            }
            granted.cargo_history(lineage,&base);
            command
        }''', '''        Launch::Cargo{command,arguments,base,lineage}=>{
            let memory=granted.compiler_megabytes();
            granted.cargo_history(lineage,&base);
            let (code,learned)=profile::phase("capacity.native.child",None,||granted.run_configured_learning(
                directory,gate,command,&monitor,&admission::observe_holder,&pressure,&stop,
                |command,jobs|arguments.configure(command,jobs,memory),started,
            )).map_err(|error|format!("{error:?}"))?;
            if learned {profile::mark("capacity.native.estimate-recorded",Some("run"));}
            return Ok(code);
        }''')

new_test = '''
#[test]
fn configured_child_projects_grant_and_fences_failures(){
    struct Revocable<'a>{authority:Authority<'a>,revoked:AtomicUsize}
    impl HeldAdmission for Revocable<'_>{
        fn inheritance(&self)->Inheritance<'_>{self.authority.inheritance()}
        fn observe(&self)->Option<Reservation>{
            if self.revoked.load(Ordering::Relaxed)>0 {None} else {self.authority.observe()}
        }
        fn stop(&self)->Option<Stop>{None}
    }
    let base:Vec<Value>=serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let row=base.iter().find(|row|row["expected"]=="spawn").unwrap();
    let cases:Vec<Value>=serde_json::from_str(include_str!("configured-child.json")).unwrap();
    for case in cases {
        let authority=Authority{row,plan:row["plan"].to_string(),directory:std::env::temp_dir(),observations:AtomicUsize::new(0),stops:AtomicUsize::new(0)};
        let held=Revocable{authority,revoked:AtomicUsize::new(0)};
        let minimum=Minimum{memory:row["minimum"]["memory"].as_u64().unwrap(),cpu:row["minimum"]["cpu"].as_u64().unwrap()};
        let mut launched=false;
        let result=with_child_configured(&held,Launch{minimum,nominal:None,parallel:true},Command::new("not invoked"),|command,jobs|{
            let env:std::collections::BTreeMap<_,_>=command.get_envs().collect();
            assert_eq!(env[OsStr::new("SEMIO_HOST_CAPACITY_GRANT")],Some(OsStr::new("owned-1234")));
            assert_eq!(env[OsStr::new("SEMIO_HOST_CAPACITY_PLAN")],Some(OsStr::new(&held.authority.plan)));
            assert_eq!(jobs,1);
            if case["revoke"]==true {held.revoked.store(1,Ordering::Relaxed);}
            if case["configureError"]==true {return Err(io::Error::other("configuration failed"));}
            Ok(())
        },|_,_|{launched=true;Ok(Settlement::Exited(42))});
        assert_eq!(launched,case["launched"].as_bool().unwrap(),"{case}");
        match case["result"].as_str().unwrap(){
            "exit"=>assert_eq!(result.unwrap(),42),
            "configure"=>assert!(matches!(result,Err(Error::Process(_)))),
            "revoked"=>assert!(matches!(result,Err(Error::Reservation{..}))),
            _=>panic!("invalid vector {case}"),
        }
    }
}
'''
changes[tests] = (root / tests).read_text() + new_test
fixture = gate / "🧒️child/🧪️tests/configured-child.json"
changes[fixture] = json.dumps([
    {"configureError":False,"revoke":False,"launched":True,"result":"exit"},
    {"configureError":True,"revoke":False,"launched":False,"result":"configure"},
    {"configureError":False,"revoke":True,"launched":False,"result":"revoked"},
], indent=2) + "\n"

out = []
for path, after in changes.items():
    before = (root / path).read_text() if (root / path).exists() else ""
    out.extend(difflib.unified_diff(before.splitlines(True),after.splitlines(True),fromfile="a/"+str(path) if before else "/dev/null",tofile="b/"+str(path)))
(ticket / "native-cargo-configured-receipt.patch").write_text("".join(out))
print("staged", len(changes), "files")
