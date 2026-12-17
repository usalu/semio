use super::*;
use crate::effect;
use semio_framework_value::RetainedCloneGrant;
fn grant(bytes:usize)->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:bytes,maximum_capacity_bytes:bytes,maximum_release_bytes:bytes,maximum_depth:1}}
#[test]
fn fresh_real_metadata_receives_producer_only_after_paid_page() {
 let mut input=PreparedRenderInput{raster_producers:PreparedFixedList::default(),uploads:Vec::new(),limits:Limits{max_upload_items:4},preview_generation:42};
 let (producer,key)=PreparedRasterProducer::try_admit("canvas:image:a".to_owned(),vec![1,2,3,4],1,1).ok().unwrap();drop(key);
 let (producer,_)=input.try_admit_preallocated_frame_raster_producer(producer).err().unwrap();assert_eq!(input.raster_producers.len(),0);assert!(!input.frame_raster_page_ready());
 let demand=input.next_frame_raster_page_demand().unwrap();let bytes=demand.capacity_bytes;assert!(bytes>0);let mut marker=None;let denied=effect::with_effect(grant(bytes-1),100,&mut marker,|e|input.prepare_frame_raster_page(e)).unwrap();assert!(denied.is_none());assert_eq!(marker,None);assert!(!input.frame_raster_page_ready());
 let mut marker=Some(7);let denied=effect::with_effect(grant(bytes),100,&mut marker,|e|input.prepare_frame_raster_page(e)).unwrap();assert!(denied.is_none());assert_eq!(marker,Some(7));assert!(!input.frame_raster_page_ready());
 let mut marker=None;let progress=effect::with_effect(grant(bytes),100,&mut marker,|e|input.prepare_frame_raster_page(e)).unwrap().unwrap();assert_eq!(marker,Some(bytes));assert_eq!(progress.retained_capacity_bytes,bytes);assert!(input.frame_raster_page_ready());assert_eq!(input.raster_producers.len(),0);
 input.try_admit_preallocated_frame_raster_producer(producer).ok().unwrap();assert_eq!(input.raster_producers.len(),1);let mut producer=input.raster_producers.pop().unwrap();producer.begin_close();for _ in 0..10000 {if producer.terminal_is_empty(){break}let q=producer.next_close_demands(1<<20).unwrap();producer.close_step(q).unwrap();}assert!(producer.terminal_is_empty());
 assert_eq!(input.raster_producers.next_close_release_byte_demand().unwrap(),bytes);let mut marker=None;effect::with_effect(grant(bytes),100,&mut marker,|e|{assert!(e.performed(1).unwrap());input.raster_producers.release_backing_step();});assert_eq!(input.raster_producers.next_close_release_byte_demand().unwrap(),0);
}
