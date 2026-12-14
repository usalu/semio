//! 🟰 Exact original/Post workbook root equality under native retained ownership.
use super::post_path_proof::WorkbookPostPathProof;
use semio_framework_replication_retained::retained::{Done,Reply};
use semio_framework_value::{OriginalRetirementCloseLoan,OriginalRetirementPoll,RetainedAllocationEffect,RetainedCloneGrant,RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetirementDemand,ValueError,retained_clone::{OriginalSourceTurnIssuerIdentity,RetainedCloneRef,retained_clone_grant_admits}};
use semio_s_artifact_stdio_xlsx_base_replacement_equality::StoreReplacementEquality;
use semio_s_artifact_stdio_xlsx_base_workbook_selection::workbook_source::{WorkbookPart,WorkbookPartStorage};
use semio_s_artifact_stdio_xml::schema::snapshot::XmlNode;

/// 🧳 Keeps the real bounded XML equality cursor and its original-source closure.
#[derive(Default)]
pub struct WorkbookPostEquality { owner:Option<StoreReplacementEquality>,issuer:Option<OriginalSourceTurnIssuerIdentity> }
impl WorkbookPostEquality {
    /// 🌱 Describes vacant equality metadata without constructing a live cursor.
    pub fn seed_template()->semio_framework_value_native_storage::NativeSeedTemplate<Self>{
        unsafe{semio_framework_value_native_storage::NativeSeedTemplate::fields("xlsx.post-equality",2,Self::seed_size,Self::seed_write)}
    }
    unsafe fn seed_size(target:*mut std::mem::MaybeUninit<Self>,part:usize)->Option<usize>{
        fn size<T>(_:*mut T)->usize{std::mem::size_of::<T>()}
        let target=target.cast::<Self>();unsafe{match part{
            0=>Some(size(std::ptr::addr_of_mut!((*target).owner))),
            1=>Some(size(std::ptr::addr_of_mut!((*target).issuer))),
            _=>None,
        }}
    }
    unsafe fn seed_write(target:*mut std::mem::MaybeUninit<Self>,part:usize)->bool{
        let target=target.cast::<Self>();unsafe{match part{
            0=>std::ptr::addr_of_mut!((*target).owner).write(None),
            1=>std::ptr::addr_of_mut!((*target).issuer).write(None),
            _=>return false,
        }}true
    }

    /// 📏 Quotes native equality owner birth.
    pub fn birth_quote()->Result<(RetirementDemand,u64),ValueError>{
        let (mut demand,work)=StoreReplacementEquality::receive_quote()?;
        demand.copy_bytes=demand.copy_bytes.checked_add(std::mem::size_of::<Option<OriginalSourceTurnIssuerIdentity>>()).ok_or_else(changed)?;
        Ok((demand,work.checked_add(1).ok_or_else(changed)?))
    }

    /// 📥 Admits the exact projected roots only after a successful Post part-key proof.
    pub fn receive<S:WorkbookPartStorage>(&mut self,path:&WorkbookPostPathProof,original:RetainedCloneRef<'_,S>,post:RetainedCloneRef<'_,S>,workbook:&WorkbookPart<'_,S::Part>,left:RetainedCloneRef<'_,XmlNode>,right:RetainedCloneRef<'_,XmlNode>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
        let checked=(||{
            if path.result(original,post,workbook,effect)?!=Some(true){return Err(changed())}
            path.with_quote_roots(original,post,workbook,|a,b|{
                if a.reference_identity()!=left.reference_identity()||b.reference_identity()!=right.reference_identity(){return Err(changed())}Ok(())
            })
        })();
        if let Err(error)=checked{return RetainedWorkOutcome{result:Err(error),work:0}}
        let start=effect.performed_work();let result=(||{
            if self.owner.is_some()||self.issuer.is_some(){return Err(changed())}
            let(demand,work)=Self::birth_quote()?;
            if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<work{return Ok(None)}
            let issuer=effect.work_source_turn().ok_or_else(changed)?.issuer();
            let Some(mut progress)=StoreReplacementEquality::receive(left,right,&mut self.owner,effect).result? else{return Ok(None)};
            if !effect.performed(1).map_err(|error|error.with_retained_progress(progress))?{return Err(changed().with_retained_progress(progress))}
            self.issuer=Some(issuer);progress.copied_bytes=demand.copy_bytes;Ok(Some(progress))
        })();RetainedWorkOutcome{result,work:effect.performed_work()-start}
    }

    /// 📏 Quotes the next real equality cursor turn.
    pub fn advance_quote(&self,left:RetainedCloneRef<'_,XmlNode>,right:RetainedCloneRef<'_,XmlNode>,body:usize,maximum:u64)->Result<(RetirementDemand,u64),ValueError>{
        self.owner.as_ref().ok_or_else(changed)?.advance_quote(left,right,body,maximum)
    }

