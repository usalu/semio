//! 🧪️ Exercises the physical scheduler writer from independent tickets and a lost runner process.
use semio_framework_repo_cli::repo_cli::test_seam::scheduler::{policy,store,ticket::*};
use serde_json::{json,Value};
use std::{fs,path::{Path,PathBuf},process::Command,sync::atomic::{AtomicBool,AtomicUsize,Ordering},time::{Duration,Instant}};

const DEADLINE:Duration=Duration::from_secs(8);
const RUNNER:&str="SEMIO_TEST_SCHEDULER_LOST_RUNNER";

struct Scratch(PathBuf);
impl Scratch {
    fn new(name:&str)->Self {
        let parent=std::env::var_os("SEMIO_TEST_ARTIFACT_DIR").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
        let root=parent.join(format!("sched-{name}-{}",std::process::id()));
        fs::create_dir_all(&root).unwrap();
        Self(root)
    }
}
impl Drop for Scratch{fn drop(&mut self){let _=fs::remove_dir_all(&self.0);}}

fn request(id:&str)->TicketRequest{
    TicketRequest::parse(&json!({"id":id,"key":"same-physical-call","agent":"a","workspace":"native-test","class":"test","priority":"agent",
        "depth":0,"estimate":{"class":"native-test","floorMegabytes":32,"limitMegabytes":32}}).to_string()).unwrap()
}

fn environment(root:&Path,key:&str)->Option<String>{
    if key=="SEMIO_HOST_CAPACITY_DIRECTORY" {Some(root.join("host").to_str().unwrap().into())}
    else {std::env::var(key).ok()}
}

fn pause(check:impl Fn()->bool) {
    let expires=Instant::now()+DEADLINE;
    while !check(){assert!(Instant::now()<expires,"scheduler coordination expired");std::thread::sleep(Duration::from_millis(10));}
}

fn cases()->Vec<Value>{serde_json::from_str(include_str!("lifecycle.json")).unwrap()}
fn neutral(name:&str)->Value{cases().into_iter().find(|row|row["kind"]==name).unwrap()}

#[test]
fn shared_failure_keeps_owner_code_while_cancelled_watcher_preserves_work() {
    for name in ["shared","cancelled"] {
        let expectation=neutral(name);
        let scratch=Scratch::new(name);
        let root=&scratch.0;
        let gate=root.join("sched");
        let environment=|key:&str|environment(root,key);
        let started=AtomicBool::new(false);
        let watched=AtomicBool::new(false);
        let watcher_done=AtomicBool::new(false);
        let became_cancelled=AtomicBool::new(false);
        let owner_calls=AtomicUsize::new(0);
        std::thread::scope(|scope|{
            let owner=scope.spawn(||run_ticket(&gate,&environment,request("owner"),TicketPorts{cancelled:&||false,notice:&|_|{}},|work|{
                owner_calls.fetch_add(1,Ordering::Relaxed);
                assert_eq!(work.job_id,"owner");
                assert_eq!(work.reserve_megabytes,32);
                (work.progress)(Progress {phase:"real work".into(),done:1,total:2});
                started.store(true,Ordering::Release);
                pause(||if name=="cancelled"{watcher_done.load(Ordering::Acquire)}else{watched.load(Ordering::Acquire)});
                became_cancelled.store((work.cancelled)(),Ordering::Release);
                Ok(WorkDone{completion:Completion::from_exit(Exit::Failed),value:7})
            }));
            pause(||started.load(Ordering::Acquire));
            let watcher=run_ticket(&gate,&environment,request("watcher"),TicketPorts{
                cancelled:&||name=="cancelled"&&watched.load(Ordering::Acquire),
                notice:&|notice|if matches!(notice,Notice::Watching(Some(Progress {ref phase,..})) if phase=="real work"){watched.store(true,Ordering::Release)}
            },|_|->std::io::Result<WorkDone<()>>{panic!("watcher ran peer work")}).unwrap();
            watcher_done.store(true,Ordering::Release);
            assert_eq!(watcher.exit.as_str(),expectation["exit"]);
            assert_eq!(watcher.shared,expectation["shared"]==true);
            assert!(watcher.value.is_none());
            let owner=owner.join().unwrap().unwrap();
            assert_eq!(owner.value,Some(7));
            assert_eq!(owner.exit,Exit::Failed);
            assert!(!owner.shared);
        });
        assert!(!became_cancelled.load(Ordering::Acquire));
        assert_eq!(owner_calls.load(Ordering::Relaxed) as u64,expectation["ownerRuns"]);
        let state=store::load(&gate).unwrap();
        assert!(state["jobs"].as_object().unwrap().is_empty());
        if name=="cancelled" {assert_eq!(state["finished"][0]["cancelledTickets"],json!(["watcher"]));}
    }
}

