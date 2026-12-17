"""🛡️ Extend the coordinator's current quiet-reclaim policy to measured failures."""
from hashlib import sha256
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo
import json

ticket=Path(__file__).parent
out=ticket/"🗑️generated"
capture=out/"worker-hard-disk-reclaim-backoff-dec13-dependencies-peer.zip"
with ZipFile(capture) as z:
    manifest=json.loads(z.read("manifest.json"))
    heads=dict(manifest["entries"])
    heads.update((row["path"],row) for row in sorted(manifest["matches"],key=lambda row:row["hlc"]))
    outputs={}
    bases={path:row["sha256"] for path,row in heads.items()}
    for path,base in bases.items():
        data=z.read("peer/"+base)
        assert base==sha256(data).hexdigest()
        outputs[path]=data.decode()

owner,=(p for p in outputs if p.endswith("🎛️controller/🟦️.ts"))
root,=(p for p in outputs if p.endswith("disk-watermark/🟦️.ts"))
tests,=(p for p in outputs if p.endswith("💽️host-backoff.test.ts"))

def replace(path,before,after):
    """🎯 Require one exact current coordinator boundary."""
    assert outputs[path].count(before)==1,(path,before)
    outputs[path]=outputs[path].replace(before,after)

replace(root,'(last.outcome==="futile"?additionalCooldownMilliseconds:0)',
             '(last.outcome==="futile"||last.outcome==="failed"?additionalCooldownMilliseconds:0)')
replace(owner,'if(hostLast?.outcome!=="futile"||hostFutile===undefined||facts.partition!==hostFutile.partition)',
              'if(hostLast===undefined||(hostLast.outcome!=="futile"&&hostLast.outcome!=="failed")||hostFutile===undefined||facts.partition!==hostFutile.partition)')
replace(owner,'if(running!==undefined||level==="ok"||hostLast===undefined||hostFutile===undefined)return undefined;',
              'if(running!==undefined||level==="ok"||hostLast?.outcome!=="futile"||hostFutile===undefined)return undefined;')
replace(owner,'''    const streak=hostFutile?.partition===afterFacts?.partition&&hostFutile?.level===job.level?hostFutile:undefined,collectable=ports.collectable?.(job.level);
    hostFutile=outcome==="futile"&&job.files===undefined''',
'''    const collectable=ports.collectable?.(job.level);
    const streak=hostFutile?.partition===afterFacts?.partition&&hostFutile?.level===job.level&&hostFutile?.collectable===collectable?hostFutile:undefined;
    const repeatFailure=outcome==="failed"&&job.level==="hard"&&freedBytes<policy.usefulBytes
      &&(afterFacts?.hostBound===true||collectable!==undefined);
    hostFutile=(outcome==="futile"||repeatFailure)&&job.files===undefined''')
outputs[tests]+=(ticket/"disk-peer-failed-reclaim-backoff-test-dec13.ts").read_text()
manifest={"id":"worker-peer-disk-failed-reclaim-backoff-dec13","version":1,"bases":bases,
          "outputs":{path:sha256(data.encode()).hexdigest() for path,data in outputs.items()}}
archive=out/(manifest["id"]+".zip")
with ZipFile(archive,"w") as z:
    for name,data in sorted({"stage.json":json.dumps(manifest,ensure_ascii=False,sort_keys=True),
                             **{"tree/"+p:s for p,s in outputs.items()}}.items()):
        z.writestr(ZipInfo(name),data.encode(),compress_type=ZIP_DEFLATED)
print(sha256(archive.read_bytes()).hexdigest())
