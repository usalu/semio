 let mut decoded=bridge::CanvasDecodedSource::default();
 let denied=RetainedCloneGrant{maximum_copy_bytes:0,..STOCK};
 assert_eq!(job.turn(denied,|cx|bridge.take_decoded_original_step(&mut decoded,cx)).unwrap(),(false,false));
 assert!(decoded.terminal_is_empty());
 for _ in 0..4 {
     if job.turn(STOCK,|cx|bridge.take_decoded_original_step(&mut decoded,cx)).unwrap().0 {break;}
 }
 assert_eq!(decoded.layers.as_ref().unwrap().len(),2);
 assert_eq!(decoded.rasters.as_ref().unwrap().len(),usize::from(!absent));
 assert!(!decoded.terminal_is_empty());
 let mut released=0;
 for _ in 0..1000 {
     let (closed,bytes)=job.turn(STOCK,|cx|{
         let before=cx.retained_progress().released_bytes;
         let closed=decoded.close_original_step(cx)?;
         Ok((closed,cx.retained_progress().released_bytes-before))
     }).unwrap();
     released+=bytes;
     if closed {break;}
 }
 assert!(decoded.terminal_is_empty()&&released>0);
