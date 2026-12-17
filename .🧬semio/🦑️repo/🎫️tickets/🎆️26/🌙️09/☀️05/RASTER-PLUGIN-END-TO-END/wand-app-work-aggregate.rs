// 🔬 Diagnostic-only application callbacks, keyed to the original operation authority.
mod wand_app_work_aggregate {
    use std::cell::Cell;
    #[derive(Clone,Copy,Default)]
    struct Totals { key:(u32,u64,u64), calls:[u64;5], conflict:bool }
    thread_local! { static STATE:Cell<Totals> = Cell::new(Totals {key:(0,0,0),calls:[0;5],conflict:false}); }
    pub fn record(key:(u32,u64,u64),index:usize){if key.1==0{return}STATE.with(|slot|{let mut t=slot.get();if t.key.1==0{t.key=key}if t.key!=key{t.conflict=true;slot.set(t);return}t.calls[index]=t.calls[index].saturating_add(1);slot.set(t)});}
    pub fn finish(key:(u32,u64,u64)){STATE.with(|slot|{let t=slot.get();if t.key==key{eprintln!("[TRACE] WAND_APP_WORK_V1 instance={} operation={} generation={} pending={} replay={} progress={} complete={} error={} conflict={}",key.0,key.1,key.2,t.calls[0],t.calls[1],t.calls[2],t.calls[3],t.calls[4],t.conflict);slot.set(Totals::default());}})}
}
