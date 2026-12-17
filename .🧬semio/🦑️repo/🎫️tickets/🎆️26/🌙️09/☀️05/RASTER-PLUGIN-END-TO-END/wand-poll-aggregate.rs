// 🔬 Diagnostic-only counters; enabled for one selectPixels operation under runtime diagnostics.
mod wand_poll_aggregate {
    use std::cell::Cell;
    #[derive(Clone,Copy,Default)]
    struct Totals { key:(u32,u64,u64), drives:u64, awaiting:u64, polls:[u64;6], conflict:bool }
    thread_local! { static STATE:Cell<Totals> = Cell::new(Totals {key:(0,0,0),drives:0,awaiting:0,polls:[0;6],conflict:false}); }
    fn update(key:(u32,u64,u64),f:impl FnOnce(&mut Totals)){if key.1==0{return}STATE.with(|slot|{let mut t=slot.get();if t.key.1==0{t.key=key}if t.key!=key{t.conflict=true;slot.set(t);return}f(&mut t);slot.set(t)});}
    pub fn poll(key:(u32,u64,u64),index:usize){update(key,|t|t.polls[index]=t.polls[index].saturating_add(1));}
    pub fn drive(key:(u32,u64,u64),awaiting:bool,finished:bool){update(key,|t|{t.drives=t.drives.saturating_add(1);t.awaiting=t.awaiting.saturating_add(u64::from(awaiting));});if finished{STATE.with(|slot|{let t=slot.get();if t.key==key{eprintln!("[TRACE] WAND_POLL_V1 instance={} operation={} generation={} drives={} awaiting={} submitted={} rejected={} outcome={} terminal={} fallback={} error={} conflict={}",key.0,key.1,key.2,t.drives,t.awaiting,t.polls[0],t.polls[1],t.polls[2],t.polls[3],t.polls[4],t.polls[5],t.conflict);slot.set(Totals::default());}})}}
}
