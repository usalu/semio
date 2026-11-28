import{requireShardsWritableV1}from"../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🧩️image/🟦️.ts";
const root=new URL("../../../../../../../.cache/b/r/m/u",import.meta.url).pathname;
const started=Date.now(),rows=await requireShardsWritableV1(root,{language:"en",report:line=>console.log(line)});
console.log(JSON.stringify({ms:Date.now()-started,rows}));
