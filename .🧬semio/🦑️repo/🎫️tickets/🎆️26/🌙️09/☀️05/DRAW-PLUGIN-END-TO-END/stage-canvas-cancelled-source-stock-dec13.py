"""🛟 Pack a Source lifetime cancellation reserve against the guarded Draw candidate."""
from hashlib import sha256
from pathlib import Path
from zipfile import ZipFile, ZipInfo, ZIP_DEFLATED
import json

ticket=Path(__file__).resolve().parent
generated=ticket/'🗑️generated'
parent=generated/'wgpu-mounted-canvas-layout-budget-candidate-dec13.zip'
parent_sha=sha256(parent.read_bytes()).hexdigest()
assert parent_sha=='52f666e8f64a935b21db12afb13233d823d554e96f7b96ee7c7a4b92f2ae878a'
prefix='🧰️framework/🔨️modules/🧵️job/⏱️context/'
context,facade,source=[prefix+s for s in ('🦀️.rs','🪟️facade/🦀️.rs','🛟️retirement-reserve/🦀️.rs')]
with ZipFile(parent) as archive:
    manifest=json.loads(archive.read('stage.json'))
    original={path:archive.read('tree/'+path).decode() for path in (context,facade)}
assert source not in manifest['bases'] and not Path(source).exists()
anchor='pub use retained_receipt::OriginalRetainedReceipt;'
assert original[context].count(anchor)==1
updated=original[context].replace(anchor,anchor+'\n#[path="🛟️retirement-reserve/🦀️.rs"]\nmod retirement_reserve;\npub use retirement_reserve::OriginalCancelledSourceReserve;',1)
anchor='OriginalRetainedReceipt,'
assert original[facade].count(anchor)==1
exports=original[facade].replace(anchor,anchor+' OriginalCancelledSourceReserve,',1)
paths={context:updated,facade:exports,source:(ticket/'original-cancelled-source-reserve-dec13.rs').read_text()}
name='wgpu-canvas-cancelled-source-stock-dec13'
stage=dict(version=1,id=name,lane='agent',parent=dict(name=parent.name,sha256=parent_sha),
    bases={context:manifest['bases'][context],facade:manifest['bases'][facade],source:None},
    dependencies={path:sha256(data.encode()).hexdigest() for path,data in original.items()},
    requires=['prove dispatcher cleanup resumes same cancelled Source after paying reserve release',
              'keep mounted activation gated until successful handoff retirement is funded too'])
output=generated/(name+'.zip')
with ZipFile(output,'x') as archive:
    files={'stage.json':json.dumps(stage,ensure_ascii=False,sort_keys=True).encode(),
        **{'tree/'+path:data.encode() for path,data in paths.items()}}
    for key,value in sorted(files.items()):
        archive.writestr(ZipInfo(key),value,compress_type=ZIP_DEFLATED)
print(output.name,sha256(output.read_bytes()).hexdigest())
