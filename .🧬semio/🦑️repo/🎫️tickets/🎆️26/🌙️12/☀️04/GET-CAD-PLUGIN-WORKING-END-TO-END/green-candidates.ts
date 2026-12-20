const base=process.cwd()+"/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟢️green-generation/";
const [{greenReceiptsV1},{greenContractsV1},{greenAcceptedDigestsV1}]=await Promise.all([import(base+"🟦️.ts"),import(base+"📜️contracts/🟦️.ts"),import(base+"📜️contracts/🧾️witness/🟦️.ts")]);
const root=process.cwd(),storeRoot="/Volumes/semio-store",triple="darwin-arm64",receipts=greenReceiptsV1(storeRoot,triple),need=greenContractsV1(root);
if(!need)throw Error("Live contract set unavailable");
const accepts=greenAcceptedDigestsV1({root,storeRoot,triple,receipts,need});
const compatible=receipts.filter(row=>Object.entries(need).every(([path,digest])=>row.contracts[path]===digest||accepts[path]?.includes(row.contracts[path])));
console.log(JSON.stringify({receipts:receipts.length,compatible:compatible.map(row=>({generation:row.generation,binary:row.binary.sha256,publishedAtMs:row.publishedAtMs,publisher:row.publisher}))}));
