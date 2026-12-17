/// 🧾️ Declaration-selected picker receipt policy, supplied by the owning framework.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum PickerReceiptPolicy { Disabled, Selection { request:u64, import_action:&'static str } }

/// 🔑️ One originating chooser operation, bound to its native owner and selection intent.
#[derive(Clone,Debug,PartialEq,Eq)]
pub struct PickerReceipt<I> { nonce:u64, identity:I, witness:SelectionIntentWitness, import_action:&'static str }

/// 📦️ A bounded one-slot receipt owner; dismissal leaves at most this one slot.
pub struct PickerReceiptSlot<I> { active:bool, receipt:Option<PickerReceipt<I>> }
impl<I: PartialEq> PickerReceiptSlot<I> {
    pub fn new()->Self { Self{active:true,receipt:None} }
    fn mint_nonce()->Option<u64> {
        static NEXT:std::sync::atomic::AtomicU64=std::sync::atomic::AtomicU64::new(1);
        let mut current=NEXT.load(std::sync::atomic::Ordering::Relaxed);
        loop { let next=current.checked_add(1)?; match NEXT.compare_exchange_weak(current,next,std::sync::atomic::Ordering::Relaxed,std::sync::atomic::Ordering::Relaxed) { Ok(value)=>return Some(value),Err(actual)=>current=actual } }
    }
    pub fn issue(&mut self, policy:PickerReceiptPolicy, request:u64, action:&str, identity:I, intents:&SelectionIntentAuthority)->Option<u64> {
        if !self.active { return None }
        let PickerReceiptPolicy::Selection{request:declared,import_action}=policy else { return None };
        if request!=declared || action!=import_action { return None }
        let witness=intents.capture()?;
        let nonce=Self::mint_nonce()?;
        self.receipt=Some(PickerReceipt{nonce,identity,witness,import_action});
        Some(nonce)
    }
    pub fn revoke(&mut self) { self.receipt=None; }
    pub fn retire(&mut self) { self.revoke();self.active=false; }
    pub fn consume_complete(&mut self, nonce:u64, identity:&I, action:&str)->Option<SelectionIntentWitness> {
        if !self.active { return None }
        let receipt=self.receipt.as_ref()?;
        if receipt.nonce!=nonce || &receipt.identity!=identity || receipt.import_action!=action { return None }
        self.receipt.take().map(|receipt|receipt.witness)
    }
}
