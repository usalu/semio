import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { createRequire } from "node:module";
const require = createRequire(process.cwd() + "/package.json"), ts = require("typescript");
const root = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/";
const input = readFileSync(root + "🗣️Interpreter/✍️input-views/🟦️.tsx","utf8");
const ledger = readFileSync(root + "🏛️ShellHost/🎯️input-ledger/🟦️.ts","utf8");
const port = readFileSync(root + "🗣️Interpreter/🎛️control-port/🟦️.ts","utf8");
let checkpoint = readFileSync(root + "🗣️Interpreter/💾️draft-checkpoint/🟦️.ts","utf8");
const fixture = readFileSync(new URL("./draft-hook-order-regression.ts",import.meta.url),"utf8");
function declarations(text: string, names: string[]) {
  const file = ts.createSourceFile("source.ts",text,ts.ScriptTarget.Latest,true,ts.ScriptKind.TS);
  return names.map(name => {
    const node = file.statements.find((item: any) => item.name?.text === name);
    assert.ok(node,"missing declaration " + name);
    return node.getText(file).replace(/^export\s+/,"");
  }).join("\n");
}
const begin = input.indexOf("type DraftPending ="), end = input.indexOf("function inputDraftScope(",begin);
assert.ok(begin >= 0 && end > begin);
const transformStart = fixture.indexOf("let extracted ="), transformEnd = fixture.indexOf("\nconst receipt =",transformStart);
assert.ok(transformStart >= 0 && transformEnd > transformStart);
let transform = fixture.slice(transformStart,transformEnd).replace('const code = new Bun.Transpiler({ loader: "ts" }).transformSync(extracted);','const code = extracted;');
transform = new Bun.Transpiler({loader:"ts"}).transformSync(transform + "\nreturn code;");
const processForTransform = {argv: process.argv.includes("--revisit") ? ["--candidate","--revisit"] : ["--candidate"]};
if (process.argv.includes("--revisit")) {
  const revisit=readFileSync(new URL("./draft-revisit-react.ts",import.meta.url),"utf8");
  const begin=revisit.indexOf("let store="), end=revisit.indexOf("\nstore=store.replace(",begin);
  assert.ok(begin>=0 && end>begin);
  const checkpointTransform=new Bun.Transpiler({loader:"ts"}).transformSync(revisit.slice(begin,end)+"\nreturn store;");
  checkpoint=new Function("readFileSync","root","assert",checkpointTransform)(readFileSync,root+"🗣️Interpreter/",assert);
}
const code = new Function("source","begin","end","assert","Bun","process",transform)(input,begin,end,assert,Bun,processForTransform);
const virtual = resolve(".semio-draft-typecheck-virtual.ts");
const source = [
  'import { useState, useRef, useEffect } from "react";',
  declarations(ledger,["InputRefusalReasonV1","InputCommitReceiptV1","InputDiagnosticV1","InputDraftDispositionV1","InputOutcomeV1","inputCommitReceiptMatchesPublicationV1"]),
  declarations(port,["UiControlCompletion"]),
  checkpoint,
  'const INPUT_COMMIT_CAPACITY_V1 = 64;',
  code,
].join("\n");
const reactTypes = join(dirname(require.resolve("@types/react/package.json")),"index.d.ts");
const options = { strict:true, noEmit:true, skipLibCheck:true, target:ts.ScriptTarget.ES2022, module:ts.ModuleKind.ESNext, moduleResolution:ts.ModuleResolutionKind.Bundler, types:[], baseUrl:process.cwd(), paths:{react:[reactTypes]} };
const host=ts.createCompilerHost(options);
const originalRead=host.readFile.bind(host), originalExists=host.fileExists.bind(host);
host.readFile=(file: string)=>resolve(file)===virtual ? source : originalRead(file);
host.fileExists=(file: string)=>resolve(file)===virtual || originalExists(file);
const program=ts.createProgram([virtual],options,host);
const diagnostics=ts.getPreEmitDiagnostics(program);
if (diagnostics.length) {
  console.error(ts.formatDiagnosticsWithColorAndContext(diagnostics,{getCanonicalFileName:(x:string)=>x,getCurrentDirectory:()=>process.cwd(),getNewLine:()=>"\n"}));
  process.exitCode=1;
} else console.log("detached revised hook type-check passed against source-extracted outcome, completion, checkpoint and installed React types");
