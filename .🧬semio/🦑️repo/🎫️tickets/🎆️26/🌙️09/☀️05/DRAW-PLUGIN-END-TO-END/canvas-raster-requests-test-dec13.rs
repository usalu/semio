use std::cell::RefCell;
const RASTER_UPLOAD_KEY_BYTE_CAPACITY: usize = 128;
const RASTER_UPLOAD_BYTE_CAPACITY: usize = 128;
#[derive(Debug, PartialEq, Eq)]
enum RasterUploadRefusal { Busy, Invalid(&'static str) }
thread_local! { static CALLS: RefCell<Vec<String>> = RefCell::new(Vec::new()); static BUSY: RefCell<bool> = RefCell::new(false); }
fn queue_canvas_image_upload_sized(surface: &str, layer: &str, _: &str) -> (Result<String, RasterUploadRefusal>, Option<(u32,u32)>) {
    if BUSY.with(|busy| *busy.borrow()) { return (Err(RasterUploadRefusal::Busy), None) }
    let key = format!("canvas-image:{surface}:{layer}");
    CALLS.with(|calls| calls.borrow_mut().push(key.clone()));
    (Ok(key), None)
}
include!("canvas-raster-requests-dec13.rs");
#[test]
fn private_failure_and_ordered_retry() {
    let mut abandoned = CanvasRasterRequests::new(1, 100);
    abandoned.collect("s", "a", "data:a").unwrap();
    assert_eq!(abandoned.collect("s", "b", "data:b"), Err(CanvasRasterRequestError::Capacity));
    drop(abandoned);
    CALLS.with(|calls| assert!(calls.borrow().is_empty()));
    let mut requests = CanvasRasterRequests::new(2, 100);
    assert_eq!(requests.collect("s", "a", "data:a").unwrap(), "canvas-image:s:a");
    assert_eq!(requests.collect("s", "a", "data:b"), Err(CanvasRasterRequestError::DuplicateKey));
    assert_eq!(requests.collect("s", "b", "file:b"), Err(CanvasRasterRequestError::Invalid));
    requests.collect("s", "b", "data:b").unwrap();
    BUSY.with(|busy| *busy.borrow_mut() = true);
    assert_eq!(requests.publish_next(), Err(RasterUploadRefusal::Busy));
    CALLS.with(|calls| assert!(calls.borrow().is_empty()));
    BUSY.with(|busy| *busy.borrow_mut() = false);
    assert_eq!(requests.publish_next(), Ok(true));
    assert_eq!(requests.publish_next(), Ok(true));
    assert_eq!(requests.publish_next(), Ok(false));
    CALLS.with(|calls| assert_eq!(&*calls.borrow(), &["canvas-image:s:a", "canvas-image:s:b"]));
}
#[test]
fn collection_checks_bytes_and_key_collision() {
    let mut requests = CanvasRasterRequests::new(2, 8);
    assert!(requests.collect("s", "a", "data:a").is_ok());
    assert_eq!(requests.collect("s", "b", "data:b"), Err(CanvasRasterRequestError::Capacity));
    let mut requests = CanvasRasterRequests::new(2, 100);
    requests.collect("s:x", "y", "data:a").unwrap();
    assert_eq!(requests.collect("s", "x:y", "data:b"), Err(CanvasRasterRequestError::DuplicateKey));
}
