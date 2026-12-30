/** 🪓️ Which paths of a stage are built into the native `repo` program (the land gate's own reader) and which are part of the sync service's code digest (the digest's own functions). Usage: bun typecheck-7-split.ts <stage folder> (run from the repository root). */
import {readFileSync} from "node:fs";
import {join,posix} from "node:path";

const root=process.cwd(),stage=JSON.parse(readFileSync(join(process.argv[2]!,"stage.json"),"utf8")) as {bases:Record<string,string|null>},paths=Object.keys(stage.bases);
const L="🧰️framework/🛍️products/🦑️repo/🔨️modules/";
const native=await import(join(root,L,"📚️library/🏗️build/🚉️land/🧬️native/🟦️.ts"));
const read=(path:string)=>{try{return readFileSync(join(root,path),"utf8");}catch{return undefined;}};
console.log("BUILT INTO repo:",JSON.stringify(native.landNativeBuiltV1(root,paths,read),null,1));
const support=await import(join(root,L,"🤝️shared-worktree/🛡️resilience/🧱️attestation-support/🟦️.ts")),shared=join(root,L,"🤝️shared-worktree");
const own:string[]=await support.moduleSourcesV1(shared),imported:string[]=await support.importClosureV1(shared,own);
const sealed=new Set([...own,...imported].map(path=>posix.normalize(posix.join(L+"🤝️shared-worktree",path))));
console.log("sync code digest:",own.length,"module sources,",imported.length,"imported files");
for(const path of paths)if(sealed.has(path))console.log("IN SYNC CODE DIGEST:",path);
