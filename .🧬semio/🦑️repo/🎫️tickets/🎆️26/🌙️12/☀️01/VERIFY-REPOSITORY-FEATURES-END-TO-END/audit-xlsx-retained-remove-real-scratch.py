"""🧪 Exercise actual numeric removal frame owner with real scratch growth."""
from pathlib import Path
import runpy,tempfile,subprocess,shutil

ticket=Path(__file__).parent
prior=runpy.run_path(str(ticket/'audit-xlsx-retained-remove-store.py'));s=prior['s']
real=next(Path('✏️s').rglob('💾️scratch-growth/🦀️.rs')).read_text().replace('//!','//',1)
real=real.replace('#[path = "native-validation.rs"]\npub mod native_validation;','')
a=s.index('pub struct ScratchGrowthFailure;');b=s.index('pub trait RetainedMutationPreparation',a)
s=s[:a]+'mod real_scratch{'+real+'} pub use real_scratch::{ScratchGrowth,ScratchGrowthFailure,WorksheetScratchFailure};\n'+s[b:]
s=s.replace('pub struct RetainedCloneGrant{copy:usize,depth:usize}','pub struct RetainedCloneGrant{copy:usize,depth:usize,maximum_items:usize,maximum_depth:usize,maximum_copy_bytes:usize,maximum_capacity_bytes:usize,maximum_release_bytes:usize}')
s=s.replace('RetainedCloneGrant{copy,depth:1}','RetainedCloneGrant{copy,depth:1,maximum_items:usize::MAX,maximum_depth:1,maximum_copy_bytes:copy,maximum_capacity_bytes:usize::MAX,maximum_release_bytes:usize::MAX}')
s=s.replace('RetainedCloneGrant { copy: usize::MAX, depth: usize::MAX }','RetainedCloneGrant { copy: usize::MAX, depth: usize::MAX, maximum_items:usize::MAX,maximum_depth:usize::MAX,maximum_copy_bytes:usize::MAX,maximum_capacity_bytes:usize::MAX,maximum_release_bytes:usize::MAX }')
s=s.replace('fn performed_work(&self)->u128{self.work}', 'fn performed_work(&self)->u128{self.work}fn performed_boundary(&self)->u128{self.work}fn performed_since(&self,b:u128)->Result<u128,ValueError>{Ok(self.work-b)}')
with tempfile.TemporaryDirectory(prefix='numeric-removal-real-scratch-',dir=ticket/'🗑️generated') as d:
 src=Path(d)/'law.rs';exe=Path(d)/'law';src.write_text(s);subprocess.run([shutil.which('rustc'),'--edition=2021','-Awarnings',str(src),'-o',str(exe)],check=True,timeout=60);subprocess.run([str(exe)],check=True,timeout=60)
print('Numeric removal frame growth and cancellation passed with actual ScratchGrowth')
