//! 🧪️ Runs the isolated sparse draft against the real existing sampler.
#[path = "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🖼️row-thumbnail/🦀️.rs"]
mod existing;
use existing::{sample, Cells, SIDE};
#[path = "sparse-thumbnail-draft.rs"]
mod draft;
use draft::SparseThumbnailJob;
use std::sync::Arc;
fn main(){
 let args:Vec<_>=std::env::args().collect();let source=Arc::new(std::fs::read(&args[1]).unwrap());let width:usize=args[2].parse().unwrap();let height:usize=args[3].parse().unwrap();let budget:usize=args[4].parse().unwrap();let baseline=sample(&source,width,height).unwrap();
 let mut job=SparseThumbnailJob::new(Arc::clone(&source),|v:&Arc<Vec<u8>>|v.as_slice(),width,height).unwrap_or_else(|_|panic!("fixture rejected"));assert_eq!(job.advance(0).unwrap().work,0);assert!(job.take().is_none());let mut previous=0;let mut turns=0usize;
 while !job.done(){let progress=job.advance(budget).unwrap();assert!(progress.work>0&&progress.work<=budget.min(draft::SPARSE_THUMBNAIL_TURN_WORK));assert!(progress.completed_cells>=previous);previous=progress.completed_cells;turns+=1;assert!(turns<=width*height*5+512)}let(cells,owner)=job.take().unwrap();assert!(Arc::ptr_eq(&source,&owner));let restored=existing::decode(&existing::data_url(&cells)).unwrap();assert_eq!(restored,cells,"fixture colours must survive the existing indexed PNG path");for (before,after) in baseline.iter().zip(cells){if before[3]!=0{assert_eq!(*before,after,"baseline visible cells must remain exact")}}
 let mut cancelled=SparseThumbnailJob::new(Arc::clone(&source),|v:&Arc<Vec<u8>>|v.as_slice(),width,height).unwrap_or_else(|_|panic!("fixture rejected"));cancelled.advance(1).unwrap();let returned=cancelled.cancel().unwrap();assert!(Arc::ptr_eq(&source,&returned));assert!(cancelled.take().is_none());
 let parent=Arc::new(());let foreign_parent=Arc::new(());let foreign_image=Arc::new(Vec::<u8>::new());
 let mut cursor=draft::SparseThumbnailCursor::new(&parent,&source,source.as_slice(),width,height).unwrap();assert!(cursor.cells().is_none());
 assert!(cursor.advance(&foreign_parent,&source,source.as_slice(),1).is_err());assert!(cursor.advance(&parent,&foreign_image,source.as_slice(),1).is_err());assert!(cursor.cells().is_none());
 while !cursor.done(){let progress=cursor.advance(&parent,&source,source.as_slice(),budget).unwrap();assert!(progress.work>0&&progress.work<=budget.min(draft::SPARSE_THUMBNAIL_TURN_WORK));}
 assert_eq!(*cursor.cells().unwrap(),cells,"reborrowed cursor and owning job must agree");
 print!("{{\"turns\":{},\"cells\":[",turns);for (at,pixel) in cells.iter().enumerate(){if at>0{print!(",")}print!("[{},{},{},{}]",pixel[0],pixel[1],pixel[2],pixel[3]);}println!("]}}");
}
