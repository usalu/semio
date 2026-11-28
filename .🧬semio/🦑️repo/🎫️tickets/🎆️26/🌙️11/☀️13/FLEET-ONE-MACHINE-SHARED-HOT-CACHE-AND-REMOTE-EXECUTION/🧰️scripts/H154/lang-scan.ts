import {readFileSync} from "node:fs";
const L="/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚖️laws/🗣️language-catalogs/";
const m=await import(L+"🟦️.ts");
const allow=JSON.parse(readFileSync(L+"🔒️allowlist/🔣️.json","utf8"));
const sources=m.readLanguageLawSourcesV1("/Users/ueli/Documents/semio");
const f=m.languageLawFindingsV1(sources,allow);
console.log(f.length);for(const x of f)console.log(JSON.stringify(x).replace(/🧰️framework\/🛍️products\/🦑️repo\/🔨️modules\/📚️library/,"LIB"));
