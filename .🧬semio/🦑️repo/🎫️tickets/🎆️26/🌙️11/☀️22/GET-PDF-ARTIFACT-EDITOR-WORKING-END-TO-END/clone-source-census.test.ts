import {readRustSourceClosureV1} from "@semio-tech/process/artifacts/native-build/source";
import {limitsCfgSetsV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/🦀️crates/🟦️.ts";
import {readFile} from "node:fs/promises";
import {test,expect} from "bun:test";
import {readFileSync,statSync} from "node:fs";
import {resolve,dirname} from "node:path";
import fixture from "./clone-source-census.json";
const root=process.cwd();
test("each clone-source test target owns its bounded original law closure",()=>{
 const manifest=Bun.TOML.parse(readFileSync(resolve(root,fixture.manifest),"utf8")) as any;
 expect((manifest.test??[]).some((row:any)=>row.name==="source-laws" && resolve(dirname(resolve(root,fixture.manifest)),row.path)===resolve(root,fixture.targets[1]!.root))).toBe(true);
 for(const row of fixture.targets){const seen=new Set<string>(),pending=[resolve(root,row.root)];while(pending.length){const file=pending.pop()!;if(seen.has(file))continue;seen.add(file);const source=readFileSync(file,"utf8");for(const match of source.matchAll(/#\s*\[\s*path\s*=\s*"([^"]+)"\s*\]/gu))pending.push(resolve(dirname(file),match[1]!));}expect([...seen].sort(),row.name).toEqual(row.files.map(file=>resolve(root,file)).sort());expect(seen.size,row.name).toBeLessThanOrEqual(fixture.maxFiles);expect([...seen].reduce((n,file)=>n+statSync(file).size,0),row.name).toBeLessThanOrEqual(fixture.maxBytes);}
});
test("independent Rust parser accepts the wrapper and moved laws",async()=>{const {default:Parser}=await import("web-tree-sitter");await Parser.init();const language=await Parser.Language.load(resolve(dirname(Bun.resolveSync("tree-sitter-wasms/package.json",root)),"out/tree-sitter-rust.wasm"));const parser=new Parser();parser.setLanguage(language);for(const file of fixture.targets[1]!.files.filter(file=>!file.includes("🧪️law-bank/"))){const tree=parser.parse(readFileSync(resolve(root,file),"utf8"));expect(tree.rootNode.hasError(),file).toBe(false);}});

test("compiler source reader accounts for embedded fixtures with safety margin",async()=>{
 const cfg=[...limitsCfgSetsV1([], "darwin", "arm64")[0]!.cfg,"test"],manifest=resolve(root,fixture.manifest);const read=async(path:string)=>{try{return await readFile(path)}catch(error:any){if(error.code==="ENOENT")return null;throw error;}};
 const closures=await Promise.all(fixture.targets.map(row=>readRustSourceClosureV1([resolve(root,row.root)],root,cfg,read,{manifestDirectory:dirname(manifest),generated:()=>undefined})));
 for(let i=0;i<closures.length;i++){const rows=closures[i]!;expect(rows.length,fixture.targets[i]!.name).toBeLessThanOrEqual(fixture.maxFiles);expect(rows.reduce((n,row)=>n+row.bytes,0),fixture.targets[i]!.name).toBeLessThanOrEqual(fixture.maxBytes-5120);}
 const law="🎟️admission/🧪️tests/🦀️.rs";expect(closures[0]!.some(row=>row.path.endsWith(law))).toBe(false);expect(closures[1]!.some(row=>row.path.endsWith(law))).toBe(true);
 expect(closures[0]!.some(row=>row.kind==="embedded" && row.path.endsWith("🔐️custody.json"))).toBe(true);
});
