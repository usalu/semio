from pathlib import Path
from hashlib import sha256
from zipfile import ZipFile,ZipInfo,ZIP_DEFLATED
import json
ticket=Path(__file__).parent;out=ticket/'🗑️generated';parent=out/'wgpu-mounted-canvas-read-only-press-checked-candidate-dec13.zip'
assert sha256(parent.read_bytes()).hexdigest()=='6c386d5244a6cd10fe541c26bb9066b6d96059efbb71814a519ee1fb30bed093'
with ZipFile(parent) as z:
 manifest=json.loads(z.read('stage.json'));n,=[n for n in z.namelist() if n.endswith('🛟️retirement-reserve/🦀️.rs')];path=n.removeprefix('tree/');old=z.read(n).decode()
def ch(s,a,b,n=1):
 assert s.count(a)==n,(a,s.count(a));return s.replace(a,b,n)
new=ch(old,'    complete: bool,','    complete: bool,\n    publication_destination: Option<(usize,Option<bool>)>,')
print('initializer candidates',new.count('complete: false'))
new=ch(new,'complete: false,','complete: false, publication_destination: None,')
new=ch(new,'            || reserve.action.is_some()\n        {','            || reserve.action.is_some() || reserve.publication_destination.is_some() && !reserve.complete\n        {')
new=ch(new,'if destination.is_some() || reserve.action.is_some() || reserve.receipt.is_some()','if destination.is_some() || reserve.action.is_some() || reserve.receipt.is_some() || reserve.publication_destination.is_some()')
start=new.index('    /// ♻️ Pays one bounded child retirement effect')
end=new.index('    fn settle_reserved_retirement_action(',start)
method=new[start:end]
a=method.index('    pub fn retire_from_original_source_reserve(');b=method.index('        let pending =',a)
signature="""    /// 🪙 Performs one irreversible live publication and retains its exact receipt until settled.
    fn publish_from_original_source_reserve(
        &mut self,
        slot: &mut Option<OriginalSourceRetirementReserve>,
        outcome: &mut Option<bool>,
        published_copy_bytes: usize,
        publish: impl FnOnce() -> bool,
    ) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        let quote = RetainedCloneGrant { maximum_items: 1,
            maximum_copy_bytes: size_of::<Option<bool>>().checked_add(2 * size_of::<Option<(usize,Option<bool>)>>()).and_then(|n|n.checked_add(published_copy_bytes)).ok_or_else(bad_source)?,
            maximum_depth: 1, ..Default::default() };
        let work = 1u64;
"""
live=signature+method[b:]
live=ch(live,'        if !self.original_retirement_active() { return Ok(pending); }',"""        let outcome_address=std::ptr::from_ref(outcome) as usize;
        if let Some((address,accepted))=reserve.publication_destination {
            if address!=outcome_address || accepted.is_none() || *outcome!=accepted { return Err(bad_source().into()); }
        } else if outcome.is_some() || reserve.action.is_some() || reserve.complete {
            return Err(bad_source().into());
        }
        if reserve.action.is_none() && !reserve.complete && (self.is_cancelled() || self.should_yield()) { return Ok(pending); }""")
live=ch(live,'if !total_quote.fits(ceiling) || ceiling.maximum_depth < quote.maximum_depth','if !total_quote.fits(ceiling) || !total_quote.fits(self.retained_grant()) || ceiling.maximum_depth < quote.maximum_depth || self.retained_grant().maximum_depth < quote.maximum_depth')
live=ch(live,'''                let result = close(&mut effect.reborrow(quote, work)?);
                let actual = result.as_ref().map_or_else(ValueError::retained_progress, |step| step.progress());''','''                reserve.publication_destination=Some((outcome_address,None));
                let accepted=publish();
                reserve.publication_destination=Some((outcome_address,Some(accepted)));
                *outcome=Some(accepted);
                let actual=RetainedCloneProgress { copied_items:1,
                    copied_bytes:size_of::<Option<bool>>() + 2 * size_of::<Option<(usize,Option<bool>)>>() + if accepted { published_copy_bytes } else { 0 },
                    ..Default::default() };
                let result=Ok(RetainedCloneStep::Complete(actual));''')
live=ch(live,'            let performed = self.with_original_source_effect(quote, |_, effect| -> Result<(), ValueError> {','            self.preflight_original_reserved_return(total_quote,total_work)?;\n            let performed = self.with_original_source_effect(quote, |_, effect| -> Result<(), ValueError> {')
live=ch(live,'''            })?;
            let Some((result, recorded_work)) = performed else { return Ok(pending); };''','''            });
            let performed=match performed { Ok(value)=>value, Err(error)=>{if let Some(action)=reserve.action.as_mut(){action.authorized=false;}return Err(error.into());} };
            let Some((result, recorded_work)) = performed else { return Ok(pending); };''')
live=ch(live,'''            }
        }
        let Some(action) = reserve.action.as_mut() else { return Ok(pending); };''','''            }
            return Ok(pending);
        }
        let Some(action) = reserve.action.as_mut() else { return Ok(pending); };''')
fixture='''    #[cfg(feature = "testkit")]
    pub fn fixture_publish_from_original_source_reserve(
        &mut self, slot: &mut Option<OriginalSourceRetirementReserve>, outcome: &mut Option<bool>,
        published_copy_bytes: usize, publish: impl FnOnce() -> bool,
    ) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        self.publish_from_original_source_reserve(slot, outcome, published_copy_bytes, publish)
    }

'''
new=new[:end]+live+fixture+new[end:]
stage={'version':1,'id':'wgpu-canvas-live-publication-receipt-dec13','lane':'agent','parent':{'name':parent.name,'sha256':sha256(parent.read_bytes()).hexdigest()},'bases':{path:manifest['bases'][path]},'dependencies':{path:sha256(old.encode()).hexdigest()},'requires':['experimental Source primitive; no presenter activation','caller must execute fixed infallible bounded action and preserve outcome slot','settlement and stale identity tests required']}
dest=out/(stage['id']+'.zip')
with ZipFile(dest,'w') as z:
 for k,v in sorted({'stage.json':json.dumps(stage,ensure_ascii=False,sort_keys=True).encode(),'tree/'+path:new.encode()}.items()):z.writestr(ZipInfo(k),v,compress_type=ZIP_DEFLATED)
print('stage',sha256(dest.read_bytes()).hexdigest())
