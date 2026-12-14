import {join} from "node:path";
const S="/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars";
const mesh=await import(`${S}/🕸️mesh/🟨️.mjs`),heal=await import(`${S}/🚑️healer/🟨️.mjs`);
const store="/Users/Shared/semio-store",peer=process.argv[2],digest=process.argv[3]??heal.healPinnedV1(store);
const directory=mesh.meshDirectoryV1(),entry=mesh.meshReadStoreV1(store).roster.find(row=>row.originId===peer);
console.log("peer",peer,"digest",digest);
const stream=stdin=>{(async()=>{for(const chunk of mesh.meshAdoptStreamV1(join(store,"v1","bootstrap","code",digest))){if(!stdin.write(chunk))await new Promise(done=>stdin.once("drain",done));}stdin.end();})();};
const out=await mesh.meshCallV1({peer:entry,verb:"adopt",args:[digest],directory,stdin:stream,timeoutSeconds:900});
console.log(JSON.stringify(out.answer??out).slice(0,2500));
