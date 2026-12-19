const mesh=await import(new URL("file:///Users/ueli/Documents/semio/%F0%9F%A7%B0%EF%B8%8Fframework/%F0%9F%9B%8D%EF%B8%8Fproducts/%F0%9F%A6%91%EF%B8%8Frepo/%F0%9F%94%A8%EF%B8%8Fmodules/%F0%9F%A4%9D%EF%B8%8Fshared-worktree/%F0%9F%94%81%EF%B8%8Freplica/%F0%9F%A7%B7%EF%B8%8Fsidecars/%F0%9F%95%B8%EF%B8%8Fmesh/%F0%9F%9F%A8%EF%B8%8F.mjs").href);
const [peer,verb,json]=process.argv.slice(2);
const directory=mesh.meshDirectoryV1(),origin=JSON.parse(await (await import("node:fs/promises")).readFile(directory+"/origin.json","utf8"));
const entry=mesh.meshReadStoreV1(origin.storeRoot).roster.find(row=>row.originId===peer);
const outcome=await mesh.meshCallV1({peer:entry,verb,args:[],directory,stdin:s=>{s.end(json);},timeoutSeconds:300});
console.log(JSON.stringify(outcome.answer??outcome));
