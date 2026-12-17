extern crate self as semio_renderer_wgpu_host_base;
#[path="native-archive-io.rs"]mod io;
pub struct Pool;
pub fn renderer_worker_pool()->Pool{Pool}
impl Pool{pub fn try_submit(&self,lane:semio_framework_async::Lane,job:semio_framework_async::Job)->Result<(),semio_framework_async::WorkerSubmitError>{assert!(matches!(lane,semio_framework_async::Lane::Io));std::thread::spawn(job);Ok(())}}
#[test]fn offloaded_result_panic_and_cancel_settle(){let cancel=semio_framework_async::CancelToken::root_now();assert_eq!(semio_framework_async::block_on(io::archive_io(&cancel,||42)).unwrap(),42);assert!(semio_framework_async::block_on(io::archive_io(&cancel,||panic!("fixture"))).is_err());cancel.cancel_now();assert!(semio_framework_async::block_on(io::archive_io(&cancel,||42)).is_err());}
