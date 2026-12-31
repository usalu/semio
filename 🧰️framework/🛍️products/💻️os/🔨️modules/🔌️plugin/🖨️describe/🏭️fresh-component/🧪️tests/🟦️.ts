import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import fixture from "./exact-retained-origin.json" with {type:"json"};
import {createHash} from "node:crypto";
import {mkdirSync,mkdtempSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import ts from "typescript";
import {checkoutSnapshotBaseV1,checkoutSnapshotIdV1,checkoutSnapshotProtocolV1} from "../../../../../../../🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import {freshComponentCompilerManifestV1} from "../🟦️.ts";

test("the component reader receives the retained claim from the requested selection", () => {
  const { producer, selection, consumer, property } = fixture.forwarding;
  const root = fileURLToPath(new URL("../🟦️.ts", import.meta.url));
  const program = ts.createProgram([root], { noLib: true, noResolve: true });
  const checker = program.getTypeChecker();
  const source = program.getSourceFile(root)!;
  const fn = source.statements.find(node => ts.isFunctionDeclaration(node) && node.name?.text === producer);
  if (!fn || !ts.isFunctionDeclaration(fn)) throw Error("Component producer required");
  const parameter = fn.parameters.find(node => ts.isIdentifier(node.name) && node.name.text === selection);
  if (!parameter) throw Error("Retained selection parameter required");
  const selectionSymbol = checker.getSymbolAtLocation(parameter.name);
  if (!selectionSymbol) throw Error("Retained selection binding required");
  const calls: ts.CallExpression[] = [];
  const visit = (node: ts.Node) => {
    if (ts.isCallExpression(node) && ts.isIdentifier(node.expression) && node.expression.text === consumer) calls.push(node);
    ts.forEachChild(node, visit);
  };
  visit(fn);
  expect(calls).toHaveLength(1);
  const argument = calls[0]?.arguments.at(-1);
  if (!argument || !ts.isPropertyAccessExpression(argument)) throw Error("Retained claim argument required");
  expect(argument.name.text).toBe(property);
  const declaration = checker.getSymbolAtLocation(argument.expression)?.valueDeclaration;
  if (!declaration || !ts.isVariableDeclaration(declaration) || !declaration.initializer) throw Error("Captured retained selection required");
  let capturesSelection = false;
  const findSelection = (node: ts.Node) => {
    if (ts.isIdentifier(node) && checker.getSymbolAtLocation(node) === selectionSymbol) capturesSelection = true;
    ts.forEachChild(node, findSelection);
  };
  findSelection(declaration.initializer);
  expect(capturesSelection).toBe(true);
});

test("component provenance selects the exact verified live or snapshot source manifest",async()=>{
 const root=realpathSync(mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"component-origin-"))),crate="plugin",content="[package]\nname='fixture'\n",protocol=checkoutSnapshotProtocolV1(),rows="f\tplugin/Cargo.toml\t"+createHash("sha256").update(content).digest("hex")+"\t-\n",digest=createHash("sha256").update(rows).digest("hex");
 const priorCache=process.env.SEMIO_LAND_CACHE;process.env.SEMIO_LAND_CACHE=root;
 const snapshot=join(checkoutSnapshotBaseV1(root),checkoutSnapshotIdV1(digest));
 try{
  mkdirSync(join(root,crate),{recursive:true});writeFileSync(join(root,crate,"Cargo.toml"),content);
  mkdirSync(join(snapshot,crate),{recursive:true});writeFileSync(join(snapshot,crate,"Cargo.toml"),content);writeFileSync(join(snapshot,protocol.rowsName),rows);writeFileSync(join(snapshot,protocol.receiptName),JSON.stringify({origin:root,digest,files:1,bytes:content.length}));
  const origin=(workspace:string,mode:"prototype"|"release")=>({version:1 as const,workspace,mode,cwd:workspace,manifest:join(workspace,"Cargo.toml"),buildDirectory:join(root,"build"),targetDirectory:join(root,"target"),cargoHome:join(root,"cargo")});
  const live=origin(root,"prototype"),frozen=origin(snapshot,"release");
  expect(await freshComponentCompilerManifestV1(root,crate,"prototype",live,live)).toBe(join(root,crate,"Cargo.toml"));
  expect(await freshComponentCompilerManifestV1(root,crate,"release",frozen,frozen)).toBe(join(snapshot,crate,"Cargo.toml"));
  const falseRelease=origin(root,"release");await expect(freshComponentCompilerManifestV1(root,crate,"release",falseRelease,falseRelease)).rejects.toThrow();
  await expect(freshComponentCompilerManifestV1(root,crate,"release",frozen,{...frozen,manifest:join(root,"Cargo.toml")})).rejects.toThrow();
  await expect(freshComponentCompilerManifestV1(root,crate,"release",frozen,{...frozen,cwd:root})).rejects.toThrow();
  await expect(freshComponentCompilerManifestV1(root,"../foreign","release",frozen,frozen)).rejects.toThrow();
  writeFileSync(join(snapshot,protocol.receiptName),JSON.stringify({origin:join(root,"foreign"),digest,files:1,bytes:content.length}));
  await expect(freshComponentCompilerManifestV1(root,crate,"release",frozen,frozen)).rejects.toThrow();
 }finally{if(priorCache===undefined)delete process.env.SEMIO_LAND_CACHE;else process.env.SEMIO_LAND_CACHE=priorCache;rmSync(snapshot,{recursive:true,force:true});rmSync(root,{recursive:true,force:true});}
});

