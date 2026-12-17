#[allow(dead_code)]
fn staged_pdf_paged_raster_sample_regression() {
 use semio_s_artifact_draw_drawing_scene::raster::RasterSceneAsset;
 use semio_s_artifact_draw_drawing_io::byte_writer::physical_close;
 use semio_framework_pixels::{PagedRaster,retirement::PagedRasterLease};
 use std::sync::Arc;
 let pixels=1367usize;
 for alpha in [false,true] {
  let mut samples=PagedList::new();
  for i in 0..pixels { samples.push([(i%251)as u8,((i*3)%253)as u8,((i*7)%255)as u8,(255-i%256)as u8]); }
  let image=Arc::new(PagedRaster{width:pixels as u32,height:1,samples});
  let plan=DocumentScenePlan{assets:vec![RasterSceneAsset{id:"sample".into(),image:image.clone()}],nodes:vec![]};
  let mut job=PdfWriteJob::new(plan,PdfWriteLimits{view_box:[0.,0.,1.,1.],max_output_bytes:1<<20,max_work:1<<20});
  job.owners.records.push(Record{asset:Some(0),..Default::default()});
  job.phase=33;job.function_alpha=alpha;
  let mut actual=Vec::new();
  while job.phase==33 {
   job.step(&mut Storage::Standalone).unwrap();
   actual.extend_from_slice(&job.pending.bytes[..job.pending.len]);
   job.pending.at=job.pending.len;
  }
  let expected=(0..pixels).flat_map(|i|{let p=[(i%251)as u8,((i*3)%253)as u8,((i*7)%255)as u8,(255-i%256)as u8];if alpha{vec![p[3]]}else{p[..3].to_vec()}}).collect::<Vec<_>>();
  assert_eq!(actual,expected);
  job.cancel();let(retired,output)=job.into_retirement();assert!(output.is_none());physical_close(retired);physical_close(PagedRasterLease(image));
 }
}
