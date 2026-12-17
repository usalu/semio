use std::marker::PhantomData;
use std::sync::{Arc, Mutex, TryLockError, atomic::{AtomicU64, Ordering}, mpsc};
use std::time::Duration;

mod semio_framework_job {
    use super::*;
    pub type OriginalTurnFailure = ();
    pub struct StepContext<'a> {
        pub mode: u8,
        pub binding: PhantomData<&'a ()>,
    }
}

mod ui_host {
    pub struct EventQueue(pub Vec<u64>);
    impl EventQueue {
        pub fn is_empty(&self) -> bool { self.0.is_empty() }
        pub fn current_generation(&self) -> u64 { 7 }
        pub fn drain_page(&mut self, context: WorkerContext) -> Vec<u64> {
            assert_eq!(context.0,7);
            std::mem::take(&mut self.0)
        }
    }

    pub struct WorkerContext(u64);
    impl WorkerContext {
        pub fn new(generation:u64) -> Self { Self(generation) }
    }
}

const RUNTIME_COMPLETION_CAPACITY:usize=4;
struct RuntimeDispatchSource;
impl RuntimeDispatchSource {
    fn admit(slot:&mut Option<Self>,cx:&mut semio_framework_job::StepContext<'_>) -> Result<bool,()> {
        if cx.mode == 0 { return Ok(false); }
        *slot=Some(Self);
        if cx.mode == 1 { Ok(true) } else { Err(()) }
    }
}

#[derive(Debug,PartialEq,Eq)]
struct RuntimeDispatchCursor {
    events:Vec<u64>,
    generation:u64,
}
impl RuntimeDispatchCursor {
    fn new_for_generation(events:Vec<u64>,generation:u64,_source:RuntimeDispatchSource) -> Self {
        Self{events,generation}
    }
}
enum RuntimeApply { DispatchEvents(Option<RuntimeDispatchCursor>) }

struct Queue(Vec<RuntimeApply>);
impl Queue {
    fn len(&self)->usize { self.0.len() }
    fn enqueue(&mut self,owner:RuntimeApply)->bool { self.0.push(owner); true }
}

struct Authority {
    revision:AtomicU64,
    probe:Option<(mpsc::SyncSender<()>,Mutex<mpsc::Receiver<()>>)>,
}
impl Authority {
    fn mark_scene_changed(&self) {
        if let Some((entered,resume))=&self.probe {
            entered.send(()).unwrap();
            resume.lock().unwrap().recv_timeout(Duration::from_secs(5)).unwrap();
        }
        self.revision.fetch_add(1,Ordering::AcqRel);
    }
}

type Waker=Box<dyn Fn()+Send>;
struct MailboxInner { completions:Mutex<Queue>, presentation_authority:Authority, waker:Mutex<Option<Waker>> }
impl MailboxInner {
    fn completion(&self,_key:Option<&'static str>,requires_interaction:bool,apply:RuntimeApply)->RuntimeApply {
        assert!(requires_interaction);
        apply
    }
}

#[derive(Clone)]
struct RuntimeMailbox(Arc<MailboxInner>);
struct OldMailbox(Arc<MailboxInner>);

fn mailbox(probe:Option<(mpsc::SyncSender<()>,Mutex<mpsc::Receiver<()>>)>) -> RuntimeMailbox {
    RuntimeMailbox(Arc::new(MailboxInner{
        completions:Mutex::new(Queue(Vec::new())),
        presentation_authority:Authority{revision:AtomicU64::new(10),probe},
        waker:Mutex::new(None),
    }))
}

fn ordering_case(current:bool)->bool {
    let (mark,mark_ack)=mpsc::sync_channel(0);
    let (resume,release)=mpsc::sync_channel(0);
    let held=mailbox(Some((mark,Mutex::new(release))));
    let observed=Arc::new(AtomicU64::new(0));
    let state=Arc::downgrade(&held.0);
    let wake_count=observed.clone();
    *held.0.waker.lock().unwrap()=Some(Box::new(move||{
        let state=state.upgrade().unwrap();
        assert_eq!(state.completions.try_lock().unwrap().len(),1);
        wake_count.store(state.presentation_authority.revision.load(Ordering::Acquire),Ordering::Release);
    }));
    let worker=held.clone();
    let job=std::thread::spawn(move|| {
        let mut cx=semio_framework_job::StepContext{mode:1,binding:PhantomData};
        let mut queue=ui_host::EventQueue(vec![3,4]);
        let result=if current {worker.enqueue_dispatch_on_original_caller(&mut queue,22,&mut cx)}
        else {OldMailbox(worker.0).enqueue_dispatch_on_original_caller(&mut queue,22,&mut cx)};
        assert_eq!(result,Ok(true));
        assert!(queue.is_empty());
    });
    mark_ack.recv_timeout(Duration::from_secs(5)).unwrap();
    let authority=held.0.presentation_authority.revision.load(Ordering::Acquire);
    assert_eq!(authority,10);
    let exposed=match held.0.completions.try_lock() {
        Ok(queue)=>queue.len()==1,
        Err(TryLockError::WouldBlock)=>false,
        Err(error)=>panic!("{error:?}"),
    };
    resume.send(()).unwrap();
    job.join().unwrap();
    let RuntimeApply::DispatchEvents(owner)=held.0.completions.lock().unwrap().0.pop().unwrap();
    assert_eq!(owner,Some(RuntimeDispatchCursor{events:vec![3,4],generation:22}));
    assert_eq!(observed.load(Ordering::Acquire),11);
    exposed
}

#[test]
fn queued_dispatch_cannot_outpace_invalidation() {
    let before=ordering_case(false);
    let after=ordering_case(true);
    println!("Dispatch-order {} {}",u8::from(before),u8::from(after));
    assert!(before&&!after);
}

#[test]
fn no_custody_means_no_queue_change_or_invalidation() {
    let held=mailbox(None);
    let mut cx=semio_framework_job::StepContext{mode:0,binding:PhantomData};
    let mut queue=ui_host::EventQueue(vec![3,4]);
    assert_eq!(held.enqueue_dispatch_on_original_caller(&mut queue,22,&mut cx),Ok(false));
    assert_eq!(queue.0,vec![3,4]);
    assert_eq!(held.0.completions.lock().unwrap().len(),0);
    assert_eq!(held.0.presentation_authority.revision.load(Ordering::Acquire),10);
}

#[test]
fn refused_admission_still_keeps_return_owner() {
    let held=mailbox(None);
    let mut cx=semio_framework_job::StepContext{mode:2,binding:PhantomData};
    let mut queue=ui_host::EventQueue(vec![3,4]);
    assert_eq!(held.enqueue_dispatch_on_original_caller(&mut queue,22,&mut cx),Err(()));
    assert_eq!(queue.0,vec![3,4]);
    let RuntimeApply::DispatchEvents(owner)=held.0.completions.lock().unwrap().0.pop().unwrap();
    assert_eq!(owner,Some(RuntimeDispatchCursor{events:vec![],generation:22}));
    assert_eq!(held.0.presentation_authority.revision.load(Ordering::Acquire),11);
}
