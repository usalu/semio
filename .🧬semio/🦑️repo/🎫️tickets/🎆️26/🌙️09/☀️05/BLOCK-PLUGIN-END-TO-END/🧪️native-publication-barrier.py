from pathlib import Path
import shutil
import json
import os
import subprocess
from tempfile import TemporaryDirectory

root = Path.cwd()
source = next((root / "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer").rglob("🔒️publication-barrier.rs"))
generated = Path(__file__).parent / "🗑️generated"
generated.mkdir(exist_ok=True)
with TemporaryDirectory(prefix="publication-barrier-", dir=generated) as work:
    binary = Path(work) / ("barrier.exe" if os.name == "nt" else "barrier")
    rustc = shutil.which("rustc") or str(next(Path.home().glob(".rustup/toolchains/*/bin/rustc")))
    subprocess.run([rustc, "--edition=2024", "--crate-name", "publication_barrier", "--test", source, "-o", binary], check=True)
    subprocess.run([binary], check=True)

background = source.parent / "🦀️.rs"
text = background.read_text()
seam = text[text.index("type QueryPublications ="):text.index("fn publish(")]
harness = r"""
extern crate self as semio_renderer_wgpu_host_base;
extern crate self as semio_renderer_wgpu_kernel_protocol;
#[derive(Debug,PartialEq)] pub struct Token { pub receiver:u32,pub operation:u64,pub generation:u64 }
#[derive(Debug,PartialEq)] pub struct TypedOperationResultPage { pub token:Token,pub lane:u8 }
mod operation_custody { pub fn terminal_lane(lane:u8)->bool { matches!(lane,9|10|11) } pub fn terminal(_:u32,_:u64,_:u64) {} pub fn refuse(_:u32) {} }
pub static WAKES: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
pub fn wake_host() { WAKES.fetch_add(1, std::sync::atomic::Ordering::Relaxed); }
#[path = MODULE] mod publication_barrier;
mod wrapped {
    use std::sync::Mutex;
    use crate::publication_barrier::{PublicationLease, PublicationStore};
    #[derive(Default, Debug, PartialEq)] pub struct BackgroundPublication { pub frames:Vec<u8>,pub typed_results:Vec<u8>,pub effects:Vec<u8>,pub fault:Option<String>,pub resync:bool }
    #[derive(Debug, PartialEq)] pub struct ExchangeOutcome { pub frames: u8, pub surfaces: u8, pub ingress: u8, pub effects: u8, pub typed: u8, pub typed_results:Vec<crate::TypedOperationResultPage> }
    pub type ProgramFault = String;
    SEAM
    #[test]
    fn live_mutex_seam_orders_and_restores_full_outcome() {
        publications().publication_mut(1).frames.push(1);
        assert!(!reserve_query_publication(1));
        assert_eq!(publications().take_background(1).unwrap().frames, vec![1]);
        assert!(reserve_query_publication(1));
        assert!(query_publication_awaiting(1));
        publications().publication_mut(1).frames.push(3);
        assert!(publications().take_background(1).is_none());
        let output = ExchangeOutcome { frames: 2, surfaces: 4, ingress: 5, effects: 6, typed: 7, typed_results:vec![] };
        assert!(complete_query_publication(1, Ok(output)).is_ok());
        assert!(!query_publication_awaiting(1));
        let lease = take_query_publication(1).unwrap();
        drop(lease);
        let mut lease = take_query_publication(1).unwrap();
        assert!(lease.before_mut().is_none());
        lease.acknowledge_before();
        assert_eq!(lease.outcome_mut().unwrap().as_ref().unwrap(), &ExchangeOutcome { frames: 2, surfaces: 4, ingress: 5, effects: 6, typed: 7, typed_results:vec![] });
        assert!(lease.commit().is_ok());
        assert_eq!(publications().take_background(1).unwrap().frames, vec![3]);
        assert!(crate::WAKES.load(std::sync::atomic::Ordering::Relaxed) >= 3);
    }
}
""".replace("MODULE", json.dumps(str(source), ensure_ascii=False)).replace("SEAM", seam)
with TemporaryDirectory(prefix="publication-seam-", dir=generated) as work:
    test_source = Path(work) / "seam.rs"
    binary = Path(work) / ("seam.exe" if os.name == "nt" else "seam")
    test_source.write_text(harness)
    subprocess.run([rustc, "--edition=2024", "--test", test_source, "-o", binary], check=True)
    subprocess.run([binary], check=True)
