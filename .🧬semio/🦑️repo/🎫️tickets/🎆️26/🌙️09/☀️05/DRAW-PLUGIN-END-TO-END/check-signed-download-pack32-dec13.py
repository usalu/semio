"""📦 Exercise staged signed parser and real Pack codec across 32 MiB."""
from pathlib import Path
from zipfile import ZipFile
from hashlib import sha256
from tempfile import TemporaryDirectory
import json,subprocess
T=Path(__file__).resolve().parent
stage=T/"🗑️generated/wgpu-typed-download-batch-dec13.zip"
assert sha256(stage.read_bytes()).hexdigest()=="e43bc99212b0c8866d3c4665e52ddb19f1c1ca7cde333be87e9a3b595f59c28b"
with ZipFile(stage) as z, TemporaryDirectory(prefix="signed-pack32-",dir=T/"🗑️generated") as d:
 def get(suffix):
  names=[n for n in z.namelist() if n.startswith("tree/🧰️framework/🔨️modules/") and n.endswith(suffix)]
  assert len(names)==1,(suffix,names)
  return z.read(names[0]).decode()
 out=Path(d); action=get("🎯️action-handoff/🟦️.ts");contract=get("📤️segmented-download/🟦️.ts")
 pack=Path("🧰️framework/🔨️modules/🎁️packs/🟦️.ts").resolve()
 action=action.replace('"../../🎭️actor/📮️shard-client/📤️segmented-download/🟦️.ts"','"./contract.ts"').replace('"../../🎁️packs/🟦️.ts"',json.dumps(str(pack)))
 (out/"action.ts").write_text(action);(out/"contract.ts").write_text(contract)
 script='''import { createHash } from "node:crypto";
import { encodePackValue, decodePackValue } from PACK;
import { parseBrowserActorActionResultV1, BROWSER_ACTOR_ACTION_APP_CHANNEL_VERSION } from "./action.ts";
const original=createHash("sha256"), actual=createHash("sha256"); let total=0,maxWire=0;
for(let batch=0;batch<512;batch++) {
 const pages=Array.from({length:16},(_,page)=>Uint8Array.from({length:4096},(_,i)=>(batch*17+page*13+i*7)&255));
 for(const page of pages) original.update(page);
 const message={kind:"browser-actor-action-result",scope:{spaceId:"s",documentId:"d"},verifiedSurfaceId:"v",appChannelVersion:BROWSER_ACTOR_ACTION_APP_CHANNEL_VERSION,activationGeneration:"1",instanceId:0,surfaceRevision:1,actionSequence:batch+1,outcome:"guest-applied",mutationCount:0,commit:null,hostEffects:[],historyPatches:[],typedDownload:{origin:{receiver:0,operation:"1",generation:"1",sequence:1,attempt:1},action:"read",result:{tag:"chunks",pages}}};
 const wire=encodePackValue(message); maxWire=Math.max(maxWire,wire.length);
 const answer=parseBrowserActorActionResultV1(decodePackValue(wire));
 const result=answer.typedDownload?.result;
 if(result?.tag!=="chunks"||result.pages.length!==16)throw Error("batch lost");
 for(const page of result.pages){actual.update(page);total+=page.length}
}
const a=original.digest("hex"),b=actual.digest("hex");if(total!==33554432||a!==b)throw Error("digest mismatch");
console.log(JSON.stringify({batches:512,pages:8192,bytes:total,inputSha256:a,outputSha256:b,maxWireBytes:maxWire}));
'''.replace("PACK",json.dumps(str(pack)))
 (out/"pack32.ts").write_text(script)
 subprocess.run(["repo","tools","exec","--light","bun","--","run","./pack32.ts"],cwd=out,check=True)
