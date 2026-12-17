/// 🔐️ A non-serializable witness belongs to one live local interaction owner.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub struct SelectionIntentWitness { owner:std::num::NonZeroU64, revision:u64 }

/// 🧭️ Tracks selection intent independently of persisted selection contents.
pub struct SelectionIntentAuthority { owner:Option<std::num::NonZeroU64>, revision:u64 }

impl SelectionIntentAuthority {
    pub fn new()->Self {
        static NEXT:std::sync::atomic::AtomicU64=std::sync::atomic::AtomicU64::new(1);
        let mut current=NEXT.load(std::sync::atomic::Ordering::Relaxed);
        let owner=loop {
            let Some(next)=current.checked_add(1) else { break None };
            match NEXT.compare_exchange_weak(current,next,std::sync::atomic::Ordering::Relaxed,std::sync::atomic::Ordering::Relaxed) {
                Ok(value)=>break std::num::NonZeroU64::new(value),
                Err(actual)=>current=actual,
            }
        };
        Self{owner,revision:0}
    }
    pub fn capture(&self)->Option<SelectionIntentWitness> { self.owner.map(|owner|SelectionIntentWitness{owner,revision:self.revision}) }
    pub fn is_current(&self,witness:SelectionIntentWitness)->bool { self.capture()==Some(witness) }
    pub fn selection_intent(&mut self) { if let Some(next)=self.revision.checked_add(1){self.revision=next}else{self.owner=None} }
    pub fn retire(&mut self) { self.owner=None; }
}
