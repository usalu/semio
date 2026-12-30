import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { lstat, readFile } from "node:fs/promises";
import { isAbsolute, join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const owner = "🧰️framework/🔨️modules/✍️editor/📦️packages/🦀️rust";
const root = resolve(process.argv[2] ?? ".cache/b/p/m/browser/release/wasm-packages/901f7777ac37d0b41cc143fe");
const which = process.argv[3] ?? "offset";
assert(["offset","range","span","edit","vertical","reset"].includes(which));
assert(isAbsolute(root));
const packageFile = join(root,"package.json");
const manifestFile = join(root,".semio-artifact.json");
const buffers = new Map<string,Buffer>();
for (const name of ["package.json",".semio-artifact.json","framework_editor.js","framework_editor_bg.wasm"]) {
  const file=join(root,name);
  assert((await lstat(file)).isFile(),file);
  buffers.set(name,await readFile(file));
}
const pkg=JSON.parse(buffers.get("package.json")!.toString());
assert.equal(pkg.name,"@semio-tech/framework-editor-rs");
assert.equal(pkg.main,"framework_editor.js");
assert.deepEqual(pkg.semioWasmOwner,{version:1,sourceOwner:owner,mode:"release"});
const manifest=JSON.parse(buffers.get(".semio-artifact.json")!.toString());
assert.equal(manifest.owner,owner+"/Cargo.toml:wasm-package");
assert(manifest.files.includes("framework_editor.js")&&manifest.files.includes("framework_editor_bg.wasm"));
const wasm=buffers.get("framework_editor_bg.wasm")!;
const digest=createHash("sha256").update(wasm).digest("hex");
console.log(JSON.stringify({case:which,root,bytes:wasm.length,sha256:digest}));
const {initSync,EditorSession}=await import(pathToFileURL(join(root,pkg.main)).href);
initSync({module:new WebAssembly.Module(wasm)});
const editor=new EditorSession();
try {
  editor.setText("RETURN name");
  editor.selectSpanAt(9);
  assert.equal(editor.selectionText(),"name");
  const text=which==="span"?"RETURN cafés":"RETURN café";
  const firstByte=Buffer.byteLength("RETURN caf");
  const continuationByte=firstByte+1;
  editor.setText(text);
  if(which==="offset") {
    editor.selectSpanAt(continuationByte);
    assert.equal(editor.selectionText(),"café");
  } else if(which==="range") {
    editor.setSelectionRange(continuationByte,Buffer.byteLength(text));
    assert.equal(editor.selectionText(),"é");
  } else if(which==="edit") {
    editor.applyTextEditsJson(JSON.stringify([{range:{start:{line:0,character:continuationByte},end:{line:0,character:Buffer.byteLength(text)}},newText:"X"}]));
    assert.equal(editor.text(),"RETURN cafX");
  } else if(which==="vertical") {
    editor.setText("a\néx");
    editor.setSelectionRange(1,1);
    editor.moveDown(true);
    assert.equal(editor.selectionText(),"\n");
  } else if(which==="reset") {
    assert.equal(editor.selectionText(),"caf");
  } else {
    editor.setSelectableSpansJson(JSON.stringify([{start:continuationByte,end:Buffer.byteLength(text)+8,kind:"atomic"}]));
    editor.selectSpanAt(Buffer.byteLength(text));
    assert.equal(editor.selectionText(),"cafés");
  }
} finally {
  for(const [name,bytes] of buffers)assert((await readFile(join(root,name))).equals(bytes),name+" changed during the probe");
}
editor.free();
console.log("Released editor selection returned the expected UTF-8 text.");
