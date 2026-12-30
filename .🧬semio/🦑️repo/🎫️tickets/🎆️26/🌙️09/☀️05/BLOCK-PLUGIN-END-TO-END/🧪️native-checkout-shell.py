from pathlib import Path
from tempfile import TemporaryDirectory
import json, os, shutil, subprocess
root=Path.cwd()/'🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine'
bg=next(root.rglob('🛰️background-settle/🦀️.rs'))
s=bg.read_text()
seam=s[s.index('type QueryPublications ='):s.index('/// 🏁️ Publishes the completions')]
custody=bg.with_name('custody.rs').read_text().split('#[cfg(test)]\n#[path = "custody-tests.rs"]')[0]
window=bg.with_name('window-custody.rs').read_text().split('#[cfg(test)]\n#[path = "window-tests.rs"]')[0]
barrier=bg.with_name('🔒️publication-barrier.rs')
pump=next(root.rglob('🚰️frame-pumps/🧭️pumps/🦀️.rs')).read_text()
method=pump[pump.index('    fn finish_native_background_checkouts'):pump.index('    /// 📨 Applies an exact live query',pump.index('    fn finish_native_background_checkouts'))]
program=r'''
extern crate self as semio_renderer_wgpu_host_base;
extern crate self as semio_renderer_wgpu_kernel_protocol;
pub fn wake_host() {}
#[derive(Clone,Debug)] pub struct Token { pub receiver:u32, pub operation:u64, pub generation:u64 }
#[derive(Clone,Debug)] pub struct TypedOperationResultPage { pub token:Token, pub lane:u8 }
#[path = BARRIER] mod publication_barrier;
mod window_custody { WINDOW }
mod operation_custody { CUSTODY }
mod wrapped {
 use std::sync::Mutex;
 use crate::publication_barrier::{PublicationLease,PublicationStore};
 use crate::TypedOperationResultPage;
 mod protocol { pub type AppFrame = u8; }
 type Effect = u8;
 type ProgramFault = String;
 #[derive(Default)] pub struct BackgroundPublication { pub frames:Vec<u8>, pub typed_results:Vec<TypedOperationResultPage>, pub effects:Vec<u8>, pub fault:Option<String>, pub resync:bool }
 #[derive(Default)] pub struct ExchangeOutcome { pub typed_results:Vec<TypedOperationResultPage> }
 const PUBLISHED_FRAMES_MAXIMUM:usize=256;
 SEAM
 #[test] fn paid_publisher_marks_terminal_before_effects_leave() {
  let owner=std::sync::Arc::new(());let id=917;
  assert!(super::operation_custody::activate(id,&owner,"app"));
  assert!(super::operation_custody::birth(id,&owner,"app",42,3));
  publish(id,vec![],vec![TypedOperationResultPage{token:crate::Token{receiver:id,operation:42,generation:3},lane:9}],vec![8],None);
  assert!(!super::operation_custody::is_live(id,&owner,42,3));
  let checkout=begin_background_checkout(id).unwrap(); assert!(!reserve_query_publication(id));
  let other=begin_background_checkout(id+100).unwrap(); assert!(take_background_publication(id,&other).is_none()); assert!(other.finish());
  let publication=take_background_publication(id,&checkout).unwrap();assert_eq!(publication.effects,vec![8]);assert!(checkout.finish());
  super::operation_custody::retire(id,&owner);
 }
 #[test] fn held_checkout_drains_later_work() {
  let id=920;let guard=begin_background_checkout(id).unwrap();
  publish(id,vec![1],vec![],vec![],None);assert_eq!(take_background_publication(id,&guard).unwrap().frames,vec![1]);
  publish(id,vec![2],vec![],vec![],None);assert_eq!(take_background_publication(id,&guard).unwrap().frames,vec![2]);
  assert!(!reserve_query_publication(id));assert!(guard.finish());assert!(reserve_query_publication(id));
 }
 #[test] fn query_outcome_records_terminal_before_lease() {
  let owner=std::sync::Arc::new(());let id=918;
  assert!(super::operation_custody::activate(id,&owner,"app"));
  assert!(reserve_query_publication(id));
  let page=TypedOperationResultPage{token:crate::Token{receiver:id,operation:44,generation:5},lane:10};
  assert!(complete_query_publication(id,Ok(ExchangeOutcome{typed_results:vec![page]})).is_ok());
  assert!(super::operation_custody::birth(id,&owner,"app",44,5));
  assert!(!super::operation_custody::is_live(id,&owner,44,5));
  let mut lease=take_query_publication(id).unwrap();lease.acknowledge_before();assert!(lease.commit().is_ok());
  super::operation_custody::retire(id,&owner);
 }
}
mod shell {
 struct Scope(bool); impl Scope { fn asks_for_nothing(&self)->bool { self.0 } }
 struct Loads { active:Vec<()> }
 struct Clipboard(bool); impl Clipboard { fn pending(&self)->bool { self.0 } }
 struct Docs { native_clipboard:Clipboard }
 struct Opening {pending_shell_uri_apply:bool,native_original_media:Vec<()>,document_opening:Option<()>,import_transfers:Vec<()>,pending_guarded_file_opens:Vec<()>,pending_guarded_drops:Vec<()>}
 struct Plugins {pending_extension_invocations:Vec<()>,draining_native_extension_invocations:Vec<()>}
 struct Settle { deferred_document_load:Option<()>,held_host_continuation:Option<()>,held_host_effects:Vec<()>,shell_io_pending:Vec<()>,deferred_actions:Vec<()>,document_load_operations:Loads,owed_refresh_scope:Scope,background_checkouts:Vec<crate::wrapped::BackgroundCheckout> }
 struct Shell { settle:Settle, docs:Docs, opening:Opening, plugins:Plugins }
 impl Shell { METHOD }
 #[test] fn checkout_waits_for_deferred_effects_and_refresh() {
  let id=919;let guard=crate::wrapped::begin_background_checkout(id).unwrap();
  let mut shell=Shell{settle:Settle{deferred_document_load:None,held_host_continuation:None,held_host_effects:vec![()],shell_io_pending:vec![],deferred_actions:vec![],document_load_operations:Loads{active:vec![]},owed_refresh_scope:Scope(false),background_checkouts:vec![guard]},docs:Docs{native_clipboard:Clipboard(false)},opening:Opening{pending_shell_uri_apply:false,native_original_media:vec![()],document_opening:None,import_transfers:vec![],pending_guarded_file_opens:vec![],pending_guarded_drops:vec![]},plugins:Plugins{pending_extension_invocations:vec![],draining_native_extension_invocations:vec![]}};
  shell.finish_native_background_checkouts();assert!(!crate::wrapped::reserve_query_publication(id));
  shell.settle.held_host_effects.clear();shell.finish_native_background_checkouts();assert!(!crate::wrapped::reserve_query_publication(id));
  shell.settle.owed_refresh_scope.0=true;shell.finish_native_background_checkouts();assert!(!crate::wrapped::reserve_query_publication(id));
  shell.opening.native_original_media.clear();shell.finish_native_background_checkouts();assert!(crate::wrapped::reserve_query_publication(id));
 }
}
'''.replace('BARRIER',json.dumps(str(barrier),ensure_ascii=False)).replace('CUSTODY',custody).replace('WINDOW',window).replace('SEAM',seam).replace('METHOD',method)
generated=Path(__file__).parent/'🗑️generated';generated.mkdir(exist_ok=True)
with TemporaryDirectory(prefix='native-checkout-',dir=generated) as work:
 src=Path(work)/'main.rs'; exe=Path(work)/('check.exe' if os.name=='nt' else 'check');src.write_text(program)
 rustc=shutil.which('rustc') or str(next(Path.home().glob('.rustup/toolchains/*/bin/rustc')))
 subprocess.run([rustc,'--edition=2024','--test',src,'-o',exe],check=True)
 subprocess.run([exe],check=True)
