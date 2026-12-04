import {readRustSourceClosureV1} from "@semio-tech/process/artifacts/native-build/source";
import {limitsCfgSetsV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/🦀️crates/🟦️.ts";
import {readFile} from "node:fs/promises";
import {test,expect} from "bun:test";
import {readFileSync,statSync} from "node:fs";
import {resolve,dirname} from "node:path";
import fixture from "./retained-boundary-cases.json";
const root=process.cwd(),parse=(path:string)=>Bun.TOML.parse(readFileSync(resolve(root,path),"utf8")) as any;
test("retained diff owns a distinct bounded closure and the law modules remain attached",()=>{
 const pkg=parse(fixture.package),parent=parse(fixture.parent),files=fixture.files.map(file=>resolve(root,file));
 expect(pkg.package.name).toBe("semio-framework-replication-retained-diff");
 expect(Object.keys(pkg.dependencies).sort()).toEqual([...fixture.dependencies].sort());
 expect(parse("🧰️framework/Cargo.toml").workspace.members).toContain(fixture.package.replace("🧰️framework/", "").replace("/Cargo.toml", ""));
 expect(parent.dependencies[pkg.package.name].path).toBeDefined();
 expect(parent.test.some((row:any)=>row.name==="original-diff-receiving" && row.path.includes("🫴️receiving"))).toBe(true);
 for(const name of ["semio-framework-value-control-contract","semio-framework-value-native-decoding","semio-framework-value-native-decode-handoff","semio-framework-job-testing-caller","semio-framework-job-context"]){const path=resolve(dirname(resolve(root,fixture.parent)),parent["dev-dependencies"][name].path,"Cargo.toml");expect((Bun.TOML.parse(readFileSync(path,"utf8")) as any).package.name).toBe(name);}
 const seen=new Set<string>(),pending=[files[0]!];while(pending.length){const file=pending.pop()!;if(seen.has(file))continue;seen.add(file);const source=readFileSync(file,"utf8");for(const match of source.matchAll(/#\s*\[\s*path\s*=\s*"([^"]+)"\s*\]/gu))pending.push(resolve(dirname(file),match[1]!));}
 expect([...seen].sort()).toEqual([...files].sort());
 expect(seen.size).toBeLessThanOrEqual(fixture.fileBound);
 expect([...seen].reduce((sum,file)=>sum+statSync(file).size,0)).toBeLessThan(fixture.bound);
 expect(fixture.diffFiles.reduce((sum,file)=>sum+statSync(resolve(root,file)).size,0)).toBeLessThan(fixture.bound);
 for(const row of Object.values(pkg.dependencies) as any[]) if(row.path) expect(statSync(resolve(dirname(resolve(root,fixture.package)),row.path,"Cargo.toml")).isFile()).toBe(true);
 const owner=readFileSync(files[1]!,"utf8");expect(owner).toContain("🔺️diff/🧪️tests/🦀️.rs");expect(owner).toContain("🧪️tests/🦀️.rs");
 for(const lock of ["Cargo.lock","🧰️framework/Cargo.lock"]){const packages=parse(lock).package;const item=packages.find((p:any)=>p.name===pkg.package.name);expect(item.dependencies.sort()).toEqual([...fixture.dependencies].sort());expect(packages.find((p:any)=>p.name==="semio-framework-replication-retained").dependencies).toContain(pkg.package.name);}
});

test("an independent Rust parser accepts the extracted sources and migrated laws",async()=>{
 const {default:Parser}=await import("web-tree-sitter");await Parser.init();const language=await Parser.Language.load(resolve(dirname(Bun.resolveSync("tree-sitter-wasms/package.json",root)),"out/tree-sitter-rust.wasm"));const parser=new Parser();parser.setLanguage(language);
 for(const file of fixture.syntaxFiles){const tree=parser.parse(readFileSync(resolve(root,file),"utf8"));const errors:string[]=[];if(tree.rootNode.hasError()){const nodes=[tree.rootNode];while(nodes.length){const node=nodes.pop()!;if(node.type==="ERROR"||node.isMissing())errors.push(`${node.type}:${node.startPosition.row+1}`);nodes.push(...node.children);}}expect(errors,file).toEqual([]);}
});

test("same-source receiving target has an independent bounded source closure",async()=>{
 const parent=parse(fixture.parent),manifest=resolve(root,fixture.parent),entry=resolve(root,fixture.standaloneFiles[0]!);
 expect(parent.test.some((row:any)=>row.name==="same-source-receiving" && resolve(dirname(manifest),row.path)===entry)).toBe(true);
 const cfg=[...limitsCfgSetsV1([], "darwin", "arm64")[0]!.cfg,"test"];
 const inputs=await readRustSourceClosureV1([entry],root,cfg,async(path)=>{try{return await readFile(path)}catch(error:any){if(error.code==="ENOENT")return null;throw error;}},{manifestDirectory:dirname(manifest),generated:()=>undefined});
 expect(inputs.map(row=>resolve(root,row.path)).sort()).toEqual(fixture.standaloneFiles.map(file=>resolve(root,file)).sort());
 expect(inputs.length).toBeLessThanOrEqual(fixture.fileBound);
 expect(inputs.reduce((sum,row)=>sum+row.bytes,0)).toBeLessThanOrEqual(fixture.bound);
});
