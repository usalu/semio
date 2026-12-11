from pathlib import Path
import difflib

base = Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏛️ownership/⚠️failure")
source = base / "🦀️.rs"
tests = base / "🧪️tests/🦀️.rs"
before = source.read_text()
old = ''' let difference=|whole:usize,earlier:usize,later:usize|later.checked_sub(earlier).and_then(|posted|whole.checked_sub(posted)).ok_or_else(||ValueError::literal(ValueRefusalKind::InvariantViolated,"original lifecycle child receipt differs from its whole producer receipt").with_retained_progress(progress));
 Ok(RetainedCloneProgress{copied_items:difference(progress.copied_items,before.copied_items,after.copied_items)?,copied_bytes:difference(progress.copied_bytes,before.copied_bytes,after.copied_bytes)?,retained_capacity_bytes:difference(progress.retained_capacity_bytes,before.retained_capacity_bytes,after.retained_capacity_bytes)?,released_bytes:difference(progress.released_bytes,before.released_bytes,after.released_bytes)?})'''
new = ''' static REPORTS:std::sync::atomic::AtomicUsize=std::sync::atomic::AtomicUsize::new(0);
 let caller=std::panic::Location::caller();
 let difference=|axis:&str,whole:usize,earlier:usize,later:usize|later.checked_sub(earlier).and_then(|posted|whole.checked_sub(posted)).ok_or_else(||{
  if semio_framework_job::runtime_diagnostics_enabled()&&REPORTS.fetch_update(std::sync::atomic::Ordering::Relaxed,std::sync::atomic::Ordering::Relaxed,|n|(n<8).then_some(n+1)).is_ok(){
   let file=caller.file();
   let tail=&file[file.rmatch_indices(['/', '\\\\']).nth(2).map_or(0,|(index,_)|index+1)..];
   let site=if tail.len()<=160&&!tail.chars().any(char::is_whitespace){tail}else{"source"};
   let _=std::io::Write::write_fmt(&mut std::io::stderr().lock(),format_args!("[TRACE] original lifecycle receipt mismatch axis={axis} whole={whole} before={earlier} after={later} site={site}:{}:{}\\n",caller.line(),caller.column()));
  }
  ValueError::literal(ValueRefusalKind::InvariantViolated,"original lifecycle child receipt differs from its whole producer receipt").with_retained_progress(progress)
 });
 Ok(RetainedCloneProgress{copied_items:difference("items",progress.copied_items,before.copied_items,after.copied_items)?,copied_bytes:difference("copy",progress.copied_bytes,before.copied_bytes,after.copied_bytes)?,retained_capacity_bytes:difference("capacity",progress.retained_capacity_bytes,before.retained_capacity_bytes,after.retained_capacity_bytes)?,released_bytes:difference("release",progress.released_bytes,before.released_bytes,after.released_bytes)?})'''
assert before.count(old) == 1
changed = before.replace(old,new)
for function in ("original_lifecycle_unposted", "original_lifecycle_delta"):
 anchor = f"pub fn {function}("
 assert changed.count(anchor) == 1
 changed = changed.replace(anchor, "#[track_caller]\n"+anchor)
test = '''
/// 🧮️ Each original receipt axis refuses a backward counter and a child larger than its whole producer.
#[test]
fn original_lifecycle_unposted_preserves_all_axis_refusals() {
 fn field(p:&mut RetainedCloneProgress,axis:usize)->&mut usize{match axis{0=>&mut p.copied_items,1=>&mut p.copied_bytes,2=>&mut p.retained_capacity_bytes,_=>&mut p.released_bytes}}
 for axis in 0..4 {
  for backwards in [false,true] {
   let mut whole=RetainedCloneProgress::default();let mut before=RetainedCloneProgress::default();let mut after=RetainedCloneProgress::default();
   *field(&mut whole,axis)=1;*field(&mut before,axis)=1;*field(&mut after,axis)=if backwards{0}else{3};
   let error=original_lifecycle_unposted(whole,before,after).unwrap_err();
   assert_eq!(error.kind,ValueRefusalKind::InvariantViolated);assert_eq!(error.retained_progress(),whole);
  }
 }
}
'''
out = []
for path, original, changed in [(source, before, changed), (tests, tests.read_text(), tests.read_text()+test)]:
 out.extend(difflib.unified_diff(original.splitlines(keepends=True),changed.splitlines(keepends=True),fromfile="a/"+str(path),tofile="b/"+str(path)))
Path(__file__).with_name("receipt-diagnostic-staged.patch").write_text("".join(out))
