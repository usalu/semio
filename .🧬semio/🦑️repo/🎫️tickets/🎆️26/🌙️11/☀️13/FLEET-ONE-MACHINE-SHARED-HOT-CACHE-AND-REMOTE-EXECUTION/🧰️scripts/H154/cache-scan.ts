const L="/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/";
const m=await import(L+"⚖️laws/🔒️cache-correctness/🟦️.ts");
const plugin=await import(L+"🏗️build/🕸️graph/📥️inference/🟨️.mjs");await plugin.libraryBootstrap;
const records=m.repositoryCacheRecordsV1("/Users/ueli/Documents/semio",plugin.cacheInternals);
const f=m.cacheCorrectnessRepositoryFindingsV1(records);
console.log(f.length);for(const x of f)console.log(x.rule,x.id);
process.exit(0);
