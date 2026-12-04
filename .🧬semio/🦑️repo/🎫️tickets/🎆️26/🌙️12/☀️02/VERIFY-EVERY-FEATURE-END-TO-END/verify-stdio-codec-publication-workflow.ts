import assert from "node:assert/strict";
import { randomUUID } from "node:crypto";
import { closeSync, lstatSync, mkdirSync, mkdtempSync, openSync, readFileSync, readdirSync, renameSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { Database } from "bun:sqlite";
import ts from "typescript";
import fixture from "../../../../../../../🌎️hub/🧩️compositions/🗄️stdio/📇️publication/🧪️tests/🧫️fixtures/♻️native-receipt/🔣️.json";
import { projectNativeCodecReceiptPublicationV1, selectNativeCodecPublicationFactoryV1 } from "../../../../../../../🌎️hub/🧩️compositions/🗄️stdio/📇️publication/♻️native-receipt/🟦️.ts";

const sourcePath = new URL("../../../../../../../🌎️hub/🧩️compositions/🗄️stdio/📦️packages/🦀️rust/🪢️native-codec-and-sqlite-scripts/🟦️.ts", import.meta.url);
const source = ts.createSourceFile("codec.ts", await Bun.file(sourcePath).text(), ts.ScriptTarget.Latest, true);
const declaration = source.statements.find(row => ts.isClassDeclaration(row) && row.name?.text === "NativeCodecProjectionScript");
assert.ok(declaration);
const transpiled = ts.transpileModule(declaration.getText(source).replace(/^export /u, "") + "; return NativeCodecProjectionScript;",
  { compilerOptions: { target: ts.ScriptTarget.ES2022 } }).outputText;

const generated = fileURLToPath(new URL("./🗑️generated/",import.meta.url));
const scratch = mkdtempSync(join(generated,"stdio-codec-workflow-"));
assert.match(relative(generated,scratch), /^stdio-codec-workflow-[a-zA-Z0-9]+$/u);
const bundle = join(scratch,"hub","packages","rust");
const factoryPath = resolve(bundle,"../../🔌️plugin/📇️catalog/📜️native-codec-factories.json");
const catalogPath = resolve(bundle,"../../📇️publication/📜️native-catalog.json");
const definitionPath = join(scratch,"artifact","definition.json");
const protocolPath = join(scratch,"artifact","protocol.semio");
const current = [fixture.receipt,{ ...fixture.receipt, factoryId: "stdio.native.png.parallel.v1", packSchemaHash: "2".repeat(64) }];
const rows = current.map(row => ({
  artifact: "png", factory_id:row.factoryId, artifact_kind:row.artifactKind, artifact_schema:row.artifactSchema,
  extension:row.extension, definition_path:"artifact/definition.json",protocol_path:"artifact/protocol.semio",
  pack_schema_hash:"3".repeat(64), protocol_source_sha256:row.protocolSourceSha256,
}));
const factorySource = JSON.stringify({receipts:rows});
const catalogSource = JSON.stringify({nativeCodecs:current,openTargets:[]});
const initial = JSON.stringify({id:fixture.receipt.artifactKind,codecs:rows.map(row=>({native_factory:row})),title:"Preserve"});
using oracle = new Database(":memory:");
const bindings = oracle.query<{id:string;hash:string},[string]>(`
  SELECT value -> 'native_factory' ->> 'factory_id' AS id,
         value -> 'native_factory' ->> 'pack_schema_hash' AS hash
  FROM json_each(?,'$.codecs') ORDER BY id
`);
class Bundle {
  constructor(readonly root:string, readonly repoRoot:string, readonly invocation:object) {}
}
try {
  for (const path of [factoryPath,catalogPath,definitionPath,protocolPath]) mkdirSync(dirname(path),{recursive:true});
  writeFileSync(factoryPath,factorySource);
  writeFileSync(catalogPath,catalogSource);
  writeFileSync(protocolPath,fixture.protocol);
  for (const {mode,emitted,expected,failWrite=false} of [
    {mode:[],emitted:current,expected:current},
    {mode:["refresh",current[0]!.factoryId],emitted:[current[0]!],expected:[current[0]!]},
    {mode:[],emitted:[current[0]!,current[0]!],expected:[]},
    {mode:[],emitted:current,expected:[],failWrite:true},
  ]) {
    writeFileSync(definitionPath,initial);
    const calls: string[] = [];
    const run = async (_invocation:object,_command:string,args:string[],_workspace:string,label:string,_policy:object,
      options?:{onLine?:(line:string)=>void}) => {
      calls.push(label);
      if(label==="native-codec-publication") {
        for(const row of emitted) options?.onLine?.("native-codec-publication="+JSON.stringify(row));
        return;
      }
      assert.deepEqual(args,["repo","run","@semio-tech/stdio-preparation:prepare","--exclude-dependencies"]);
      assert.equal(readFileSync(factoryPath,"utf8"),factorySource);
      assert.equal(readFileSync(catalogPath,"utf8"),catalogSource);
      const actual = readFileSync(definitionPath,"utf8");
      assert.equal(JSON.parse(actual).title,"Preserve");
      const changed = new Map(expected.map(row=>[row.factoryId,row.packSchemaHash]));
      assert.deepEqual(bindings.all(actual),bindings.all(initial).map(row=>({id:row.id,hash:changed.get(row.id)??row.hash})));
    };
    const write = (target: number, content: string) => {
      if(failWrite) throw new Error("simulated write failure");
      writeFileSync(target,content);
    };
    const Command = new Function("BundleScript","checkScriptInvocation","closeSync","lstatSync","openSync","readFileSync","renameSync","rmSync","writeFileSync","randomUUID","dirname","join","resolve",
      "buildBudgetMs","devToolingEnv","runRepositoryCommand","projectNativeCodecReceiptPublicationV1","selectNativeCodecPublicationFactoryV1",
      transpiled)(Bundle,()=>{},closeSync,lstatSync,openSync,readFileSync,renameSync,rmSync,write,randomUUID,dirname,join,resolve,()=>1000,(input:object)=>input,
      run,projectNativeCodecReceiptPublicationV1,selectNativeCodecPublicationFactoryV1);
    const execution = new Command(bundle,scratch,{}).run(mode);
    if(expected.length) {
      await execution;
      assert.deepEqual(calls,["native-codec-publication","stdio-catalog-publication"]);
    } else {
      await assert.rejects(execution,failWrite ? /simulated write failure/u : /Repeated native codec publication receipt/u);
      assert.deepEqual(calls,["native-codec-publication"]);
      assert.equal(readFileSync(definitionPath,"utf8"),initial);
      assert.deepEqual(readdirSync(dirname(definitionPath)).filter(file=>file.startsWith(".stdio-")),[]);
    }
  }
  console.log("Bulk, scoped, duplicate and failed-write workflows match the independent binding reference.");
} finally {
  rmSync(scratch,{recursive:true,force:true});
}
