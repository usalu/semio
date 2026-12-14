import {plugin} from "bun";
import {readFileSync as r} from "node:fs";
import {join,resolve} from "node:path";
import {pathToFileURL} from "node:url";
const t=import.meta.dir,stage=join(t,"🗑️generated","bim-native-launch-scene-contract-2227"),sha=x=>new Bun.CryptoHasher("sha256").update(x).digest("hex");
const index=r(join(stage,"manifest.json"));if(sha(index)!=="24cb4cd902d87e34485f8d26e5e91041b01cef05af839faac029ea18417b92f6")throw Error("inventory");
const rows=JSON.parse(index),objects=new Map();for(const [p,live,after] of rows){
 const path=resolve(p),b=r(join(stage,"objects",after));if(sha(r(path))!==live||sha(b)!==after)throw Error("preimage "+p);objects.set(path,{contents:b.toString("utf8"),loader:"ts"});}
const loaded=new Set(), filter=new RegExp("^(?:"+[...objects.keys()].map(x=>x.replace(/[.*+?^${}()|[\]\\]/g,"\\$&")).join("|")+")$");
plugin({name:"guarded BIM WGPU launch sources",setup(build){build.onLoad({filter},({path})=>{loaded.add(path);return objects.get(path);});}});
if(import.meta.main)for(const [index,name] of [[0,"withRepositoryPublishedCargoExecutableV1"],[1,"withPublishedNativeRendererContractV1"],[3,"runRunScript"],[4,"sceneOverlayLaneWire"]]){
 const path=resolve(rows[index][0]),mod=await import(pathToFileURL(path).href);
 if(typeof mod[name]!=="function"||!loaded.has(path))throw Error("unverified overlay module "+name);
 console.log(name);
}
