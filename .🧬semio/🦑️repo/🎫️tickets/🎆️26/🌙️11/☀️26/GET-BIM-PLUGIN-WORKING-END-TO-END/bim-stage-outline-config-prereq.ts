import assert from "node:assert/strict";
import {readFileSync,writeFileSync} from "node:fs";
import {join} from "node:path";
const folder=import.meta.dirname,root=join(folder,"🗑️generated"),base="/Users/ueli/.l/1924/c/50f9495726ce",sha=(x:Uint8Array|string)=>Bun.SHA256.hash(x,"hex");
const input=(path:string,pin:string)=>{const b=readFileSync(path);assert.equal(sha(b),pin);return JSON.parse(b.toString())};
const selected=input(join(root,"bim-outline-presentation-dc628bfecb2efcae2f23.json"),"dc628bfecb2efcae2f23c7b9cdc159187096c179f3390d9781782c924abcfa4b");
const original=input(join(root,"bim-outline-config-read-guard.json"),"bc49dc5c9c5e58914cbc78e0ab93fbe5a0097b5ce2f9b2247809c30b9987c853");
const files=[
 [join(root,"bim-dxf-cargo-layer-review-1739-repaired-8d49f639285a13c13416.json"),"8d49f639285a13c134167636b8a4c18140d7eb930e1c34d44ad966adeb070c73"],
 [join(root,"bim-dxf-mounted-cancel-merged.json"),"5085a8a753f3f753ebcfa507e07786674d0b0abf695e197bf63c4b97ba40bee0"],
 [join(folder,"bim-dxf-history-limit-layer-review.json"),"4d39a87f5812d2426efb37bd50e79c9152bf854fd1d4bbeb7e5790661dc8e8f3"],
 [join(folder,"bim-ifc-header-preview-shared-layer-review.json"),"05de44f1cfbe59f43c276d63a2b255440242567bc73f2980b1b4b14d188615e5"],
 [join(folder,"bim-tooling-projection-layer-review.json"),"10f5275846425c085f3ee5bef638380b7cbfa02c17a6bf95c9f36244bb6b310b"]
] as const;
const others=files.map(([path,pin])=>input(path,pin));const rows=original.changes.slice(0,6);assert.equal(rows.length,6);
for(const row of rows){assert.ok(!selected.changes.some((x:{path:string})=>x.path===row.path));assert.ok(others.every(x=>!x.changes.some((y:{path:string})=>y.path===row.path)));assert.equal(sha(readFileSync(join(base,row.path))),row.before);assert.equal(sha(readFileSync(join(root,"sheet-objects",row.after))),row.after);}
const text=JSON.stringify({schema:"semio.bim.source-layer-review/v1",changes:rows},null,2)+"\n";writeFileSync(join(root,"bim-outline-153-config-prereq.json"),text);console.log(JSON.stringify({pin:sha(text),parent:"dc628bfecb2efcae2f23c7b9cdc159187096c179f3390d9781782c924abcfa4b",rows:rows.length}));
