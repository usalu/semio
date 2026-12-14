import {plugin} from "bun";
import {readFileSync as r} from "node:fs";
import {join,resolve} from "node:path";
import {pathToFileURL} from "node:url";
const t=import.meta.dir,stage=join(t,"🗑️generated","bim-native-launch-binding-2225"),sha=x=>new Bun.CryptoHasher("sha256").update(x).digest("hex");
const index=r(join(stage,"manifest.json"));if(sha(index)!=="94c2d83df8373a377394a80e0efc12361dcb82d81a9a4895dbdebead5ac5f2b7")throw Error("inventory");
const rows=JSON.parse(index),objects=new Map();for(const [p,live,after] of rows){
 const path=resolve(p),b=r(join(stage,"objects",after));if(sha(r(path))!==live||sha(b)!==after)throw Error("preimage "+p);objects.set(path,{contents:b.toString("utf8"),loader:"ts"});}
const loaded=new Set(), filter=new RegExp("^(?:"+[...objects.keys()].map(x=>x.replace(/[.*+?^${}()|[\]\\]/g,"\\$&")).join("|")+")$");
plugin({name:"guarded BIM WGPU launch sources",setup(build){build.onLoad({filter},({path})=>{loaded.add(path);return objects.get(path);});}});
for(const [index,name] of [[0,"withRepositoryPublishedCargoExecutableV1"],[1,"withPublishedNativeRendererContractV1"],[3,"runRunScript"]]){
 const path=resolve(rows[index][0]),mod=await import(pathToFileURL(path).href);
 if(typeof mod[name]!=="function"||!loaded.has(path))throw Error("unverified overlay module "+name);
 console.log(name);
}
