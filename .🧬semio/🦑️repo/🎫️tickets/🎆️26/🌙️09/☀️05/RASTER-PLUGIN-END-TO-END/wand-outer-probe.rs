//! Ticket-only aggregate timing; invoked only for one selected operation under runtime diagnostics.
mod wand_outer_probe {
    use std::cell::Cell;
    #[derive(Clone, Copy, Default)]
    struct Totals { instance:u32, operation:u64, calls:[u64;4], micros:[u64;4], missing:u64, conflict:bool, reported:bool }
    thread_local! { static STATE:Cell<Totals> = Cell::new(Totals { instance:0, operation:0, calls:[0;4], micros:[0;4], missing:0, conflict:false, reported:false }); }
    pub fn tracked(instance:u32,operation:u64)->bool { operation!=0 && STATE.with(|slot|{let state=slot.get();state.instance==instance && state.operation==operation}) }
    pub struct Scope { instance:u32, operation:u64, phase:usize, clock:fn()->Option<u64>, start:Option<u64>, active:bool }
    impl Scope {
        pub fn begin(instance:u32,operation:u64,phase:usize,clock:fn()->Option<u64>,enabled:bool)->Self {
            let active=enabled && operation!=0 && STATE.with(|slot|{let mut state=slot.get();if state.operation==0{state.instance=instance;state.operation=operation;}if state.instance!=instance||state.operation!=operation{state.conflict=true;slot.set(state);return false;}slot.set(state);true});
            Self{instance,operation,phase,clock,start:if active{clock()}else{None},active}
        }
    }
    impl Drop for Scope {
        fn drop(&mut self){if !self.active{return}let end=(self.clock)();STATE.with(|slot|{let mut state=slot.get();if state.instance!=self.instance||state.operation!=self.operation{return}state.calls[self.phase]=state.calls[self.phase].saturating_add(1);match(self.start,end){(Some(start),Some(end)) if end>=start=>state.micros[self.phase]=state.micros[self.phase].saturating_add(end-start),_=>state.missing=state.missing.saturating_add(1)}slot.set(state)});}
    }
    pub fn terminal_page(instance:u32,operation:u64){STATE.with(|slot|{let mut state=slot.get();if state.instance==instance&&state.operation==operation&&!state.reported{eprintln!("[TRACE] WAND_OUTER_V1 boundary=terminal-page instance={} operation={} calls={:?} micros={:?} missing_clock={} conflict={}",state.instance,state.operation,state.calls,state.micros,state.missing,state.conflict);state.reported=true;slot.set(state);}})}
    pub fn finish(instance:u32,operation:u64){STATE.with(|slot|{let state=slot.get();if state.instance==instance&&state.operation==operation{eprintln!("[TRACE] WAND_OUTER_V1 boundary=retired instance={} operation={} calls={:?} micros={:?} missing_clock={} conflict={}",state.instance,state.operation,state.calls,state.micros,state.missing,state.conflict);slot.set(Totals::default());}})}
}
