use std::{sync::Arc,task::Waker};
use semio_framework::{MediaType,MediaClass,MediaForm,kernel::Effect};
use semio_framework_job::{Generation, Operation, OperationId, OriginalTurnFailure, RevisionId, StepContext};
use semio_plugin_original_job_ownership::ArtifactReservedHostPort;
use semio_framework_value::RetainedCloneProgress;
use semio_plugin_actor_host::{Host,requests::{OwnedRequestRefusal,RequestRegistry}};
use semio_s_artifact_draw_drawing_model::DrawingImageAsset;
use reserved_blob_pages::{ReservedBlobPageExchange,exchange::PageRequest,guard::SourceGuard};
use blob::blob_flow::DrawBlobFlow;

#[derive(serde::Deserialize)]
struct Law { width:u32, height:u32, turns:usize, actor:u32 }
#[derive(serde::Deserialize)]
struct Evidence { pages:Vec<String>, root:String }

fn dispatch(port:&ReservedBlobPageExchange, host:&Host, actor:u32, cx:&mut StepContext<'_>) -> Result<(),OriginalTurnFailure> {
    let mounted=port.mounted_operation().unwrap();
    let scope=(actor,mounted.operation.0,mounted.generation.0);
    let Some((result,work))=cx.with_original_source_effect(cx.retained_grant(),|_,effect| {
        let mut progress=RetainedCloneProgress::default();
        let admission=port.actor_submit(|PageRequest{scope:page,bytes}| {
            assert_eq!(scope,(page.instance,page.operation,page.generation));
            match host.blob_write_retained_inert_funded(MediaType{class:MediaClass::Data,form:MediaForm::Value},bytes,effect) {
                Ok((receiver,paid))=>{progress=paid;Ok(receiver)}
                Err(OwnedRequestRefusal::Deferred(_,bytes))=>Err((None,PageRequest{scope:page,bytes})),
                Err(OwnedRequestRefusal::Fault(fault,_,bytes))=>Err((Some(fault),PageRequest{scope:page,bytes})),
            }
        });
        match admission {
            Ok(_)|Err(None)=>Ok(progress),
            Err(Some(fault))=>Err(OriginalTurnFailure::from(fault)),
        }
    })? else { return Ok(()) };
    cx.consume_work(work);
    cx.consume_retained(result?)?;
    Ok(())
}