test("retained component compiler observation must come from the selected managed generation",async()=>{
 const root=realpathSync(mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"component-retained-"))),crate="plugin",protocol=checkoutSnapshotProtocolV1(),db=new Database(":memory:");
 const priorCache=process.env.SEMIO_LAND_CACHE;process.env.SEMIO_LAND_CACHE=root;
 const retained=(content:string)=>{
  const rows="f\tplugin/Cargo.toml\t"+createHash("sha256").update(content).digest("hex")+"\t-\n",digest=createHash("sha256").update(rows).digest("hex"),sourceRoot=join(checkoutSnapshotBaseV1(root),checkoutSnapshotIdV1(digest));
  mkdirSync(join(sourceRoot,crate),{recursive:true});writeFileSync(join(sourceRoot,crate,"Cargo.toml"),content);writeFileSync(join(sourceRoot,protocol.rowsName),rows);writeFileSync(join(sourceRoot,protocol.receiptName),JSON.stringify({origin:root,digest,files:1,bytes:Buffer.byteLength(content)}));return {sourceRoot,sourceDigest:digest};
 };
 try{
  mkdirSync(join(root,crate));writeFileSync(join(root,crate,"Cargo.toml"),"[package]\nname='fixture'\n");
  const sources={live:{sourceRoot:root,sourceDigest:""},held:retained("[package]\nname='fixture'\n# held\n"),foreign:retained("[package]\nname='fixture'\n# foreign\n")};
  for(const row of fixture.cases){
   const workspace=sources[row.observed as keyof typeof sources].sourceRoot,sourceRoot=sources[row.claimed as keyof typeof sources].sourceRoot,sourceDigest=sources[row.digest as keyof typeof sources].sourceDigest,mode=row.mode as "prototype"|"release";
   const origin={version:1 as const,workspace,mode,cwd:workspace,manifest:join(workspace,"Cargo.toml"),buildDirectory:join(root,"build"),targetDirectory:join(root,"target"),cargoHome:join(root,"cargo")};
   expect(Boolean(db.query("select ?='release' and ?=? and ?=?").values(mode,row.observed,row.claimed,row.observed,row.digest)[0]![0])).toBe(row.accept);
   const actual=freshComponentCompilerManifestV1(root,crate,mode,origin,origin,{sourceRoot,sourceDigest});
   if(row.accept)await expect(actual).resolves.toBe(join(sourceRoot,crate,"Cargo.toml"));else await expect(actual).rejects.toThrow("Exact retained component compiler source required");
  }
 }finally{if(priorCache===undefined)delete process.env.SEMIO_LAND_CACHE;else process.env.SEMIO_LAND_CACHE=priorCache;db.close();rmSync(root,{recursive:true,force:true});}
});
