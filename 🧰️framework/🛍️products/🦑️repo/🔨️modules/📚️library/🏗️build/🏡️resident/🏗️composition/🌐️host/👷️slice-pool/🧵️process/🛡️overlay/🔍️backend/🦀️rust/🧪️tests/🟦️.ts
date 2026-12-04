import{expect,test}from"bun:test";
import{createHash}from"node:crypto";
import{readFileSync}from"node:fs";
import ts from"typescript";
import{Database}from"bun:sqlite";
import Ajv from"ajv";
import{createScriptProcessEnvelope,withScriptProcessEnvelope,createIssuedResourceControlV1}from"../../../../../../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import{rustupToolchainSealV1}from"../../../../../../../../../../⚡️caching/🚀️bootstrap/🛠️tools/🦀️rustup/🟦️.ts";
import{captureOverlayRustBindingV1,withBoundOverlayRustToolchainV1}from"../🟦️.ts";
import fixture from"./🔣️.json" with{type:"json"};
import schema from"../🧬️schema/🔣️.json" with{type:"json"};

test("Rust binding rejects an invented reader before touching the supplied toolchain",async()=>{
 await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"fixture:overlay-rust",maximumElapsedMilliseconds:0},{},Date.now()),async original=>{
  const phase=createIssuedResourceControlV1(original,"fixture:overlay-rust",0);let touched=0;const fake={root:"/fake",digest:"a".repeat(64),request:"b".repeat(64),sourceDigest:"c".repeat(64),channel:"nightly",rustc:"/fake/rustc",cargo:"/fake/cargo",host:"aarch64-apple-darwin",environment:{},recheck:async()=>{touched++;}};
  await expect(captureOverlayRustBindingV1(fake,fixture.target,original,phase)).rejects.toThrow();
  const expected={version:1 as const,target:fixture.target,generation:"a".repeat(64),program:"b".repeat(64),sysroot:"c".repeat(64),linker:"d".repeat(64),request:"e".repeat(64),source:"f".repeat(64)};expect(new Ajv({strict:true}).validate(schema,expected)).toBe(true);
  await expect(withBoundOverlayRustToolchainV1(fake,expected,original,phase,async()=>{touched++;})).rejects.toThrow();expect(touched).toBe(0);
 });
});

test("complete generation identity changes when its driver changes but rustc bytes stay fixed",()=>{
 const db=new Database(":memory:"),digests:string[]=[];try{for(const rows of fixture.generations){db.exec("DROP TABLE IF EXISTS files;CREATE TABLE files(path TEXT PRIMARY KEY,row TEXT)");for(const row of rows)db.query("INSERT INTO files VALUES (?,?)").run(row.path,JSON.stringify(row));const ordered=db.query<{row:string},[]>("SELECT row FROM files ORDER BY path").all().map(row=>JSON.parse(row.row)),oracle=createHash("sha256").update(JSON.stringify({version:1,files:ordered})).digest("hex"),actual=rustupToolchainSealV1(rows as never);expect(actual).toBe(oracle);digests.push(actual);}expect(fixture.generations[0]![0]).toEqual(fixture.generations[1]![0]);expect(digests[0]).not.toBe(digests[1]);}finally{db.close();}
});

test("only managed sealed readers can acquire the complete-generation identity",()=>{
 const source=readFileSync(new URL("../../../../../../../../../../⚡️caching/🚀️bootstrap/🛠️tools/🦀️rustup/📥️installation/🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("rustup.ts",source,ts.ScriptTarget.Latest,true),owners:string[]=[];
 const visit=(node:ts.Node):void=>{if(ts.isCallExpression(node)&&node.expression.getText(tree)==="sealedReaders.add"){let owner:ts.Node|undefined=node;while(owner&&!ts.isFunctionDeclaration(owner))owner=owner.parent;owners.push(owner&&ts.isFunctionDeclaration(owner)?owner.name?.text??"":"");}ts.forEachChild(node,visit);};visit(tree);
 expect(owners).toEqual(["withRepositoryRustToolchainOwnedV1"]);
});
