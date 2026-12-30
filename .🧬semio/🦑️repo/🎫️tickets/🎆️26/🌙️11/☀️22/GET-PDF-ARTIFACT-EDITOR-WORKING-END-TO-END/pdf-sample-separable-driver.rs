fn mounted(image:&RasterImage,p:Params)->Option<[f64;4]>{
 let source=|dx,dy|Some(apply(p.m,(p.x as f64+dx)/p.sx+p.left,(p.y as f64+dy)/p.sy+p.top));
 sample_image_diagonal(image,p.size,p.opacity,p.m[1]==0.0&&p.m[2]==0.0,source)
}
fn check_counts(image:&RasterImage){
 for (name,m,sx,sy,old_count,new_count) in [
  ("quarter",[0.0,-0.73,0.91,0.0,2.0,33.0],1.0,1.0,16,8),
  ("diagonal",[0.73,0.0,0.0,0.91,2.0,3.0],1.0,1.0,16,8),
  ("general",[0.73,-0.1,0.2,0.91,2.0,3.0],1.0,1.0,16,16),
  ("nonfinite",[0.0,1e308,1e308,0.0,0.0,0.0],1e-320,1e-320,16,17),
 ]{
  let count=std::cell::Cell::new(0);
  let source=|dx,dy|{count.set(count.get()+1);Some(apply(m,(1.0+dx)/sx,(2.0+dy)/sy))};
  let baseline=sample_image(image,[37.0,33.0],0.83,&source);
  let before=count.replace(0);
  let result=sample_image_separable(image,[37.0,33.0],0.83,m[1]==0.0&&m[2]==0.0,m[0]==0.0&&m[3]==0.0,&source);
  assert_eq!(bits(baseline),bits(result));assert_eq!((before,count.get()),(old_count,new_count));
  println!("calls {name} {before} {}",count.get());
 }
}
