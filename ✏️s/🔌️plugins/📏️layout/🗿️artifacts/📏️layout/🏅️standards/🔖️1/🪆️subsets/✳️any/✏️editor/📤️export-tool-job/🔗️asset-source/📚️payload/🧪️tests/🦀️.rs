//! 🧪️ The page view reads a real original retained worker payload without coalescing it.
use super::*;
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller, receive_original_retained_work};
use semio_framework_job_payload::{JobPayloadStream, RetainedPayloadBuilder};
use semio_framework_value::RetainedCloneGrant;

fn grant() -> RetainedCloneGrant { RetainedCloneGrant { maximum_items: 4096, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 64 } }

#[test]
fn real_worker_payload_pages_are_borrowed_and_closed() {
    let fixture: serde_json::Value=serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let length=fixture["length"].as_u64().unwrap()as usize;let modulus=fixture["modulus"].as_u64().unwrap()as usize;
    let source:Vec<u8>=(0..length).map(|index|(index%modulus)as u8).collect();
    let mut caller=OriginalJobFixtureCaller::admit(OperationId(4201),Generation(1),grant(),semio_framework_job::default_now_us,u64::MAX,1<<20);caller.retain_dispatch().unwrap();
    let mut builder=RetainedPayloadBuilder::new(JobPayloadStream::CommitOutput);let mut cursor=0;
    for _ in 0..10000 {
        if builder.published().is_some(){break;}
        caller.turn(grant(),|cx|{
            let turn=if !builder.is_initialized(){builder.advance_initialization(cx)}else if cursor<source.len(){builder.append_original(cx,&source,&mut cursor)}else{builder.seal(cx)};
            receive_original_retained_work(cx,turn)?;Ok(())
        }).unwrap();
    }
    let payload=builder.published().expect("original payload sealed");assert!(payload.page_count()>1);assert_eq!(payload.len(),length);
    let first=payload.page(0).unwrap().as_ptr();let view=RetainedPayloadBytes::new(payload);assert_eq!(view.byte_len(),length);assert!(view.contiguous_bytes().is_none());
    for range in fixture["ranges"].as_array().unwrap(){let offset=range[0].as_u64().unwrap()as usize;let requested=range[1].as_u64().unwrap()as usize;let mut result=vec![0xa5;requested];let actual=view.read_bytes(offset,&mut result);let expected=requested.min(length.saturating_sub(offset));let start=offset.min(length);assert_eq!(actual,expected);assert_eq!(&result[..actual],&source[start..start+actual]);assert!(result[actual..].iter().all(|byte|*byte==0xa5));if offset==16380{let hex:String=result[..actual].iter().map(|byte|format!("{byte:02x}")).collect();assert_eq!(hex,fixture["crossPageHex"].as_str().unwrap());}}
    assert_eq!(view.byte_at(0),Some(source[0]));assert_eq!(view.byte_at(length),None);assert_eq!(payload.page(0).unwrap().as_ptr(),first);
    let mut position=PackageAssetPosition::default();let mut result=[0u8;20];let mut filled=0;let mut steps=0;
    while filled<result.len(){
        let part=caller.turn(grant(),|cx|cx.with_original_work_loan(1,u64::MAX,|cx|{
            let g=cx.retained_grant();
            let Some((turn,work))=cx.with_original_source_effect(g,|_,effect| -> Result<Option<Option<usize>>, ValueError> {
                if !effect.performed(1)? {return Ok(None);}
                Ok(Some(view.copy_asset_step(16380+filled,&mut result[filled..],&mut position)?))
            })? else{return Ok(None)};
            cx.consume_work(work);Ok(turn?)
        })).unwrap().unwrap();
        assert_eq!(part.unwrap_or(0),fixture["crossPageSteps"][steps].as_u64().unwrap() as usize);
        if let Some(count)=part {filled+=count;}
        steps+=1;assert!(steps<=3);
    }
    assert_eq!(steps,3);assert_eq!(&result[..],&source[16380..16400]);
    for _ in 0..10000 {if builder.terminal_is_empty(){break;}caller.turn(grant(),|cx|cx.with_original_retirement(|cx|{let g=cx.retained_grant();let Some((turn,work))=cx.with_original_source_effect(g,|_,effect|builder.close_step(effect))? else{return Ok(())};cx.consume_work(work);let progress=match &turn.result{Ok(step)=>step.progress(),Err(error)=>error.retained_progress()};cx.consume_retained(progress)?;turn.result?;Ok(())})).unwrap();}
    assert!(builder.terminal_is_empty());drop(builder);caller.retire(grant());
}
