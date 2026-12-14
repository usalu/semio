import {plugin} from "bun";
import {readFileSync as r} from "node:fs";
import {join,resolve} from "node:path";
import {pathToFileURL} from "node:url";
const t=import.meta.dir,stage=join(t,"🗑️generated","bim-native-launch-boundary-2230v2"),sha=x=>new Bun.CryptoHasher("sha256").update(x).digest("hex");
const index=r(join(stage,"manifest.json"));if(sha(index)!=="18c4d887dd4095bcf62a6e0d473ed85ec3452c0d5f72cdb78a8b01ae532a4381")throw Error("inventory");
const rows=JSON.parse(index),objects=new Map();for(const [p,live,after] of rows){
 const path=resolve(p),b=r(join(stage,"objects",after));if(sha(r(path))!==live||sha(b)!==after)throw Error("preimage "+p);if(p.endsWith(".ts"))objects.set(path,{contents:b.toString("utf8"),loader:"ts"});}
const loaded=new Set(), filter=new RegExp("^(?:"+[...objects.keys()].map(x=>x.replace(/[.*+?^${}()|[\]\\]/g,"\\$&")).join("|")+")$");
plugin({name:"guarded BIM WGPU launch sources",setup(build){build.onLoad({filter},({path})=>{loaded.add(path);return objects.get(path);});}});
if(import.meta.main)for(const [index,name] of [[0,"withRepositoryPublishedCargoExecutableV1"],[1,"withPublishedNativeRendererContractV1"],[3,"runRunScript"],[4,"sceneOverlayLaneWire"],[5,"gitSharedV1"]]){
 const path=resolve(rows[index][0]),mod=await import(pathToFileURL(path).href);
 if(typeof mod[name]!=="function"||!loaded.has(path))throw Error("unverified overlay module "+name);
 if(name==="gitSharedV1"){for(const path of [".git",".git/HEAD",".git/refs/heads/main",".git/objects/aa/bb",".git/refs/codex/thread"]) if(mod.gitSharedV1(path)!==false||mod.gitPrivateV1(path)!==true)throw Error("missing policy exposed "+path);}
 console.log(name);
}
