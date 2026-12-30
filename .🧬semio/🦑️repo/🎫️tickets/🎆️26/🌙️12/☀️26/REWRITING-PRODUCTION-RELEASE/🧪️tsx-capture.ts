import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {mkdir,rm} from "node:fs/promises";
import {join} from "node:path";
const {captureNxAuthorizerSourcesV1,nxAuthorizerCapturedImportsV1}=await import(join(process.cwd(),"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🟦️.ts"));
const base=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️26/REWRITING-PRODUCTION-RELEASE/🗑️generated/jsx-hh5w9",root=process.cwd();
const marker="semio:compiler/typescript",jsx="react/jsx-runtime",signal=new AbortController().signal;
const version=(await Bun.file("node_modules/typescript/package.json").json()).version;
const bytes=await Bun.file("node_modules/typescript/lib/typescript.js").arrayBuffer();
const nodeMarker="installed:typescript@"+version+"+"+createHash("sha256").update(new Uint8Array(bytes)).digest("base64url");
const reactMarker="installed:react@"+(await Bun.file("node_modules/react/package.json").json()).version;
const entry=base+"/entry.ts",source=base+"/view.tsx",plain=base+"/plain.jsx",other=base+"/other.tsx";
await mkdir(base,{recursive:true});
try {
  await Bun.write(entry,'import "./view.tsx"; import "./plain.jsx"; import "./other.tsx";');
  await Bun.write(source,'import type { JSX } from "react/jsx-runtime"; export const v = <div />;');
  await Bun.write(plain,'/** @jsxRuntime classic */\nexport const v = <span />;');
  await Bun.write(other,'/** @jsxImportSource react */\nexport const v: unknown = <span />;');
  const memo=base+"/capture.json",served:string[]=[],options={installed:true,memo:{file:memo,served:(value:string)=>served.push(value)}};
  const capture=async()=>nxAuthorizerCapturedImportsV1(root,await captureNxAuthorizerSourcesV1(root,entry,signal,options));
  for (const imports of [await capture(),await capture()]) {
    assert.equal(imports.get(entry)?.[marker],undefined);
    assert.deepEqual(imports.get(source),{[marker]:nodeMarker,[jsx]:reactMarker});
    assert.deepEqual(imports.get(plain),{[marker]:nodeMarker});
    assert.deepEqual(imports.get(other),{[marker]:nodeMarker,[jsx]:reactMarker});
  }
  assert.deepEqual(served,["capture","memo"]);
  await Bun.write(source,'/** @jsxRuntime classic */\nexport const v = <div />;');
  assert.deepEqual((await capture()).get(source),{[marker]:nodeMarker});
  assert.equal(served.at(-1),"capture");
  console.log("JSX capture records exact compiler bytes, emitted runtime targets, memo replay and changed pragma");
} finally { await rm(base,{recursive:true,force:true}); }
