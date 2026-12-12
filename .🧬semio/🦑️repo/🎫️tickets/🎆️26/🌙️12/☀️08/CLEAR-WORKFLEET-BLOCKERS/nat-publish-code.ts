import {join} from "node:path";
const R="/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree";
const {codeDigestV1}=await import(`${R}/🩺️attest/🟦️.ts`);
const {sealCodeV1,verifyCodeSnapshotV1,codeDirectoryV1,publishCodeSnapshotV1,pinEventVersionV1,runSelfCheckV1,readEventPinsV1}=await import(`${R}/🛡️resilience/🟦️.ts`);
const root="/Users/ueli/Documents/semio",store="/Users/Shared/semio-store",pin=process.argv[2]==="--pin";
const digest=await codeDigestV1(R);
const sealed=await sealCodeV1({root,moduleRoot:R,digest,digestOf:codeDigestV1});
console.log("seal",digest.slice(0,12),JSON.stringify(sealed));
if(sealed.reason!==null)process.exit(1);
const dir=join(codeDirectoryV1(root),digest),broken=await verifyCodeSnapshotV1(dir);
console.log("local seal",broken??"intact");
if(broken!==null)process.exit(1);
const check=await runSelfCheckV1({command:process.execPath,args:[join(dir,"files","🧰️framework","🛍️products","🦑️repo","🔨️modules","🤝️shared-worktree","🔁️replica","📜️script.ts"),"self-check","--boot-seconds","120"],cwd:root,timeoutMs:240000});
console.log("self-check of the sealed copy",JSON.stringify(check));
if(!check.ok)process.exit(1);
console.log("publish",JSON.stringify(await publishCodeSnapshotV1({root,store,digest,originId:"g1-server"},{beat:()=>{}})));
if(pin){await pinEventVersionV1(store,digest);console.log("pins",JSON.stringify(await readEventPinsV1(store)));}
