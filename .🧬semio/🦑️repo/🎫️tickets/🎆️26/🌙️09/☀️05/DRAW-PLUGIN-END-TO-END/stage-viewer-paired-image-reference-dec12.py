"""🔗 Compose the guarded Viewer pair with the validated image-reference writer."""
from pathlib import Path
import hashlib,json,zipfile
p=Path(__file__).parent;g=p/'🗑️generated';a=g/'draw-viewer-paired-lane-parent-dec12.zip';b=g/'draw-viewer-image-reference-dec12.zip';base=g/'draw-mounted-scene-closure-direct-close-dec12.zip'
for path,digest in ((a,'6a8bb9b891c1ab3e9a1442d611161f1f24bafb394d917a938422622c28179b78'),(b,'7e44e28e0f1f00e6da84f013b7f8120046b65711a245f082cc7aafcb285deaee'),(base,'3f157240fe4f75ded9d1b8c2c36486e8bd820c18759d737ba3a97c8866fdf483')):assert hashlib.sha256(path.read_bytes()).hexdigest()==digest
with zipfile.ZipFile(a) as z:files={n:z.read(n) for n in z.namelist()}
with zipfile.ZipFile(b) as writer,zipfile.ZipFile(base) as common:
 meta=json.loads(files['stage.json']);other=json.loads(writer.read('stage.json'))
 for suffix in ('/📃scene-json-source/🦀️.rs','/🧮candidate-json/🦀️.rs'):
  name=next(n for n in files if n.endswith(suffix));assert files[name]==common.read(name);files[name]=writer.read(name);path=name.removeprefix('tree/');meta['bases'][path]=other['bases'][path]
 meta['id']='draw-viewer-paired-image-reference-dec12';meta['title']='Compose Viewer Paired Image Reference';files['stage.json']=json.dumps(meta,ensure_ascii=False).encode()
out=g/'draw-viewer-paired-image-reference-dec12.zip'
with zipfile.ZipFile(out,'w',zipfile.ZIP_DEFLATED) as z:
 for n,body in files.items():z.writestr(n,body)
print('archive',hashlib.sha256(out.read_bytes()).hexdigest())