#[test]
fn dead_runner_fixture() {
    let Some(root)=std::env::var_os(RUNNER).map(PathBuf::from) else {return;};
    run_ticket(&root.join("sched"),&|key|environment(&root,key),request("lost-owner"),
        TicketPorts{cancelled:&||false,notice:&|_|{}},|_|{
            fs::write(root.join("ready"),"owned")?;
            std::thread::sleep(Duration::from_secs(30));
            Ok(WorkDone {completion:Completion::from_exit(Exit::Failed),value:0})
        }).unwrap();
}

#[test]
fn lost_physical_runner_restarts_one_watcher_generation() {
    let root=Scratch::new("lost");
    let gate=root.0.join("sched");
    let mut child=Command::new(std::env::current_exe().unwrap()).args(["--exact","ticket::physical::dead_runner_fixture"])
        .env(RUNNER,&root.0).spawn().unwrap();
    let expectation=neutral("runner-lost");
    let attached=AtomicBool::new(false);
    let resubmitted=AtomicUsize::new(0);
    let took_over=AtomicUsize::new(0);
    std::thread::scope(|scope|{
        scope.spawn(||{
            pause(||attached.load(Ordering::Acquire));
            child.kill().unwrap();
            assert!(!child.wait().unwrap().success());
        });
        pause(||root.0.join("ready").is_file());
        let observer=run_ticket(&gate,&|key|environment(&root.0,key),request("retry"),TicketPorts {cancelled:&||false,notice:&|notice|match notice{
            Notice::Attached=>attached.store(true,Ordering::Release),
            Notice::Resubmitted(attempt)=>{assert_eq!(attempt,1);resubmitted.fetch_add(1,Ordering::Relaxed);},
            _=>(),
        }},|work|{
            assert_eq!(work.job_id,"retry~1");
            took_over.fetch_add(1,Ordering::Relaxed);
            Ok(WorkDone {completion:Completion::from_exit(Exit::Ok),value:0})
        }).unwrap();
        assert_eq!(observer.exit.as_str(),expectation["exit"]);
        assert_eq!(observer.shared,expectation["shared"]==true);
        assert_eq!(observer.value,Some(0));
    });
    assert_eq!(resubmitted.load(Ordering::Relaxed),1);
    assert_eq!(took_over.load(Ordering::Relaxed) as u64,expectation["watcherRuns"]);
    assert!(root.0.join("ready").is_file());
    let state=store::load(&gate).unwrap();
    assert_eq!(state["finished"][0]["exit"],"runner-lost");
    assert_eq!(state["finished"][1]["jobId"],"retry~1");
}

