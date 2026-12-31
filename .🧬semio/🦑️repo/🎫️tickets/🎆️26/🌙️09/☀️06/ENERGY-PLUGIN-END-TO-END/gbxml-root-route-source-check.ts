import {strict as assert} from "node:assert";
import {readFile} from "node:fs/promises";
import {dirname,relative,resolve} from "node:path";
import Parser from "web-tree-sitter";
import {createRustSourceAnalysisV1,readRustSourceClosureV1,rustEmbeddedCeilingV1,rustSourceCountsV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";
import {effectiveCargoSourceBoundaryV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🎟️admission/🟦️.ts";
import policy from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🔣️policy.json" with {type:"json"};
const energy="✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any";
const xml="✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📰️xml";
const suffix="/📦️packages/🦀️rust/Cargo.toml";
const owners=[
  [xml,["library"]],
  [xml+"/🏅️standards/🔖️1.0/🪆️subsets/🧱️base/🧬️schema/📸️snapshot",["library","unit-test"]],
  [energy+"/🚪️io",["library"]],
  [energy+"/🚪️io/📥️import",["library","unit-test"]],
  [energy+"/✏️editor",["library","natural_file_law"]],
  [energy+"/✏️editor/🔀️file-transfer",["library","unit-test"]],
] as const;
await Parser.init();
const parser=new Parser();
parser.setLanguage(await Parser.Language.load(Bun.file(Bun.resolveSync("tree-sitter-wasms/out/tree-sitter-rust.wasm",import.meta.dir)).name!));
for(const file of process.argv.slice(2).filter(file=>file.endsWith(".rs"))) {
  const tree=parser.parse(await Bun.file(file).text());
  assert.equal(tree.rootNode.hasError(),false,file);
}
const read=async(path:string)=>readFile(path).catch(error=>{if(error.code==="ENOENT")return null;throw error;});
const analysis=createRustSourceAnalysisV1();
for(const [owner,targets] of owners){
  const manifestPath=resolve(owner+suffix), dir=dirname(manifestPath);
  const manifest=Bun.TOML.parse(await Bun.file(manifestPath).text()) as any;
  const features=new Set<string>(), pending=manifest.features?.default?["default"]:[];
  while(pending.length){
    const feature=pending.pop()!;
    if(features.has(feature)||!(feature in (manifest.features??{})))continue;
    features.add(feature);
    pending.push(...manifest.features[feature].filter((name:string)=>!name.includes("/")&&!name.includes(":")));
  }
  for(const kind of targets){
    const isTest=kind!=="library";
    const file=kind==="natural_file_law"?manifest.test.find((row:{name:string})=>row.name===kind).path:manifest.lib.path;
    const cfg=[...isTest?
      ["target_arch=aarch64","target_os=macos","target_family=unix","target_vendor=apple","unix","target_pointer_width=64","proc_macro","test","debug_assertions"]:
      ["target_arch=wasm32","target_os=wasi","target_env=p2","target_family=wasm","target_vendor=unknown","target_pointer_width=32"],
      "target_endian=little","panic=abort",...["8","16","32","64","ptr"].map(size=>"target_has_atomic="+size),...[...features].map(feature=>"feature="+feature)];
    const entries=await readRustSourceClosureV1([resolve(dir,file)],process.cwd(),cfg,read,{manifestDirectory:dir,generated(){},compilerGenerated(){}},analysis,false);
    const counts=rustSourceCountsV1(entries);
    const target=kind==="natural_file_law"?kind:manifest.package.name.replaceAll("-","_");
    const maximum=effectiveCargoSourceBoundaryV1(policy.storage.sourceBoundary as any,manifest.package.metadata?.semio?.["rust-source-boundary"],{
      manifest:relative(process.cwd(),manifestPath).split("\\").join("/"),packageName:manifest.package.name,target,kind:isTest?"test":"library"});
    console.log(JSON.stringify({package:manifest.package.name,target,kind,counts,maximum}));
    assert.ok(counts.bytes<=maximum.maxSourceBytes && counts.files<=maximum.maxSourceFiles && counts.lines<=maximum.maxActiveLines
      && counts.embedded.bytes<=rustEmbeddedCeilingV1.bytes && counts.embedded.files<=rustEmbeddedCeilingV1.files);
  }
}
