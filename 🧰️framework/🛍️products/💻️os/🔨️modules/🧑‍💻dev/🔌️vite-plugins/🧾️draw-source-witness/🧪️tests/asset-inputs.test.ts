import { expect, test } from "bun:test";
import Ajv2020 from "ajv/dist/2020";
import { mkdtemp, mkdir, writeFile, rm } from "node:fs/promises";
import { dirname, join } from "node:path";
import { build } from "vite";
import fixture from "./asset-inputs.json";
import schema from "./asset-inputs.schema.json";
import { drawSourceWitnessPluginsV2, drawSourceWitnessV2, GLTF_VITE_WITNESS_OWNER, GLTF_VITE_WITNESS_INPUTS, isDrawViteInputPath } from "../🟦️.ts";
const ticket=join(process.cwd(),".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END/🗑️generated");
const wait=()=>new Promise(resolve=>setTimeout(resolve,10));
async function sandbox() { await mkdir(ticket,{recursive:true}); const root=await mkdtemp(join(ticket,"asset-input-")); for(const [name,value] of Object.entries(fixture.files))await writeFile(join(root,name),value); return root; }

test("captures direct URL, SVG, font and CSS-only assets in a real Vite build", async()=>{
 expect(new Ajv2020({strict:true}).validate(schema,fixture)).toBe(true);
 const root=await sandbox();try{
  const witness=drawSourceWitnessPluginsV2(root,["entry.ts"],GLTF_VITE_WITNESS_OWNER);
  await build({root,configFile:false,logLevel:"silent",plugins:[witness.main as never],build:{outDir:"out",minify:false,assetsInlineLimit:0}});
  const record=await Bun.file(join(root,"out/.semio-vite-sources.json")).json();
  for(const name of fixture.assets)expect(record.inputs.some((row:{path:string})=>row.path===name)).toBe(true);
 } finally {await rm(root,{recursive:true,force:true});}
});

test("refuses an asset changed before late CSS watch collection", async()=>{
 const root=await sandbox();try{
  const witness=drawSourceWitnessV2(root,["entry.ts"],GLTF_VITE_WITNESS_OWNER);await witness.start();await wait();
  await writeFile(join(root,"background.svg"),"changed");
  await expect(witness.rememberWatchedStyles([join(root,"background.svg")])).rejects.toThrow("asset changed during compilation");
 } finally {await rm(root,{recursive:true,force:true});}
});

test("refuses an asset modified after direct observation", async()=>{
 const root=await sandbox();try{
  const witness=drawSourceWitnessV2(root,["entry.ts"],GLTF_VITE_WITNESS_OWNER);await witness.start();
  await witness.transform(fixture.files["entry.ts"],join(root,"entry.ts"));await witness.loadAsset(join(root,"icon.svg")+"?url");await wait();
  await writeFile(join(root,"icon.svg"),"changed");await mkdir(join(root,"out/assets"),{recursive:true});await writeFile(join(root,"out/assets/entry.js"),"export {};");
  await expect(witness.finish(join(root,"out"),{html:fixture.files["index.html"],entry:"index.html",startup:["assets/entry.js"]})).rejects.toThrow("asset changed during compilation");
 } finally {await rm(root,{recursive:true,force:true});}
});

test("excludes hidden, external and node_modules paths",()=>{
 for(const path of ["../escape.svg","node_modules/icon.svg",".cache/icon.svg","/outside/icon.svg"])expect(isDrawViteInputPath(path)).toBe(false);
 expect(isDrawViteInputPath("src/icon.svg")).toBe(true);
});


test("staging admits witnessed asset inputs and rejects changed bytes", async()=>{
 const root=await sandbox();try{
  const entry=GLTF_VITE_WITNESS_INPUTS[0]; const dir=dirname(join(root,entry)); await mkdir(dir,{recursive:true});
  for(const [name,value] of Object.entries(fixture.files))if(name!=="index.html")await writeFile(join(dir,name),value);
  await writeFile(join(root,entry),fixture.files["entry.ts"]);
  for(const path of GLTF_VITE_WITNESS_INPUTS.slice(1)){await mkdir(dirname(join(root,path)),{recursive:true});await writeFile(join(root,path),"export {};");}
  await writeFile(join(root,"index.html"),`<script type="module" src="/${entry}"></script>`);
  const witness=drawSourceWitnessPluginsV2(root,GLTF_VITE_WITNESS_INPUTS,GLTF_VITE_WITNESS_OWNER);
  await build({root,configFile:false,logLevel:"silent",plugins:[witness.main as never],build:{outDir:"out",minify:false,assetsInlineLimit:0}});
  const {verifyDrawViteSourcesV2}=await import(join(process.cwd(),"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌐️browser-pack/🧾️vite-source/🟦️.ts"));
  await expect(verifyDrawViteSourcesV2(root,join(root,"out"),undefined,"stdio-gltf")).resolves.toBeDefined();
  await writeFile(join(dir,"background.svg"),"changed");
  await expect(verifyDrawViteSourcesV2(root,join(root,"out"),undefined,"stdio-gltf")).rejects.toThrow();
 } finally {await rm(root,{recursive:true,force:true});}
});


test("a watched required code file is not proof of transformation", async()=>{
 const root=await sandbox();try{
  const witness=drawSourceWitnessV2(root,["entry.ts"],GLTF_VITE_WITNESS_OWNER); await witness.start();
  await witness.rememberWatchedStyles([join(root,"entry.ts")]);
  await expect(witness.finish(join(root,"out"),{html:fixture.files["index.html"],entry:"index.html",startup:["assets/entry.js"]})).rejects.toThrow("did not consume every required input");
 } finally {await rm(root,{recursive:true,force:true});}
});
