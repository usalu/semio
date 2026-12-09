import{readFileSync}from"node:fs";import{nativeStorageSiblingHashV1,nativeStorageSiblingParentDirectoryV1}from"/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📍️sibling/🟦️.ts";
const root=process.argv[2]!;const rows=readFileSync(root+"/storage-events.jsonl","utf8").trim().split("\n").map(l=>JSON.parse(l));const c:Record<string,number>={};
for(const e of rows){const a=e.allocation;if(!a?.child)continue;const k=[a.kind==="compiler-state","kind",a.child.maximumPhysicalBytes<a.bytes,"bytes",nativeStorageSiblingHashV1(nativeStorageSiblingParentDirectoryV1(root),a.child.directory)!==undefined,"sibling"].join(",");c[k]=(c[k]??0)+1;}
console.log(c);
