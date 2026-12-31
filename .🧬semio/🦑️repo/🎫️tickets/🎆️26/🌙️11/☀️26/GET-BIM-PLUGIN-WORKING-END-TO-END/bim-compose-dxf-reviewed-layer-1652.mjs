/** 🔏 Assembles the reviewed ink and decoder follow-ups over the pinned BIM DXF candidate layer. */
import assert from "node:assert/strict";
import { lstatSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { compileJsonSchemaSubset } from "../../../../../../../🧰️framework/🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import schema from "./bim-source-layer-review.schema.json";
import Parser from "web-tree-sitter";
const ticket=import.meta.dir, generated=join(ticket,"🗑️generated"), dependency=join(process.cwd(),"node_modules");
const sha=value=>Bun.SHA256.hash(value,"hex");
function pinned(name,digest) {
  const bytes=readFileSync(join(ticket,name));
  assert.equal(sha(bytes),digest,name+" changed");
  return JSON.parse(bytes.toString("utf8"));
}
const parent=pinned("bim-dxf-cargo-layer-review-1643.json","add38baed8751c691e5db4445bcfbe6eb9eff30754f96e74ff81f9db6f23c778");
assert.deepEqual(compileJsonSchemaSubset(schema).validate(parent),[]);
const utf8=process.argv.includes("--utf8");
const snapshot=process.argv.includes("--snapshot");
const dash=process.argv.includes("--dash");
assert.ok((!snapshot||utf8)&&(!dash||snapshot));
const layers=[
  pinned("bim-sheet-ink-linear-fragment-1649.json","f4f7e9c42617be04f7584648034092a6ffa1d421f02594f10cda3ef3047324ce"),
  pinned("bim-sheet-ink-wrap-fragment-1651.json","f78f59c6bf2c26aa68076d7143b4e28e1de8a4b31738c69d7b62586493658b05"),
  pinned("bim-dxf-decode-mount-draft.json",utf8?"c3a11136d008a9971b44c01ece37fa56da2d10df5c73eb976e0c8e42af6ff767":"9786871a932253385f16a59b0b53e45aaef4594d603e070c9e956c749b457abc"),
];
const current=new Map(parent.changes.map(row=>[row.path,row]));
const draft=readFileSync(join(generated,"sheet-draft-1625.json"));
assert.equal(sha(draft),"dc1761f0bd0d5089b86dd94728fcf68555a7ece1ac9e96af2842c49451144190");
const directlyReviewed=JSON.parse(readFileSync(join(generated,"am/04/stage.json"),"utf8")).objects;
const original=new Map(JSON.parse(draft).changes.map(row=>[row.path,row.after]));
for(const fragment of layers) for(const row of fragment) {
  const previous=current.get(row.path);
  const input=previous?.after??original.get(row.path)??directlyReviewed[row.path];
  assert.equal(row.before,input,"Wrong follow-up preimage at "+row.path);
  if(!previous&&!original.has(row.path)) {
    assert.ok(input,"Missing native parent object");
    assert.equal(sha(readFileSync(join(generated,"am/04/objects",input))),input);
  }
  current.set(row.path,{...row,before:previous?previous.before:row.before});
}
const review={...parent,changes:[...current.values()]};
if(snapshot){
  const previous=pinned("bim-dxf-cargo-layer-review-1654.json","089451b60d58434c5d0b9aef02a4b96feef1de27607962312c951d3fc571cd36");
  assert.deepEqual(review,previous,"Reconstructed review differs from exact parent");
  const frozen=pinned("🗑️generated/anw-source.json","6f733090ecfaac5e3da21aeb6ecb79dfd030d2ddbdd480d51d8a706bdc547eaf");
  function fold(rows){
    for(const row of rows){
      const prior=current.get(row.path);
      if(prior) assert.ok(prior.after===row.before&&prior.stage===row.stage,"Snapshot preimage changed at "+row.path);
      else {
        assert.equal(row.before,null);
        assert.ok(!original.has(row.path),"Snapshot fixture already exists in the neutral layer");
        assert.equal(lstatSync(join(frozen.snapshot,row.path),{throwIfNoEntry:false}),undefined,"Snapshot fixture already exists in the frozen cut");
        const batches=join(generated,"am");
        for(const path of readdirSync(batches)) {
          const receipt=JSON.parse(readFileSync(join(batches,path,"stage.json"),"utf8"));
          assert.ok(!Object.hasOwn(receipt.objects,row.path),"Snapshot fixture already exists in the frozen batch");
        }
      }
      current.set(row.path,{...row,before:prior?.before??null});
    }
    review.changes=[...current.values()];
  }
  fold(pinned("bim-dxf-snapshot-draft.json","2053ef699d302cccf2e2091edd51b4ec99e4ff20b4df6b8e387802fc8e5cb560"));
  if(dash){
    const reviewed=pinned("bim-dxf-cargo-layer-review-1712.json","0b68562ed524fd4dc91733e72e595e6b12951a0573ccd272f4dbf19df3ca3f0d");
    assert.deepEqual(review,reviewed,"Reconstructed review differs from exact DXF parent");
    fold(pinned("bim-dxf-dash-noalloc-draft.json","a82558c1cc067cdfd39cfd0c60ac3a72a33f3ec0b09c514c4421922c212a0abf").map(row=>({...row,stage:"guest",source:"object"})));
  }
}
assert.deepEqual(compileJsonSchemaSubset(schema).validate(review),[]);
assert.equal(review.changes.filter(row=>row.path.endsWith("/Cargo.toml")).length,2);
await Parser.init({locateFile:()=>join(dependency,"web-tree-sitter/tree-sitter.wasm")});
const parser=new Parser();
parser.setLanguage(await Parser.Language.load(join(dependency,"tree-sitter-wasms/out/tree-sitter-rust.wasm")));
for(const row of review.changes) {
  const bytes=readFileSync(join(generated,"sheet-objects",row.after));
  assert.equal(sha(bytes),row.after,"Unexpected reviewed object at "+row.path);
  const source=bytes.toString("utf8");
  if(row.path.endsWith(".rs")) {
    const tree=parser.parse(source);
    assert.equal(tree.rootNode.hasError(),false,"Invalid Rust at "+row.path);
    tree.delete();
  } else if(row.path.endsWith(".toml")) Bun.TOML.parse(source);
  else if(row.path.endsWith(".json")) JSON.parse(source);
}
const bytes=JSON.stringify(review,null,2)+"\n";
writeFileSync(join(ticket,dash?"bim-dxf-cargo-layer-review-1739.json":snapshot?"bim-dxf-cargo-layer-review-1712.json":utf8?"bim-dxf-cargo-layer-review-1654.json":"bim-dxf-cargo-layer-review-1652.json"),bytes,{flag:"wx"});
console.log(JSON.stringify({paths:review.changes.length,sha256:sha(bytes)}));
