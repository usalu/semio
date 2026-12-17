"""🔬 Probe cached mounted Viewer with bounded input counts, without recompilation."""
from pathlib import Path
import hashlib,json,os,subprocess
p=Path(__file__).parent;g=p/'🗑️generated';binary=g/'viewer-shared-raster-scale/mounted-test';base=json.loads((p/'viewer-shared-raster-scale-cases-dec12.json').read_text());print('binary sha256',hashlib.sha256(binary.read_bytes()).hexdigest(),flush=True)
manifest=Path.cwd()/'✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🎬️scene/🧵️mounted/📦️packages/🦀️rust'
for count in (1024,1025):
 data={**base,'counts':[count]};fixture=g/f'viewer-scale-limit-{count}.json';fixture.write_text(json.dumps(data));env={**os.environ,'DRAW_VIEWER_SCALE_CASES':str(fixture.resolve()),'CARGO_MANIFEST_DIR':str(manifest),'RUST_MIN_STACK':'8388608','RUST_BACKTRACE':'0'}
 try:r=subprocess.run([str(binary.resolve()),'mounted_viewer_scale_shared_raster_is_emitted_once','--nocapture','--test-threads=1'],env=env,text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,timeout=45)
 except subprocess.TimeoutExpired as e: print('CASE',count,'TIMEOUT',str(e),flush=True);continue
 print('CASE',count,'EXIT',r.returncode,flush=True);print(r.stdout,flush=True)
