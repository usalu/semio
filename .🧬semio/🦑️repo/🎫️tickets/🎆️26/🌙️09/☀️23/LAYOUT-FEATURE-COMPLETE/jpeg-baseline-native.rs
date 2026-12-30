//! 🧪️ Exercises baseline JPEG validation, permissioned source movement and bounded destruction.
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
use semio_framework_pixels_jpeg::{JpegBaselineColor, JpegBaselineVerifier, JpegDecodeError, JpegDecodeInput, JpegDecodeJob, JpegPagedLimits};
use semio_framework_value::{ByteReadSource, RetainedCloneGrant, paged::PagedBytes, retirement::controlled::ControlledRetirement};
use std::path::PathBuf;

const SOURCE_CAP: usize = 64 * 1024 * 1024;
type Original = ControlledRetirement<PagedBytes<SOURCE_CAP>>;
const STOCK: RetainedCloneGrant = RetainedCloneGrant {maximum_copy_bytes: usize::MAX/4, maximum_capacity_bytes: usize::MAX/4,
    maximum_release_bytes: usize::MAX/4, maximum_items: usize::MAX/4, maximum_depth: 64};
const TURN: RetainedCloneGrant = RetainedCloneGrant {maximum_copy_bytes: 64*1024, maximum_capacity_bytes: 16*1024,
    maximum_release_bytes: 16*1024, maximum_items: 256, maximum_depth: 64};
const LIMIT: JpegPagedLimits = JpegPagedLimits {max_pixels: 64 * 1024 * 1024, max_bytes: SOURCE_CAP, max_segments: 65536, max_working_bytes: 16*1024};

fn main() {
    let fixtures = PathBuf::from(std::env::args_os().nth(1).unwrap());
    for (index, row) in std::fs::read_to_string(fixtures.join("cases.tsv")).unwrap().lines().enumerate() {
        let fields: Vec<_> = row.split('\t').collect();
        let data = std::fs::read(fixtures.join(format!("{}.jpg", fields[0]))).unwrap();
        execute(index as u64 + 1, &data, fields[1], fields[2].parse().unwrap(), fields[3].parse().unwrap(), false);
        if fields[0] == "a4-ycbcr-420" {
            execute(index as u64 + 100, &data, fields[1], 2481, 3508, true);
        }
        println!("{} matched {}", fields[0], fields[1]);
    }
    for (index,row) in std::fs::read_to_string(fixtures.join("ordinary.tsv")).unwrap().lines().enumerate() {
        let fields: Vec<_> = row.split(char::from(9)).collect();
        let name = format!("ordinary-{}",fields[0]);
        let all = std::fs::read(fixtures.join(format!("{name}.jpg"))).unwrap();
        let expected = std::fs::read(fixtures.join(format!("{name}.rgba"))).unwrap();
        ordinary(index as u64, all, &expected, fields[1].parse().unwrap(), fields[2].parse().unwrap(), fields[3].parse().unwrap());
        println!("{name}: ordinary raster regression passed");
    }
}

fn ordinary(index:u64, data:Vec<u8>, expected:&[u8], width:u32, height:u32, tolerance:u8) {
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(8400+index),Generation(1),STOCK,semio_framework_job::default_now_us,u64::MAX,u64::MAX);
    let decoder=JpegDecodeJob::new(JpegDecodeInput {data,max_pixels:1<<20,max_bytes:SOURCE_CAP,max_segments:256,max_working_bytes:16<<20})
        .unwrap_or_else(|(error,_)|panic!("ordinary JPEG refused: {error}"));
    let mut state=ControlledRetirement::retain(decoder);
    for _ in 0..10_000 {
        let decoder=state.original_mut().unwrap();
        if decoder.progress().done { break; }
        caller.turn(TURN, |cx| {
            let (result, work)=cx.with_original_effect(TURN,|_,effect|decoder.advance(effect))?.unwrap();
            cx.consume_work(work);
            cx.consume_retained(result.unwrap().1)?;
            Ok(())
        }).unwrap();
    }
    let image=state.original().unwrap().result().unwrap();
    assert_eq!([image.width,image.height],[width,height]);
    assert_eq!(image.pixels.len(),expected.len());
    assert!(image.pixels.iter().zip(expected).all(|(&actual,&want)|actual.abs_diff(want)<=tolerance));
    retire(&mut caller,&mut state);
    caller.retire(STOCK);
}

