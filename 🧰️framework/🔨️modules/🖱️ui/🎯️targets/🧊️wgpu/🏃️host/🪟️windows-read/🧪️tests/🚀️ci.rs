//! 🚀️ Standalone Windows CI probe for the actual launcher, without system clipboard access.
extern crate self as semio_framework_job;
extern crate self as semio_framework_value;

use std::io::Write;
use std::time::{Duration, Instant};

#[derive(Debug)]
pub struct OriginalTurnFailure;
pub struct ValueError;
pub enum ValueRefusalKind { UnsupportedOwner }
impl ValueError { pub fn literal(_: ValueRefusalKind, _: &'static str) -> Self { Self } }
impl From<ValueError> for OriginalTurnFailure { fn from(_: ValueError) -> Self { Self } }
#[derive(Default)]
pub struct RetainedCloneProgress { pub copied_items: usize, pub copied_bytes: usize }
#[derive(Default)]
pub struct RetirementDemand { pub copy_bytes: usize, pub depth: usize }
pub struct Grant { pub maximum_items: usize, pub maximum_depth: usize, pub maximum_copy_bytes: usize }
pub struct StepContext<'a> { marker: std::marker::PhantomData<&'a ()> }
impl StepContext<'_> {
    pub fn should_yield(&self) -> bool { false }
    pub fn retirement_should_yield(&self) -> bool { false }
    pub fn is_cancelled(&self) -> bool { false }
    pub fn retained_grant(&self) -> Grant { Grant { maximum_items: 1, maximum_depth: 1, maximum_copy_bytes: 4096 } }
    pub fn consume_retained(&mut self, _: RetainedCloneProgress) -> Result<(), OriginalTurnFailure> { Ok(()) }
    pub fn consume_fuel(&mut self, _: u64) {}
}
pub enum ClipboardReadProgress { Pending, Absent, Data(usize), End }
pub trait BoundedClipboardReadPort {
    fn read(&mut self, destination: &mut [u8], cx: &mut StepContext<'_>) -> Result<ClipboardReadProgress, OriginalTurnFailure>;
    fn close(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure>;
}

#[path = "../🦀️.rs"]
mod windows_read;

fn main() {
    if std::env::args().nth(1).as_deref() == Some(windows_read::WINDOWS_CLIPBOARD_READ_FLAG) {
        let mode = std::env::var("SEMIO_WINDOWS_TEST_CASE").unwrap();
        let mut stdout = std::io::stdout().lock();
        match mode.as_str() {
            "absent" => stdout.write_all(&[0]).unwrap(),
            "empty" => stdout.write_all(&[1]).unwrap(),
            "large" => { stdout.write_all(&[1]).unwrap(); for _ in 0..1024 { stdout.write_all(&[b'x'; 1024]).unwrap(); } }
            "invalid" => stdout.write_all(&[7]).unwrap(),
            "cancel" => std::thread::sleep(Duration::from_secs(30)),
            _ => panic!("unknown synthetic response"),
        }
        return;
    }
    windows_read::configure_native_clipboard_helper().unwrap();
    assert!(windows_read::clipboard_helper_available());
    for mode in ["absent", "empty", "large", "invalid", "cancel"] {
        std::env::set_var("SEMIO_WINDOWS_TEST_CASE", mode);
        let mut port = windows_read::WindowsClipboardReadPort::default();
        let mut cx = StepContext { marker: std::marker::PhantomData };
        let mut buffer = [0u8; 1024];
        let mut bytes = 0usize;
        let deadline = Instant::now() + Duration::from_secs(15);
        let mut complete = false;
        loop {
            assert!(Instant::now() < deadline, "{mode} read deadline");
            match port.read(&mut buffer, &mut cx) {
                Ok(ClipboardReadProgress::Pending) if mode == "cancel" => break,
                Ok(ClipboardReadProgress::Pending) => std::thread::sleep(Duration::from_millis(1)),
                Ok(ClipboardReadProgress::Absent) => { assert_eq!(mode, "absent"); complete = true; break; }
                Ok(ClipboardReadProgress::Data(count)) => { assert_eq!(mode, "large"); assert!(buffer[..count].iter().all(|byte| *byte == b'x')); bytes += count; }
                Ok(ClipboardReadProgress::End) => { assert!(mode == "empty" || mode == "large"); complete = true; break; }
                Err(_) => { assert_eq!(mode, "invalid"); break; }
            }
        }
        if mode == "large" { assert_eq!(bytes, 1024 * 1024); }
        if matches!(mode, "absent" | "empty" | "large") { assert!(complete); }
        let demand = port.close_demand().unwrap_or_else(|_| panic!("close demand"));
        assert!(demand.copy_bytes > 0);
        while !port.close(&mut cx).unwrap() { assert!(Instant::now() < deadline, "{mode} close deadline"); std::thread::sleep(Duration::from_millis(1)); }
        assert!(port.close(&mut cx).unwrap());
    }
    println!("Windows bounded clipboard child probe passed");
}
