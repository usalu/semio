mod semio_ui_prepared {
    #[derive(Debug)] pub struct PreparedRasterProducer(pub String);
    #[derive(Debug)] pub struct PreparedRasterRejected(pub bool);
    impl PreparedRasterRejected { pub fn into_content_refusal(mut self)->Self { self.0=true; self } }
    pub struct PreparedRasterReservation(pub String);
    impl PreparedRasterReservation {
        pub fn try_reserve_source(key:String,_:usize)->Result<Self,PreparedRasterRejected>{ if key=="busy" {Err(PreparedRasterRejected(false))} else {Ok(Self(key))} }
        pub fn reject(self,_:&'static str,_:Vec<u8>)->PreparedRasterRejected{PreparedRasterRejected(false)}
        pub fn reject_with_retained(self,_:&'static str,_:Vec<u8>,_:Vec<u8>)->PreparedRasterRejected{PreparedRasterRejected(false)}
        pub fn claim_with_retained(self,_:u32,_:u32,b:Vec<u8>)->Result<(Self,Vec<u8>),PreparedRasterRejected>{Ok((self,b))}
        pub fn finalize(self,_:Vec<u8>,_:Vec<u8>,_:u32,_:u32)->Result<(PreparedRasterProducer,String),PreparedRasterRejected>{ Ok((PreparedRasterProducer(self.0.clone()),self.0)) }
    }
}
use semio_ui_prepared::PreparedRasterReservation;
const RASTER_UPLOAD_BYTE_CAPACITY:usize=1024;
fn decode_canvas_image_source(s:&str)->Option<Vec<u8>> { if s=="bad" {None} else {Some(s.as_bytes().to_vec())} }
mod semio_framework_intrinsic_size { pub fn raster_dimensions(_: &[u8])->Result<(u32,u32),()> { Ok((1,1)) } }
fn decode_canvas_image_bytes(b:&[u8])->Option<(Vec<u8>,u32,u32)> { if b==b"decode" {None} else if b==b"shape" {Some((vec![0;4],2,1))} else {Some((vec![0;4],1,1))} }
include!("canvas-raster-prepare-private-dec13.rs");
#[test] fn prepares_or_returns_owned_refusal() {
 let (p,key)=prepare_canvas_raster_private("k".into(),"valid").unwrap(); assert_eq!(p.0,key);
 assert!(prepare_canvas_raster_private("k".into(),"bad").unwrap_err().0);
 assert!(prepare_canvas_raster_private("k".into(),"decode").unwrap_err().0);
 assert!(prepare_canvas_raster_private("k".into(),"shape").unwrap_err().0);
 assert!(!prepare_canvas_raster_private("busy".into(),"valid").unwrap_err().0);
}