fn execute(index:u64, data:&[u8], expected:&str, width:u32, height:u32, cancel:bool) {
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(8000+index),Generation(1),STOCK,semio_framework_job::default_now_us,u64::MAX,u64::MAX);
    let mut donor = Original::retain(PagedBytes::try_from_slice(data).unwrap());
    let pointer = donor.original().unwrap().contiguous_at(0).unwrap().as_ptr();
    let denied = RetainedCloneGrant {maximum_copy_bytes: 0, ..TURN};
    let attempt = caller.turn(denied, |cx| {
        let (result, work) = cx.with_original_effect(denied, |_, effect| JpegBaselineVerifier::admit(&mut donor, LIMIT, effect))?.unwrap();
        assert_eq!(work, 0);
        Ok(result.unwrap())
    }).unwrap();
    assert!(attempt.is_none() && donor.original_is_untouched());
    let decoder = caller.turn(TURN, |cx| {
        let (result, work) = cx.with_original_effect(TURN, |_, effect| JpegBaselineVerifier::admit(&mut donor, LIMIT, effect))?.unwrap();
        cx.consume_work(work);
        let (decoder, receipt) = result.unwrap().unwrap();
        cx.consume_retained(receipt)?;
        Ok(decoder)
    }).unwrap();
    assert!(donor.terminal_is_empty());
    let mut verifier = ControlledRetirement::retain(decoder);
    let mut capacity = 0;
    let mut failure = None;
    for _ in 0..2_000_000 {
        let active = verifier.original_mut().unwrap();
        let before = active.progress();
        if cancel && before.phase == "entropy" && before.blocks > 3 {
            caller.cancel().cancel_now();
            caller.turn(TURN, |cx| {
                assert!(cx.is_cancelled());
                active.cancel();
                let (result, work) = cx.with_original_effect(TURN, |_, effect| active.advance(effect))?.unwrap();
                assert_eq!(work, 0);
                assert!(matches!(result,Err(JpegDecodeError::Cancelled)));
                Ok(())
            }).unwrap();
            assert!(matches!(active.verified_baseline(), Err(JpegDecodeError::Cancelled)));
            break;
        }
        let result = caller.turn(TURN, |cx| {
            let (result, work) = cx.with_original_effect(TURN, |_, effect| active.advance(effect))?.unwrap();
            cx.consume_work(work);
            let receipt = active.last_turn_progress();
            cx.consume_retained(receipt)?;
            capacity += receipt.retained_capacity_bytes;
            assert!(capacity <= LIMIT.max_working_bytes);
            match result {
                Ok((progress, _)) => {
                    assert_eq!(progress.pixels, 0);
                    assert!(!matches!(progress.phase, "allocate"|"initialize"|"transform"|"pixels"));
                    assert!(progress.work >= before.work);
                }
                Err(_) => {}
            }
            Ok(result)
        }).unwrap();
        match result {
            Err(error) => {failure=Some(error);break;}
            Ok((progress, _)) if progress.done => break,
            _ => {}
        }
    }
    let active = verifier.original_mut().unwrap();
    let mut returned = Original::empty();
    println!("verification retained {capacity} fixed working bytes");
    if cancel {
        assert!(matches!(active.verified_baseline(), Err(JpegDecodeError::Cancelled)));
        assert!(returned.terminal_is_empty());
    } else {
        match expected {
            "invalid" | "noncanonical" => {
                assert!(matches!(failure, Some(JpegDecodeError::Invalid(_))), "{failure:?}");
                assert!(active.verified_baseline().is_err());
                caller.turn(TURN, |cx| {
                    let (result, work) = cx.with_original_effect(TURN, |_, effect| active.return_baseline_source(&mut returned, effect))?.unwrap();
                    assert!(result.is_err());
                    assert_eq!(work, 0);
                    Ok(())
                }).unwrap();
            }
            _ => {
                if expected == "unsupported" {
                    assert!(matches!(failure, Some(JpegDecodeError::Unsupported(_))), "{failure:?}");
                } else {
                    assert!(failure.is_none(), "{failure:?}");
                    let stamp = active.verified_baseline().unwrap().unwrap();
                    assert_eq!([stamp.width, stamp.height], [width,height]);
                    assert_eq!(stamp.encoded_bytes, data.len());
                    assert_eq!(stamp.color, if expected == "gray" {JpegBaselineColor::Gray} else {JpegBaselineColor::YCbCr});
                }
                for grant in [denied,TURN] {
                    let accepted = caller.turn(grant, |cx| {
                        let (result, work) = cx.with_original_effect(grant, |_, effect| active.return_baseline_source(&mut returned, effect))?.unwrap();
                        let result = result.unwrap();
                        cx.consume_work(work);
                        if let Some(receipt) = result { cx.consume_retained(receipt)?; }
                        Ok(result.is_some())
                    }).unwrap();
                    assert_eq!(accepted,grant.maximum_copy_bytes > 0);
                }
                let recovered = returned.original().unwrap();
                assert_eq!(recovered.contiguous_at(0).unwrap().as_ptr(), pointer);
                assert_eq!(recovered.byte_len(),data.len());
                assert!(data.iter().enumerate().all(|(at,byte)|recovered.byte_at(at)==Some(*byte)));
            }
        }
    }
    retire(&mut caller,&mut verifier);
    retire(&mut caller,&mut returned);
    caller.retire(STOCK);
}

fn retire<T:semio_framework_value::RetireOwned>(caller:&mut OriginalJobFixtureCaller,owner:&mut ControlledRetirement<T>) {
    for _ in 0..100_000 {
        if owner.terminal_is_empty() { break; }
        let grant = RetainedCloneGrant {maximum_release_bytes: 1 << 20, ..TURN};
        caller.retirement_turn(grant, |cx| {
            let body=8192;
            let demand=owner.next_demand(body)?;
            semio_framework_job::close_original_effect_step(cx,demand,|effect|owner.step(body,effect))
        }).unwrap();
    }
    assert!(owner.terminal_is_empty(), "pending retirement: {:?}", owner.next_demand(8192));
}
