"""⏱️ Keep a sampled native readiness deadline distinct from cancellation."""
from hashlib import sha256
from pathlib import Path
from zipfile import ZipFile, ZipInfo, ZIP_DEFLATED
import json

ticket=Path(__file__).resolve().parent
generated=ticket/'🗑️generated'
parent=generated/'wgpu-mounted-canvas-shell-retirement-candidate-dec13.zip'
parent_sha=sha256(parent.read_bytes()).hexdigest()
assert parent_sha=='112d43b1f70ba131925fe26ca8d3e0063926d0ab5c50f696f7a21c058b625892'
with ZipFile(parent) as archive:
    manifest=json.loads(archive.read('stage.json'))
    endings=('/🧵️job/⏱️context/🦀️.rs','/🌉️source-bridge/🔁️native-drive/🦀️.rs')
    paths=[next(n for n in archive.namelist() if n.startswith('tree/') and n.endswith(s)).removeprefix('tree/') for s in endings]
    original={path:archive.read('tree/'+path).decode() for path in paths}
context,drive=paths
anchor='    /// 🔪️ Like ['+chr(96)+'Self::with_native_receiving_work'+chr(96)+']'
assert original[context].count(anchor)==1
method=(ticket/'native-receiving-clock-interruption-dec13.rs').read_text()
old='cx.with_native_receiving_work(&mut refusals.scope,demand'
assert original[drive].count(old)==1
sources={context:original[context].replace(anchor,method+anchor,1),
    drive:original[drive].replace(old,'cx.with_resumable_native_receiving_work(&mut refusals.scope,demand',1)}
name='wgpu-canvas-native-deadline-resume-dec13'
stage=dict(version=1,id=name,lane='agent',parent=dict(name=parent.name,sha256=parent_sha),
    bases={path:manifest['bases'][path] for path in paths},
    dependencies={path:sha256(data.encode()).hexdigest() for path,data in original.items()},
    requires=['prove actual batched original Source retries its own deadline while preserving owned refusals'])
output=generated/(name+'.zip')
with ZipFile(output,'x') as archive:
    files={'stage.json':json.dumps(stage,ensure_ascii=False,sort_keys=True).encode(),
        **{'tree/'+path:data.encode() for path,data in sources.items()}}
    for key,value in sorted(files.items()):
        archive.writestr(ZipInfo(key),value,compress_type=ZIP_DEFLATED)
print(output.name,sha256(output.read_bytes()).hexdigest())
