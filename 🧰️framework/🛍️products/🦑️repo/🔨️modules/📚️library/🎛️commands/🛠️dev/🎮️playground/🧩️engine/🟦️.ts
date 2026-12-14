import {basename,join} from "node:path";
import {exactPreparedRendererPackageV1} from "../../../../../../../💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/📥️artifacts/🕸️engines/📸️prepared/📦️inventory/🟦️.ts";

/** 📋️ Checks a Surface delivery against the actual managed package inventory. */
export function exactPlaygroundSurfaceV1(delivery:Readonly<{root:string;entry:string;packageName:string;files:readonly string[]}>,package_:Readonly<{path:string;packageName:string;declaredFiles:readonly string[];files:readonly string[]}>):boolean{
 const name=basename(delivery.entry);if(!name.endsWith(".js"))return false;
 const base=name.slice(0,-3),expected=[base+"_bg.wasm",base+".js",base+".d.ts",base+"_bg.wasm.d.ts"],same=(a:readonly string[],b:readonly string[])=>JSON.stringify([...a].sort())===JSON.stringify([...b].sort());
 return !!base&&delivery.entry===join(delivery.root,name)&&same(delivery.files,expected)&&package_.path===delivery.root&&exactPreparedRendererPackageV1(package_,delivery.packageName,base);
}

/** 🕸️ Produces a missing engine or rebuilds Surface once after an observed source change. */
export async function ensurePlaygroundEngineV1(id:string,deferPuzzle:boolean,missing:()=>boolean,produce:()=>Promise<void>,verify:()=>Promise<boolean>):Promise<boolean>{
 if(deferPuzzle&&id==="puzzle")return true;
 const absent=missing();
 if(absent)await produce();
 if(id!=="surface"||await verify())return true;
 if(absent)return false;
 await produce();
 return verify();
}
