from pathlib import Path
ROOT=Path(__file__).resolve().parents[7]
APP=Path("✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧩️sourcing-app/🦀️.rs")
TARGET=APP.with_name("stock-pair-pages.rs")
anchor="use super::*;\n"
code=r'''use super::*;
use semio_framework_value::{RetainedAllocationEffect,RetainedCloneProgress,RetirementDemand,ValueError};
use semio_framework_value::retained_clone::retained_clone_grant_admits;
type PairPages=store::os_store::one_item_publication::ArtifactMutationPages<SourcingMutation>;

#[derive(Default,semio_framework_value::RetireOwned)]
pub(super) struct StockPairPages {
    phase:u8, first:Option<SourcingMutation>, second:Option<SourcingMutation>, pages:Option<PairPages>,
}
impl StockPairPages {
    pub(super) fn advance(&mut self, pair:&mut Option<(SourcingMutation,SourcingMutation)>, effect:&mut RetainedAllocationEffect<'_>)->Result<RetainedCloneProgress,ValueError>{
        let mut demand=match self.phase {
            0 if pair.is_some()=>RetirementDemand{copy_bytes:std::mem::size_of_val(pair)+2*std::mem::size_of::<Option<SourcingMutation>>(),depth:1,..Default::default()},
            1=>{let mut d=PairPages::directory_demand(2);d.copy_bytes=std::mem::size_of::<Option<PairPages>>();d},
            2=>self.pages.as_ref().and_then(PairPages::next_page_demand).ok_or_else(||ValueError::invariant("stock mutation data page is absent"))?,
            3|4=>RetirementDemand{copy_bytes:std::mem::size_of::<Option<SourcingMutation>>()+std::mem::size_of::<SourcingMutation>(),depth:1,..Default::default()},
            5=>return Ok(Default::default()),
            _=>return Err(ValueError::invariant("stock mutation page source changed")),
        };
        demand.copy_bytes=demand.copy_bytes.checked_add(std::mem::size_of::<u8>()).ok_or_else(||ValueError::invariant("stock packet charge overflow"))?;
        let work=demand.step_work();
        if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<work {return Ok(Default::default())}
        if demand.capacity_bytes!=0{*effect.actual()=Some(0)}
        if !effect.performed(work)?{return Ok(Default::default())}
        let mut progress=RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()};
        match self.phase {
            0=>{let(a,b)=pair.take().expect("verified pair");self.first=Some(a);self.second=Some(b)},
            1=>{let pages=PairPages::new(2)?;progress.retained_capacity_bytes=pages.directory_bytes();*effect.actual()=Some(progress.retained_capacity_bytes);self.pages=Some(pages)},
            2=>{let page=self.pages.as_mut().expect("directory").admit_page(effect.grant())?;progress.retained_capacity_bytes=page.retained_capacity_bytes;*effect.actual()=Some(page.retained_capacity_bytes)},
            3|4=>{let slot=if self.phase==3{&mut self.first}else{&mut self.second};let original=slot.take().ok_or_else(||ValueError::invariant("stock original leaf is absent"))?;if let Err(original)=self.pages.as_mut().expect("admitted page").push(original){*slot=Some(original);return Err(ValueError::invariant("stock mutation page is full").with_retained_progress(progress))}},
            _=>unreachable!(),
        }
        self.phase+=1;Ok(progress)
    }
    pub(super) fn transfer(&mut self, output:&mut Option<PairPages>,effect:&mut RetainedAllocationEffect<'_>)->Result<Option<RetainedCloneProgress>,ValueError>{
        if self.phase!=5||output.is_some()||self.first.is_some()||self.second.is_some()||self.pages.as_ref().is_none_or(|pages|pages.len()!=2){return Err(ValueError::invariant("stock packet is not the complete ordered pair"))}
        let demand=RetirementDemand{copy_bytes:2*std::mem::size_of::<Option<PairPages>>()+std::mem::size_of::<u8>(),depth:1,..Default::default()};let work=demand.step_work();
        if !retained_clone_grant_admits(effect.grant(),demand)||effect.remaining_work_units()?<work||!effect.performed(work)?{return Ok(None)}
        *output=self.pages.take();self.phase=6;Ok(Some(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))
    }
}
'''
law=r'''
#[cfg(test)]
mod packet_tests {
    use super::*;
    use semio_framework_value::{AuthoringWallet,RetainedCloneGrant,retirement::controlled::ControlledRetirement};
    fn grant()->RetainedCloneGrant { RetainedCloneGrant{maximum_items:32,maximum_copy_bytes:65536,maximum_capacity_bytes:65536,maximum_release_bytes:65536,maximum_depth:64} }
    fn retire<T:semio_framework_value::RetireOwned>(value:T,wallet:&mut AuthoringWallet){
        let mut owner=ControlledRetirement::new(value).unwrap_or_else(|_|panic!("fixture retirement admission"));
        for _ in 0..10000 {
            if owner.terminal_is_empty(){return}
            let (turn,_)=wallet.run_settled(grant(),65536,|effect|owner.step(65536,effect)).unwrap().expect("funded retirement");
            turn.result.expect("original packet retirement");
        }
        panic!("packet did not retire")
    }
    #[test]
    fn ordered_stock_pair_is_one_full_page_and_cancellation_retires_it(){
        let mut wallet=AuthoringWallet::self_funded();
        let a=semio_s_artifact_sourcing_curation_operations::mutations::change_curated_item_count("beam".into(),4);
        let b=semio_s_artifact_sourcing_curation_operations::mutations::change_object_availability("beam".into(),4);
        let mut original=Some((a.clone(),b.clone()));let mut packet=StockPairPages::default();
        let denied=RetainedCloneGrant{maximum_items:0,..grant()};
        let result=wallet.run(denied,65536,|effect|packet.advance(&mut original,effect)).unwrap().expect("denied turn").output.unwrap();
        assert_eq!(result,RetainedCloneProgress::default());assert!(original.is_some());
        for _ in 0..5 { wallet.run(grant(),65536,|effect|packet.advance(&mut original,effect)).unwrap().expect("funded turn").output.unwrap(); }
        assert!(original.is_none());let pages=packet.pages.as_mut().unwrap();
        assert_eq!(pages.iter().collect::<Vec<_>>(),vec![&a,&b]);
        let extra=semio_s_artifact_sourcing_curation_operations::mutations::change_object_availability("other".into(),1);
        let extra=pages.push(extra).expect_err("third item cannot enter the two-item packet");
        retire(extra,&mut wallet);retire(packet,&mut wallet);retire(a,&mut wallet);retire(b,&mut wallet);
    }
}
'''
app=(ROOT/APP).read_text()
if app.count(anchor)!=1 or (ROOT/TARGET).exists():raise SystemExit("live anchor changed or page owner already exists; no files written")
import sys
if "--apply" in sys.argv:raise SystemExit("apply disabled until exact worker/currentness/completion join and native law are ready")
print("Dry run: staging target and mount anchor available; no live writes")
