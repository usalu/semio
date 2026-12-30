import assert from "node:assert/strict";
import { Database } from "bun:sqlite";
import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const mode = process.argv[2] ?? "diagnostic";
assert(["diagnostic", "point", "placeholder", "occurrence", "token", "hit", "hit-scaled", "hit-viewport", "multiline", "offset-limit", "hit-parity"].includes(mode));
const root = resolve(process.argv[3] ?? ".cache/b/p/m/browser/release/wasm-packages/901f7777ac37d0b41cc143fe");
const pkgBytes = await readFile(join(root,"package.json"));
const ownerBytes = await readFile(join(root,".semio-artifact.json"));
const pkg = JSON.parse(pkgBytes.toString("utf8"));
const owner = JSON.parse(ownerBytes.toString("utf8"));
assert.equal(pkg.name, "@semio-tech/framework-editor-rs");
assert.equal(pkg.main,"framework_editor.js");
assert.deepEqual(pkg.semioWasmOwner,{version:1,sourceOwner:"🧰️framework/🔨️modules/✍️editor/📦️packages/🦀️rust",mode:"release"});
const bindings = await readFile(join(root,pkg.main));
assert(owner.files.includes("framework_editor_bg.wasm"));
assert(owner.owner.endsWith("/✍️editor/📦️packages/🦀️rust/Cargo.toml:wasm-package"));
const wasm = await readFile(join(root,"framework_editor_bg.wasm"));
const sha = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex");
console.log(JSON.stringify({ mode, wasm: sha(wasm) }));
const m = await import(pathToFileURL(join(root,pkg.main)).href);
m.initSync({module:new WebAssembly.Module(wasm)});
const assets = resolve(".cache/b/p/m/canvas/release/port-assets");
const inputPaths = [
 "compiler-fonts/🧮️LibertinusMath-Regular.otf",
 "compiler-fonts/📖️LibertinusSerif-Regular.otf",
 "compiler-fonts/🖋️LibertinusSerif-Italic.otf",
 "compiler-fonts/⌨️LibertinusMono-Regular.otf",
 "compiler-fonts/🔤️NotoColorEmoji-subset.ttf",
 "canvas-fonts/🔤️MapLabelSans.ttf",
 "icon-pack/🔣️.json",
];
const bytes = await Promise.all(inputPaths.map(path=>readFile(join(assets,path))));
m.semioSetRuntimeAssets(...bytes);
const e = new m.EditorSession();
try {
  e.setSize(800,600,1);
  e.setText("RETURN cafe");
  e.renderFrame();
  if (mode === "hit") {
    for (const n of [40,80,160]) {
      e.setText("W".repeat(n-1)+"x");
      const time = performance.now();
      e.selectSpanAtScreen(100_000,25);
      const elapsedMs = performance.now()-time;
      assert.equal(e.selectionText(),"W".repeat(n-1)+"x");
      console.log(JSON.stringify({n,elapsedMs}));
    }
  } else if (mode === "hit-parity") {
    const db=new Database(":memory:");
    try {
      const oracle=db.query("with adjacent as (select key,value,lead(value) over(order by key) as following from json_each(?1)) select key from adjacent where following is not null and ?2 < (value+following)*0.5 order by key limit 1");
      let checks=0;
      for(const line of ["RETURN café","é🙂x","affinity","مرحبا r"," A  🙂","á a b"]){
        e.setText(line);
        const bytes=[0];
        for(const scalar of line)bytes.push(bytes.at(-1)!+Buffer.byteLength(scalar));
        const positions=bytes.map(offset=>{e.setSelectionRange(offset,offset);return JSON.parse(e.caretWorldJson()).x;});
        assert(positions.every(Number.isFinite));
        const candidates=[Math.min(...positions)-3,Math.max(...positions)+3];
        for(let i=1;i<positions.length;i++){
          const mid=(positions[i-1]+positions[i])*0.5;
          candidates.push(mid-0.01,mid,mid+0.01);
        }
        for(const point of candidates){
          const result=oracle.get(JSON.stringify(positions),point) as {key:number}|null;
          const expected=bytes[result?.key??bytes.length-1];
          e.pointerDownScreen(point,25,0);
          assert.equal(e.caret(),expected,JSON.stringify({line,point,positions,bytes}));
          assert.equal(e.anchor(),expected);
          e.pointerUpScreen(point,25,0);
          checks++;
        }
      }
      console.log(JSON.stringify({checks,wasm:sha(wasm)}));
    }finally{db.close();}
  } else if (mode === "multiline") {
    for (const n of [100,200,400,800]) {
      const sample="RETURN café"+"\n";
      e.setText(sample.repeat(n));
      e.setDiagnosticsJson("[]");
      let start=performance.now();
      e.renderFrame();
      const cold=performance.now()-start;
      e.setCaretVisible(false);
      start=performance.now();
      e.renderFrame();
      const warm=performance.now()-start;
      assert.equal(e.text(),sample.repeat(n));
      console.log(JSON.stringify({n,coldMs:cold,warmMs:warm}));
    }
  } else if (mode === "hit-scaled" || mode === "hit-viewport") {
    for (const n of [160,320,640]) {
      const sample = ("Wi ".repeat(Math.ceil(n/3))).slice(0,n-2)+" z";
      e.setText(sample);
      const steps:number[]=[];
      for(let i=0;i<4;i++){
        const start=performance.now();
        if(mode==="hit-scaled")e.selectSpanAtScreen(100_000,25);
        else e.pointerDownScreen(720,25,0);
        steps.push(performance.now()-start);
        if(mode==="hit-scaled"){assert.equal(e.selectionText(),"z");assert.equal(e.caret(),n);}
        else {assert(e.caret()>0 && e.caret()<n);assert.equal(e.anchor(),e.caret());e.pointerUpScreen(720,25,0);}
      }
      console.log(JSON.stringify({n,caret:e.caret(),coldMs:steps[0],warmMs:steps.slice(1)}));
    }
  } else {
    e.setText("RETURN café");
    const start = "RETURN caf".length;
    if (mode === "diagnostic" || mode === "point")e.setDiagnosticsJson(JSON.stringify([{start,end:mode === "point"?start:start+1,message:"demo",severity:"error"}]));
    if (mode === "placeholder")e.setPlaceholdersJson(JSON.stringify([{offset:start+1,label:"value"}]));
    if (mode === "occurrence")e.setSelectionOccurrencesJson(JSON.stringify([{start,end:start+1}]));
    if (mode === "offset-limit")e.setDiagnosticsJson(JSON.stringify([{start:4294967295,end:0,message:"invalid byte offset",severity:"error"}]));
    if (mode === "token")e.setSemanticTokensJson(JSON.stringify([{start:start+1,end:start+2,class:"ident"}]));
    e.renderFrame();
    assert.equal(e.text(),"RETURN café");
  }
} finally {
  assert.equal(sha(await readFile(join(root,"framework_editor_bg.wasm"))),sha(wasm));
  assert(pkgBytes.equals(await readFile(join(root,"package.json"))));
  assert(ownerBytes.equals(await readFile(join(root,".semio-artifact.json"))));
  assert(bindings.equals(await readFile(join(root,pkg.main))));
  for (const [i,path] of inputPaths.entries()) assert(bytes[i]!.equals(await readFile(join(assets,path))),path);
}
e.free();