#[test]
fn cancelled_submit_reports_physical_writer_wait_and_leaves_no_ticket() {
    let root=Scratch::new("cancel-submit");
    let gate=root.0.join("sched");
    fs::create_dir(&gate).unwrap();
    let lock=fs::OpenOptions::new().read(true).write(true).create_new(true).open(gate.join("lock")).unwrap();
    lock.try_lock().unwrap();
    let fired=AtomicBool::new(false);
    let elapsed=Instant::now();
    let result=run_ticket(&gate,&|key|environment(&root.0,key),request("blocked"),TicketPorts {
        cancelled:&||fired.load(Ordering::Acquire)||elapsed.elapsed()>=DEADLINE,
        notice:&|notice|if matches!(notice,Notice::Writer {..}) {fired.store(true,Ordering::Release)},
    },|_|->std::io::Result<WorkDone<()>> {panic!("cancelled submission ran")});
    assert!(result.is_err());
    assert!(fired.load(Ordering::Acquire));
    assert!(gate.join("queue").read_dir().unwrap().next().is_none());
    assert!(!gate.join("log.ndjson").exists());
    lock.unlock().unwrap();
}

#[test]
fn attaches_before_publication_and_keeps_fence_when_publication_is_refused() {
    let root=Scratch::new("attach-fence");
    let gate=root.0.join("sched");
    let environment=|key:&str|environment(&root.0,key);
    let running=AtomicBool::new(false);
    let release=AtomicBool::new(false);
    let fenced=AtomicBool::new(false);
    std::thread::scope(|scope|{
        let owner=scope.spawn(||run_ticket(&gate,&environment,request("owner"),TicketPorts{cancelled:&||false,notice:&|_|{}},|work|{
            running.store(true,Ordering::Release);
            assert_eq!(work.job_id,"owner");
            pause(||release.load(Ordering::Acquire));
            Ok(WorkDone {completion:Completion::from_exit(Exit::Ok),value:7})
        }));
        pause(||running.load(Ordering::Acquire));
        let peer=run_ticket(&gate,&environment,request("peer"),TicketPorts{
            cancelled:&||fenced.load(Ordering::Acquire),
            notice:&|notice|if matches!(notice,Notice::Attached){
                let before=fs::read_to_string(gate.join("log.ndjson")).unwrap();
                assert!(!before.contains(r#""type":"attached""#));
                fenced.store(true,Ordering::Release);
            },
        },|_|->std::io::Result<WorkDone<()>> {panic!("refused attachment ran")});
        release.store(true,Ordering::Release);
        assert!(peer.is_err());
        assert!(fenced.load(Ordering::Acquire));
        assert_eq!(owner.join().unwrap().unwrap().value,Some(7));
    });
    let state=store::load(&gate).unwrap();
    assert_eq!(state["finished"][0]["tickets"],json!(["owner"]));
}


#[test]
fn rust_replays_the_shared_merge_admission_and_late_verdicts() {
    let vector:Value=serde_json::from_str(include_str!("merge.json")).unwrap();
    let mut state=json!({"version":1,"seq":0,"virtualTime":0,"jobs":{},"ticketJob":{},"keyJob":{},"agents":{},"finished":[]});
    let process=json!({"pid":42,"start":"started"});
    let mut receipts=std::collections::BTreeMap::new();
    let mut rows=Vec::new();
    let mut at=0;
    for entry in vector["requests"].as_array().unwrap() {
        let id=entry["id"].as_str().unwrap();
        if id=="late" {
            assert_eq!(state["jobs"]["owner"]["reserveMegabytes"],vector["reserve"]);
            at+=1;
            let event=json!({"type":"started","at":at,"jobId":"owner","runner":"owner","reserveMegabytes":vector["reserve"]});
            store::apply(policy(),&mut state,&event).unwrap();
            rows.push(event);
            let owner=receipts.get("owner").unwrap();
            let reply=Action::Observe(owner,None).apply(&mut state,&mut rows,at,Some(&process),&|_,_,_|None,
                &mut |state,rows,event|{store::apply(policy(),state,&event)?;rows.push(event);Some(())}).unwrap();
            let Reply::Observed(Position::Running {parts,..})=reply else { panic!("runner expected") };
            assert_eq!(serde_json::to_value(parts.into_iter().collect::<std::collections::BTreeMap<_,_>>()).unwrap(),vector["parts"]);
        }
        let mut document=vector["base"].clone();
        document["id"]=entry["id"].clone();
        document["key"]=entry["key"].clone();
        document["estimate"]=json!({"class":"test","floorMegabytes":entry["reserve"],"limitMegabytes":entry["reserve"]});
        if let Some(group)=entry.get("group") {
            document["merge"]=json!({"group":group,"part":entry["part"]});
        }
        let request=TicketRequest::parse(&document.to_string()).unwrap();
        at+=1;
        let reply=Action::Submit(&request).apply(&mut state,&mut rows,at,Some(&process),&|_,_,_|None,
            &mut |state,rows,event|{store::apply(policy(),state,&event)?;rows.push(event);Some(())}).unwrap();
        let Reply::Submitted {ticket,attached,merged}=reply else {panic!("submission expected")};
        assert_eq!(ticket.job_id(),entry["job"].as_str().unwrap());
        assert_eq!(if merged {"merged"}else if attached {"attached"}else {"queued"},entry["admission"]);
        receipts.insert(id,ticket);
    }
    at+=1;
    let event=json!({"type":"completed","at":at,"jobId":"owner","exit":"ok","parts":vector["completion"]});
    store::apply(policy(),&mut state,&event).unwrap();
    rows.push(event);
    assert_eq!(state["finished"][0]["partExits"],vector["verdicts"]);
    assert_eq!(state["groupJob"],json!({"cargo":"later"}));
    for (id,expected) in vector["verdicts"].as_object().unwrap() {
        let receipt=&receipts[id.as_str()];
        let reply=Action::Observe(receipt,None).apply(&mut state,&mut rows,at,Some(&process),&|_,_,_|None,
            &mut |state,rows,event|{store::apply(policy(),state,&event)?;rows.push(event);Some(())}).unwrap();
        let verdict=match reply {
            Reply::Observed(Position::Finished(exit))=>exit.as_str(),
            Reply::Observed(Position::Split)=>"split",
            _=>panic!("completed ticket expected"),
        };
        assert_eq!(verdict,expected.as_str().unwrap());
    }
    let scratch=Scratch::new("group-replay");
    let journal=rows.into_iter().enumerate().map(|(index,event)|json!({"n":index+1,"e":event}).to_string()+"\n").collect::<String>();
    fs::write(scratch.0.join("log.ndjson"),journal).unwrap();
    assert_eq!(store::load(&scratch.0).unwrap(),state);
}


#[test]
fn rust_watches_a_group_completed_by_the_typescript_writer() {
    let Some(directory)=std::env::var_os("SEMIO_TEST_SCHEDULER_MERGE_DIRECTORY").map(PathBuf::from) else {return;};
    let vector:Value=serde_json::from_str(include_str!("merge.json")).unwrap();
    let late=&vector["requests"][2];
    let mut document=vector["base"].clone();
    document["id"]=late["id"].clone();
    document["key"]=late["key"].clone();
    document["estimate"]=json!({"class":"test","floorMegabytes":late["reserve"],"limitMegabytes":late["reserve"]});
    let request=TicketRequest::parse(&document.to_string()).unwrap();
    let deadline=Instant::now()+DEADLINE;
    let answer=run_merged_ticket(&directory,&|key|environment(directory.parent().unwrap(),key),request,
        TicketPorts{cancelled:&||Instant::now()>=deadline,notice:&|_|{}},
        |_|->std::io::Result<MergedWorkDone<()>> {panic!("same-key watcher became runner")}).unwrap();
    assert_eq!(answer.job_id,late["job"].as_str().unwrap());
    assert_eq!(answer.ticket_id,late["id"].as_str().unwrap());
    assert_eq!(answer.exit.as_str(),vector["verdicts"]["late"].as_str().unwrap());
    assert!(answer.shared);
}
