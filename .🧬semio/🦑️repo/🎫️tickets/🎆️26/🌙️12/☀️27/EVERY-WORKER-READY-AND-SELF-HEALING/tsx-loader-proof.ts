/** 🧾️ One staged promotion of the sealed front door by the builder of an overlay of live plus stage, into a store of its own: nothing is published, the live store and its pointers are never named.
 * Usage: bun tsx-loader-proof.ts <overlay> <new store folder> <live checkout> */
import{existsSync,mkdirSync,realpathSync}from"node:fs";
import{join,resolve,sep}from"node:path";
const[overlay,store,live]=process.argv.slice(2).map(path=>resolve(path)) as[string,string,string];
if(!overlay||!store||!live||existsSync(store))throw Error("usage: <overlay> <new store folder> <live checkout>");
const inside=(path:string,root:string)=>path===root||path.startsWith(root+sep),library="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library",cache=join(overlay,".🧬semio/🦑️repo/⚡️cache");
if(inside(realpathSync(overlay),realpathSync(live))||inside(store,live))throw Error("the overlay and the store must lie outside the live checkout");
if(existsSync(cache)&&inside(realpathSync(cache),realpathSync(live)))throw Error("the cache of the overlay is the live cache: not safe to promote");
mkdirSync(store,{recursive:true});
const{promoteLiveTreeV1}=await import(join(overlay,library,"🏗️build/🏛️sealed/🔁️promoter/🟦️.ts"));
const result=await promoteLiveTreeV1(overlay,library+"/🏗️build/🏛️sealed/🚪️entry/🟦️.ts",{...process.env,SEMIO_LANGUAGE:"en"},(text:string)=>process.stdout.write(text),undefined,{isolatedStore:store,stage:true});
console.log(JSON.stringify({status:result.status,digest:result.pointer.digest,files:result.pointer.files,rows:result.rows}));
process.exit(result.status==="staged"?0:1);
