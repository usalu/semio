import pathlib,difflib,sys
B='🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/'
files={}
def edit(rel,pairs):
    f=pathlib.Path(rel); old=f.read_text(encoding='utf-8'); new=old
    for a,b in pairs:
        assert new.count(a)==1,(a[:80],new.count(a)); new=new.replace(a,b)
    f.write_text(new,encoding='utf-8'); files[rel]=(old,new)
a='/// 🛎️ Whether a worker pump that began at `started_us`'
edit(B+'👷️job/🦀️.rs',[(a,'''/// 🕳️ How many steps in a row may make no progress while the pool still runs jobs, before the visit ends.
pub const WORKER_VISIT_IDLE_STEPS: u32 = 3;

/// 🔂️ Whether one visit steps its mounted worker again: the last step made progress, or the pool ran a job and fewer than
/// [`WORKER_VISIT_IDLE_STEPS`] steps in a row made none, and neither the turn's items nor its time is spent.
pub fn worker_visit_continues(idle: u32, pumped: bool, items_left: usize, expired: bool) -> bool {
    (idle == 0 || pumped && idle < WORKER_VISIT_IDLE_STEPS) && items_left != 0 && !expired
}

#[cfg(test)]
mod worker_visit_laws {
    use super::worker_visit_continues;

    #[test]
    fn a_visit_goes_on_while_steps_or_pool_jobs_move_and_stops_at_every_bound() {
        assert!(worker_visit_continues(0, false, 1, false));
        assert!(worker_visit_continues(1, true, 1, false), "a submitted step whose job just ran is consumed in the same visit");
        assert!(!worker_visit_continues(1, false, 1, false), "nothing moved");
        assert!(!worker_visit_continues(3, true, 1, false), "other queued work never holds a visit that gets nowhere");
        assert!(!worker_visit_continues(0, true, 0, false), "items spent");
        assert!(!worker_visit_continues(0, true, 1, true), "time spent");
    }
}

'''+a)])
edit(B+'🧵️instance/👷️jobs/📥️staging/🧾️typed-operations/🦀️.rs',[
('        let mut failure = None;\n        for _ in 0..INTERACTIVE_TURN_WORKER_PUMPS {\n','        let mut failure = None;\n        let mut idle = 0u32;\n        for _ in 0..INTERACTIVE_TURN_WORKER_PUMPS {\n'),
('''            if progress==RetainedCloneProgress::default()||semio_plugin_reactor_app::remaining_plugin_turn_grant(turn_grant,spent).maximum_items==0{break;}
            if cx.should_yield()||started_us.is_some_and(|started_us|cx.now_us().is_some_and(|now_us|interactive_turn_worker_wall_reached(cx.deadline_us(),started_us,now_us))){break;}
        }''','''            let expired=cx.should_yield()||started_us.is_some_and(|started_us|cx.now_us().is_some_and(|now_us|interactive_turn_worker_wall_reached(cx.deadline_us(),started_us,now_us)));
            let pumped=!expired&&pump_process_workers();
            idle=if progress==RetainedCloneProgress::default(){idle+1}else{0};
            if !worker_visit_continues(idle,pumped,semio_plugin_reactor_app::remaining_plugin_turn_grant(turn_grant,spent).maximum_items,expired){break;}
        }'''),
('''        #[cfg(target_arch="wasm32")]
        if let Some(now_ms)=semio_framework_job::default_now_ms(){semio_framework_async::process_worker_pool(semio_framework_async::WorkerPoolConfig::new(semio_framework_async::ProcessKind::InteractiveNative, std::thread::available_parallelism().map_or(1, std::num::NonZeroUsize::get))).pump(now_ms);}
        match failure{''','''        pump_process_workers();
        match failure{'''),
('use semio_plugin_job::{INTERACTIVE_TURN_WORKER_PUMPS, interactive_turn_worker_wall_reached,','use semio_plugin_job::{INTERACTIVE_TURN_WORKER_PUMPS, interactive_turn_worker_wall_reached, worker_visit_continues,'),
('impl<A: ArtifactApp> ToolOperations<A> {\n','''/// 🚰️ Runs one queued job of the process pool where the pool has no threads of its own, and answers whether there was one.
fn pump_process_workers()->bool{
    #[cfg(target_arch="wasm32")]
    if let Some(now_ms)=semio_framework_job::default_now_ms(){
        let pool=semio_framework_async::process_worker_pool(semio_framework_async::WorkerPoolConfig::new(semio_framework_async::ProcessKind::InteractiveNative, std::thread::available_parallelism().map_or(1, std::num::NonZeroUsize::get)));
        let queued=pool.has_pending_work();pool.pump(now_ms);return queued;
    }
    false
}

impl<A: ArtifactApp> ToolOperations<A> {
''')])
(pathlib.Path(sys.argv[1])/'many-steps-per-visit-on-l2n.patch').write_text(''.join(''.join(difflib.unified_diff(o.splitlines(True),n.splitlines(True),'a/'+r,'b/'+r)) for r,(o,n) in files.items()),encoding='utf-8')
