mod scene_interaction { pub use crate::producer::{CanvasMountedProducer,CanvasMountedProducerLimits}; }
#[derive(Default)]
struct UiDocumentFrameCursor { producer:Option<Box<dyn UiDocumentProducerRetirement>> }

#[test]
fn frame_admission_funds_actual_producer_and_preserves_cancelled_pending(){
    let mut job=caller();let mut cursor=UiDocumentFrameCursor::default();let mut limits=Some(limits());let mut pending=None;
    let mut denied=STOCK;denied.maximum_items=0;
    job.turn(denied,|cx|{let(done,advanced)=cursor.install_canvas_producer_original_step(&mut limits,&mut pending,cx)?;assert!(!done&&!advanced);Ok(())}).unwrap();
    assert!(limits.is_some()&&pending.is_none()&&cursor.producer.is_none());
    for _ in 0..100 {job.turn(STOCK,|cx|{cursor.install_canvas_producer_original_step(&mut limits,&mut pending,cx)?;Ok(())}).unwrap();if pending.is_some(){break}}
    assert!(limits.is_none()&&pending.is_some()&&cursor.producer.is_none());
    for _ in 0..100 {job.turn(STOCK,|cx|{cursor.install_canvas_producer_original_step(&mut limits,&mut pending,cx)?;Ok(())}).unwrap();if cursor.producer.is_some(){break}}
    assert!(limits.is_none()&&pending.is_none()&&cursor.producer.is_some());
    job.turn(STOCK,|cx|cx.with_original_retirement(|cx|{assert!(cx.charge_retirement_retained_item(std::mem::size_of::<Option<Box<dyn UiDocumentProducerRetirement>>>(),0,0)?);pending=cursor.producer.take();Ok(())})).unwrap();
    for _ in 0..1000 {if pending.is_none()&&limits.is_none(){break}job.turn(STOCK,|cx|cx.with_original_retirement(|cx|{UiDocumentFrameCursor::close_canvas_producer_admission_original_step(&mut limits,&mut pending,cx)?;Ok(())})).unwrap()}
    assert!(pending.is_none()&&limits.is_none());job.retire(STOCK);
}

#[test]
fn frame_admission_cancel_before_reserve_retires_limits(){
    let mut job=caller();let mut limits=Some(limits());let mut pending=None;
    for _ in 0..100 {if limits.is_none(){break}job.turn(STOCK,|cx|cx.with_original_retirement(|cx|{UiDocumentFrameCursor::close_canvas_producer_admission_original_step(&mut limits,&mut pending,cx)?;Ok(())})).unwrap()}
    assert!(limits.is_none()&&pending.is_none());job.retire(STOCK);
}

#[test]
fn frame_admission_cancel_after_reserve_keeps_box_until_funded(){
    let mut job=caller();let mut cursor=UiDocumentFrameCursor::default();let mut limits=Some(limits());let mut pending=None;
    for _ in 0..100 {job.turn(STOCK,|cx|{cursor.install_canvas_producer_original_step(&mut limits,&mut pending,cx)?;Ok(())}).unwrap();if pending.is_some(){break}}
    assert!(pending.is_some()&&limits.is_none());
    let mut denied=STOCK;denied.maximum_items=0;
    job.turn(denied,|cx|cx.with_original_retirement(|cx|{UiDocumentFrameCursor::close_canvas_producer_admission_original_step(&mut limits,&mut pending,cx)?;Ok(())})).unwrap();
    assert!(pending.is_some());
    for _ in 0..1000 {if pending.is_none(){break}job.turn(STOCK,|cx|cx.with_original_retirement(|cx|{UiDocumentFrameCursor::close_canvas_producer_admission_original_step(&mut limits,&mut pending,cx)?;Ok(())})).unwrap()}
    assert!(pending.is_none());job.retire(STOCK);
}
