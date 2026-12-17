"""🧪️ Link the exact Draw SVG writer to coherent job, value and PNG codec crates."""
from pathlib import Path
import hashlib
import json
import os
import subprocess
import sys

ticket=Path(__file__).resolve().parent
generated=ticket/'🗑️generated'
out=generated/'draw-svg-facade'
out.mkdir(exist_ok=True)
root=Path.cwd()
visual=root/'✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any'
writer=Path(sys.argv[1]).resolve()
source=writer.read_text()
print('SVG writer bytes SHA-256',hashlib.sha256(writer.read_bytes()).hexdigest(),flush=True)
suffix='#[cfg(test)]\n#[path="🧪️tests/🦀️.rs"]\nmod tests;'
assert source.count(suffix)==1
source=source.replace(suffix,'')
export=visual/'🚪️io/📤️export'
prep=(visual/'🧬️schema/🎬️scene/📋️prepare/🦀️.rs').read_text()
edge=prep[prep.index('pub const SCENE_BATCH_UNITS'):prep.index('fn scene_vector_slot<T>')]
assert 'pub fn advance_original_scene<P>' in edge
old=(generated/'svg-native-full-check.cjs').read_text()
existing,_=json.JSONDecoder().raw_decode(old.split('input:',1)[1])
header=existing[:existing.index('pub mod preparation{')]
header=header.replace('extern crate self as semio_framework_pixels;', 'extern crate semio_framework_pixels_codecs as semio_framework_pixels;\nextern crate semio_framework_2d_retire as semio_framework_2d;\npub use semio_framework_pixels::{PagedRaster,RasterImage,retirement};\n')
start=header.index('#[derive(semio_framework_value::RetireOwned)]pub struct RasterImage')
end=header.index('#[derive(semio_framework_value::RetireOwned)]pub struct Stop')
header=header[:start]+header[end:]
header+=r'''
pub mod preparation {
pub use crate::{DocumentScenePlan,DocumentSceneContent,DocumentSceneError};
use semio_framework_value::{RetainedAllocationEffect,work::RetainedWorkLedger};
use semio_framework_job::{StepContext,OriginalWorkFailure,ClockStride};
'''+edge+'\n}\n'
for name,file in [
    ('byte_writer',visual/'🚪️io/🧵️write/🦀️.rs'),
    ('writer_work',export/'🧵️serializers/🎟️work/🦀️.rs'),
]:
    assert file.is_file(),file
    header+='#[path='+json.dumps(str(file),ensure_ascii=False)+'] mod '+name+';\n'
tests=(ticket/'test-draw-svg-facade-dec12.rs').read_text().replace('SVG_WRITER_OUTPUT',str(out.resolve()))
probe=(ticket/'test-draw-svg-child-work-dec12.rs').read_text()
full=header+'mod svgwriter {\n'+source+'\n'+probe+'\n}\n'+tests
(out/'facade.rs').write_text(full)
rust=root/'.cache/b/t/m/r/9171f2f44c79a380/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc'
response=generated/'png-coherent/integration-deps.rsp'
trace,=Path('.cache/b/r/m/u/l/p43afb/debug/build/semio-framework-trace/0837645e44d337b3/out').glob('*.rlib')
args=[value for f in (trace.with_suffix('.rmeta'),trace) for value in ('--extern','semio_framework_trace='+str(f.resolve()))]
work=Path('/Volumes/draw-svg-graph')
binary=work/'svg-proof'
subprocess.run([str(rust),'--edition=2024','--test','-A','warnings','-Cdebuginfo=0',
    '-o',str(binary),'@'+str(response),'-']+args,
    input=full,text=True,check=True,env={**os.environ,'TMPDIR':str(work)})
subprocess.run([str(binary),'--nocapture','--test-threads=1'],check=True)
