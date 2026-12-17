"""🛡️ Guard bounded retries for a host reclaim that repeatedly makes no progress."""
from hashlib import sha256
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo
import json

ticket=Path(__file__).parent
out=ticket/"🗑️generated"
root=Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark")
base=root/"🟦️.ts"
owner=root/"🎛️controller/🟦️.ts"
tests=root/"🧪️tests/💽️host-backoff.test.ts"
outputs={str(path):path.read_text() for path in (base,owner,tests)}
guards={str(path):sha256(path.read_bytes()).hexdigest() for path in (base,owner,tests)}

def replace(path,before,after):
    """🎯 Require one exact original boundary for each rewrite."""
    if path==owner and before.startswith(" "):
        before="\n".join(line[1:] if line.startswith(" ") else line for line in before.splitlines())
        after="\n".join(line[1:] if line.startswith(" ") else line for line in after.splitlines())
    assert outputs[str(path)].count(before)==1,(path,before)
    outputs[str(path)]=outputs[str(path)].replace(before,after)

replace(base,'(last.outcome==="futile"?additionalCooldownMilliseconds:0)',
             '(last.outcome==="failed"||last.outcome==="futile"?additionalCooldownMilliseconds:0)')
replace(owner,'/** ⏳️ Bounds repeat scans while the measured host volume remains stable. */',
'''/** 🧱 Identifies a new storage-pressure episode after a meaningful change in measured free bytes. */
function sameHostReclaimPressureV1(free:number,baseline:number,useful:number):boolean{
 return Math.abs(free-baseline)<Math.max(1,Math.min(useful,Math.ceil(baseline/4)));
}

/** ⏳️ Bounds repeat scans while the measured host volume remains stable. */''')
replace(owner,'  let hostFutile:Readonly<{passes:number;partition:string;free:number;files?:number;level:"soft"|"hard"}>|undefined;',
'''  let hostFutile:Readonly<{passes:number;partition:string;free:number;files?:number;level:"soft"|"hard"}>|undefined;
  let hardHostRetry:Readonly<{passes:number;partition:string;free:number;files?:number}>|undefined;''')
replace(owner,'''   if(hostLast?.outcome!=="futile"||hostFutile===undefined||facts.partition!==hostFutile.partition)return 0;''',
'''   if(hostLast?.level==="hard"&&facts.freeBytes<Math.max(marks.hardBytes,policy.admission.hostEmergencyBytes)
     &&hardHostRetry?.partition===facts.partition
     &&facts.freeFiles===hardHostRetry.files&&sameHostReclaimPressureV1(facts.freeBytes,hardHostRetry.free,policy.usefulBytes)){
    const base=policy.levels.hard.cooldownMilliseconds,cap=Math.max(base,policy.levels.soft.cooldownMilliseconds);
    return Math.min(cap,base*2**Math.min(10,hardHostRetry.passes-1))-base;
   }
   if(hostLast?.outcome!=="futile"||hostFutile===undefined||facts.partition!==hostFutile.partition)return 0;''')
replace(owner,'''   const startingImage=job.scope==="compact"?view.images.find(row=>row.facts.id===job.image)?.facts:undefined;''',
'''   const startingImage=job.scope==="compact"?view.images.find(row=>row.facts.id===job.image)?.facts:undefined;
   const startingFiles=view.facts?.freeFiles;
   const previousHardHost=job.scope==="host"&&job.level==="hard"&&hardHostRetry!==undefined&&hardHostRetry.partition===job.partition
     &&hardHostRetry.files===startingFiles&&sameHostReclaimPressureV1(job.startFreeBytes,hardHostRetry.free,policy.usefulBytes)?hardHostRetry:undefined;''')
replace(owner,'''     hostLast=ended;''',
'''     const retry=job.level==="hard"&&job.files===undefined&&(outcome==="failed"||outcome==="futile")&&freedBytes<policy.usefulBytes
       &&afterFacts!==undefined&&afterFacts.partition===job.partition&&afterFacts.freeFiles===startingFiles
       &&sameHostReclaimPressureV1(afterFacts.freeBytes,job.startFreeBytes,policy.usefulBytes);
     hardHostRetry=retry?{passes:Math.min(11,(previousHardHost?.passes??0)+1),partition:afterFacts.partition,free:afterFacts.freeBytes,
       ...afterFacts.freeFiles===undefined?{}:{files:afterFacts.freeFiles}}:undefined;
     hostLast=ended;''')
replace(owner,'''    level=decision.level;driver=decision.driver;''',
'''    level=decision.level;driver=decision.driver;
    if(level!=="hard"&&running===undefined)hardHostRetry=undefined;''')
outputs[str(tests)]+=(ticket/"disk-hard-reclaim-backoff-test-dec13.ts").read_text()
manifest={"id":"worker-hard-disk-reclaim-backoff-dec13","version":1,"bases":guards,
          "outputs":{path:sha256(data.encode()).hexdigest() for path,data in outputs.items()},"requires":[]}
archive=out/(manifest["id"]+".zip")
with ZipFile(archive,"w") as z:
    for name,data in sorted({"stage.json":json.dumps(manifest,ensure_ascii=False,sort_keys=True),
                             **{"tree/"+p:s for p,s in outputs.items()}}.items()):
        z.writestr(ZipInfo(name),data.encode(),compress_type=ZIP_DEFLATED)
print(sha256(archive.read_bytes()).hexdigest())