    /// 📦 Quotes the retained items of the next real equality cursor turn.
    pub fn advance_item_demand(&self,left:RetainedCloneRef<'_,XmlNode>,right:RetainedCloneRef<'_,XmlNode>,body:usize,maximum:u64)->Result<usize,ValueError>{
        self.owner.as_ref().ok_or_else(changed)?.advance_item_demand(left,right,body,maximum)
    }

    /// ⏭ Runs or exactly recovers the resident XML equality reply.
    pub fn advance_into<'r>(&mut self,left:RetainedCloneRef<'_,XmlNode>,right:RetainedCloneRef<'_,XmlNode>,body:usize,maximum:u64,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r,RetainedCloneStep>,recover:bool)->Result<Done<'r,RetainedCloneStep>,ValueError>{
        self.owner.as_mut().ok_or_else(changed)?.advance_into(left,right,body,maximum,effect,reply,recover)
    }

    /// 📦 Reports whether equality owner custody has been admitted.
    pub fn started(&self)->bool{self.owner.is_some()}
    /// 🛑 Reports whether native equality retirement has begun.
    pub fn close_started(&self)->bool{self.owner.as_ref().is_some_and(StoreReplacementEquality::close_started)}

    /// ✅ Reports when the exact original/Post XML comparison has completed.
    pub fn ready(&self)->bool{self.owner.as_ref().is_some_and(StoreReplacementEquality::ready)}
    /// 📏 Quotes paid observation of the completed equality result.
    pub fn result_quote()->RetirementDemand{StoreReplacementEquality::result_quote()}
    /// 🧾 Returns false for an authentic but different Post root.
    pub fn result(&self,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<(bool,RetainedCloneProgress)>>{
        match self.owner.as_ref(){Some(owner)=>owner.result(effect),None=>RetainedWorkOutcome{result:Err(changed()),work:0}}
    }

    /// 📏 Quotes sealing the native cursor before ordered retirement.
    pub fn begin_close_quote(&self)->Result<(RetirementDemand,u64),ValueError>{
        let owner=self.owner.as_ref().ok_or_else(changed)?;Ok((owner.begin_close_quote(),owner.begin_close_work_demand()))
    }
    /// 🛑 Seals the real native equality cursor.
    pub fn begin_close_into<'r>(&mut self,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r,RetainedCloneStep>)->Result<Done<'r,RetainedCloneStep>,ValueError>{
        self.owner.as_mut().ok_or_else(changed)?.begin_close_into(effect,reply)
    }
    /// 📏 Quotes the next native equality retirement turn.
    pub fn close_quote(&self,body:usize)->Result<(RetirementDemand,u64),ValueError>{self.owner.as_ref().ok_or_else(changed)?.close_quote(body)}
    /// 🎛 Reports the selected native original-controller requirements.
    pub fn close_control(&self)->(bool,bool){self.owner.as_ref().map_or((false,false),|owner|(owner.requires_original_birth(),owner.requires_original_control()))}
    /// 👶 Advances the exact resident native original retirement birth.
    pub fn close_original_birth(&mut self,original:&mut OriginalRetirementCloseLoan<'_>,grant:RetainedCloneGrant)->Option<OriginalRetirementPoll>{
        self.owner.as_mut().map(|owner|owner.close_original_birth_step(original,grant))
    }
    /// ♻ Closes or recovers the exact resident equality cursor.
    pub fn close_into<'r>(&mut self,original:Option<&mut OriginalRetirementCloseLoan<'_>>,body:usize,effect:&mut RetainedAllocationEffect<'_>,reply:Reply<'r,RetainedCloneStep>,recover:bool)->Result<Done<'r,RetainedCloneStep>,ValueError>{
        self.owner.as_mut().ok_or_else(changed)?.close_into(original,body,effect,reply,recover)
    }
    /// 📏 Quotes release of the completed equality owner header.
    pub fn finish_quote()->RetirementDemand{RetirementDemand{copy_bytes:2*std::mem::size_of::<Option<StoreReplacementEquality>>()+std::mem::size_of::<Option<OriginalSourceTurnIssuerIdentity>>(),depth:1,..Default::default()}}
    /// ♻ Releases only a fully retired equality owner under its original issuer.
    pub fn finish(&mut self,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<RetainedCloneProgress>>{
        let start=effect.performed_work();let result=(||{
            if !self.owner.as_ref().is_some_and(StoreReplacementEquality::terminal_is_empty)||effect.work_source_turn().map(|turn|turn.issuer())!=self.issuer{return Err(changed())}
            let demand=Self::finish_quote();if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<1||!effect.performed(1)?{return Ok(None)}
            self.owner=None;self.issuer=None;Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
        })();RetainedWorkOutcome{result,work:effect.performed_work()-start}
    }
    /// ✅ Reports source-free terminal ownership.
    pub fn terminal_is_empty(&self)->bool{self.owner.is_none()&&self.issuer.is_none()}

    /// ✅ Reports whether the native owner has no remaining resources.
    pub fn child_is_empty(&self)->bool{self.owner.as_ref().is_none_or(StoreReplacementEquality::terminal_is_empty)}
}
fn changed()->ValueError{ValueError::invariant("workbook Post equality source changed")}