fn exercise(cancel:bool) {
    let law:Law=serde_json::from_str(include_str!(env!("DRAW_FLOW_LAW"))).unwrap();
    let evidence:Evidence=serde_json::from_str(include_str!(env!("DRAW_FLOW_EVIDENCE"))).unwrap();
    let mut caller=fixture::OriginalFixtureCaller::admit().unwrap();
    let registry=RequestRegistry::new().for_instance(law.actor);
    let host=Host::new(registry.clone());
    let (port, mut flow)=caller.host_turn(|cx| {
        let guard=SourceGuard::capture_parent(cx)?;
        let port=Arc::new(ReservedBlobPageExchange::new(cx.original_source_turn_identity().unwrap()));
        let mounted=Operation::new(OperationId(7311),RevisionId(17),Generation(9),21);
        assert_ne!(mounted.operation,cx.operation());
        assert_ne!(mounted.generation,cx.generation());
        port.bind_mounted_operation(mounted)?;
        assert_eq!(port.mounted_operation(),Some(mounted));
        Ok((Arc::clone(&port),DrawBlobFlow::new(port,guard,law.actor,mounted.operation.0,mounted.generation.0)))
    }).unwrap();
    let samples=(0..law.width*law.height).map(|i|[i as u8,(i>>8) as u8,17,255]);
    let mut asset=Some(DrawingImageAsset{width:law.width,height:law.height,samples:semio_framework_value_persistent::list::PagedList::try_from_iter(samples).unwrap(),blob:None});
    let mut page=0;
    let mut cancelled_request=None;
    let mut completed=false;
    let mut fill_turns=0;
    let mut phase_turns=[0usize;32];
    let window=option_env!("DRAW_FLOW_BATCH").and_then(|value|value.parse::<usize>().ok()).unwrap_or(1);
    for turn in 0..law.turns {
        phase_turns[flow.fixture_phase()]+=1;
        let result=caller.host_turn(|cx|{
            for _ in 0..window {
                let fuel=cx.fuel_remaining();
                let progress=cx.retained_progress();
                let result=flow.advance(&mut asset,cx)?;
                if result.is_some()||cx.should_yield()||(cx.fuel_remaining()==fuel&&cx.retained_progress()==progress){return Ok(result)}
            }
            Ok(None)
        }).unwrap_or_else(|e|panic!("advance at {turn} and page {page}: {e:?}"));
        if result.is_some() {
            assert_eq!(page,evidence.pages.len());
            assert!(asset.is_none());
            completed=true;
            fill_turns=turn+1;
            break;
        }
        caller.host_turn(|cx|dispatch(&port,&host,law.actor,cx)).unwrap();
        for effect in registry.drain() {
            let Effect::BlobWrite{req,bytes,..}=effect else {panic!("unexpected host effect")};
            let index=u32::from_be_bytes(bytes[4..8].try_into().unwrap());
            let digest=semio_framework_hash::hash(&bytes).to_hex().to_string();
            assert_eq!(digest,evidence.pages[page]);
            assert_eq!(index as usize,evidence.pages.len()-page-1);
            page+=1;
            let response=format!(r#"{{"index":{index},"hash":"{digest}"}}"#).into_bytes();
            if cancel {
                cancelled_request=Some((req,response));
            } else {
                assert!(registry.resolve_original(req,&mut Some(Ok(response))));
                registry.release_completed(req);
            }
        }
        if cancelled_request.is_some(){ break; }
    }
    if cancel {
        let (req,response)=cancelled_request.expect("one actor request awaiting receipt");
        for _ in 0..5 {assert!(caller.host_turn(|cx|flow.advance(&mut asset,cx)).unwrap().is_none());}
        flow.begin_close();
        let mut closed=false;
        let mut cancellation=semio_plugin_actor_host::requests::DrainedRequestCancellation::new();
        for _ in 0..law.turns {
            if caller.host_turn(|cx|cx.with_original_retirement(|cx|flow.close(cx))).unwrap() { closed=true;break; }
            caller.host_turn(|cx|cx.with_original_retirement(|cx|{let grant=cx.retained_grant();let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|host.cancel_retained_step(&mut cancellation,effect))? else{return Ok(())};cx.consume_fuel(work as u64);let step=result.map_err(OriginalTurnFailure::from)?;cx.consume_retained(step.progress())?;Ok(())})).unwrap();
        }
        assert!(cancellation.terminal_is_empty());
        assert!(closed && flow.terminal_is_empty() && port.terminal_is_empty());
        assert!(asset.is_none());
        let mut late=Some(Ok(response));
        assert!(!registry.resolve_original(req,&mut late));
        assert!(late.is_some());
    } else {
        assert!(completed,"producer failed to complete after {page} pages");
        assert!(caller.host_turn(|cx|flow.take_asset(&mut asset,cx)).unwrap());
        assert!(caller.host_turn(|cx|flow.release_port(cx)).unwrap());
        assert!(port.terminal_is_empty());
        let compact=asset.take().unwrap();
        assert!(compact.samples.is_empty());
        let raster=compact.blob.unwrap();
        assert_eq!((raster.width,raster.height),(law.width,law.height));
        assert_eq!(raster.blob.pages as usize,evidence.pages.len());
        assert_eq!(raster.blob.size,u64::from(law.width)*u64::from(law.height)*4);
        assert!(raster.blob.root.bytes().eq(evidence.root.bytes()));
        println!("{} × {} raster, {} bytes, {} pages, {fill_turns} producer turns",law.width,law.height,raster.blob.size,page);
        println!("Paid turns per phase {phase_turns:?}");
    }
    caller.retire_host().unwrap();
}

#[test]
fn real_registry_receipts_release_exact_compact_raster(){exercise(false)}
#[test]
fn cancelled_real_request_never_releases_raster(){exercise(true)}
