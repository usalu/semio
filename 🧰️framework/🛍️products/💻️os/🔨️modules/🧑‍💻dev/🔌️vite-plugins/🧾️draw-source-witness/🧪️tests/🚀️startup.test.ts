import {expect,test} from "bun:test";
import {mkdir,mkdtemp,readFile,rm,writeFile} from "node:fs/promises";
import {join} from "node:path";
import {JSDOM} from "jsdom";
import Ajv2020 from "ajv/dist/2020";
import fixture from "./startup-graph.json";
import schema from "./startup-graph.schema.json";
import {deriveDrawStartupV1} from "../🚀️startup/🟦️.ts";
import {DRAW_VITE_WITNESS_INPUTS,drawSourceWitnessPluginsV2} from "../🟦️.ts";

const ticket=join(process.cwd(),".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END/🗑️generated");
const chunk=(fileName:string,imports:string[]=[],css:string[]=[])=>({type:"chunk",fileName,imports,viteMetadata:{importedCss:new Set(css)}});
const asset=(fileName:string)=>({type:"asset",fileName});

test("derives only static chunks and styles from strict HTML and graph",()=>{
 const html=fixture.html,bundle=Object.fromEntries([...fixture.chunks.map(row=>[row.path,chunk(row.path,row.imports,row.css)]),...fixture.assets.map(path=>[path,asset(path)])]);
 expect(new Ajv2020().compile(schema)(fixture)).toBe(true);
 const document=new JSDOM(html).window.document;
 const roots=[...document.querySelectorAll('script[type="module"],link[rel="stylesheet"],link[rel="modulepreload"]')].map(node=>(node.getAttribute("src")??node.getAttribute("href"))!.replace(/^\//u,"")).sort();
 expect(roots).toEqual(fixture.htmlRoots);
 expect(deriveDrawStartupV1(html,bundle)).toEqual(fixture.expected);
 for(const changed of [html.replace("/assets/base.css","https://other.invalid/base.css"),html.replace("/assets/a.js","/assets/%2e%2e/a.js"),html.replace("/assets/base.css","/assets/missing.css"),html.replace("/assets/entry.js","/assets/missing.js")])expect(()=>deriveDrawStartupV1(changed,bundle)).toThrow();
 expect(()=>deriveDrawStartupV1(html,{...bundle,"assets/a.js":chunk("assets/a.js",["external-package"])})).toThrow();
});

test("real Vite witness captures static transitive chunks and CSS but excludes lazy assets",async()=>{
 await mkdir(ticket,{recursive:true});const root=await mkdtemp(join(ticket,"start-graph-"));
 try {
  const inputs=Array.from({length:DRAW_VITE_WITNESS_INPUTS.length},(_,i)=>`s${i}.ts`);
  for(const [i,name] of inputs.entries())await writeFile(join(root,name),`export const n${i}=${i};`);
  const imports=inputs.map((name,i)=>`import {n${i}} from "./${name}";`).join("\n"),values=inputs.map((_,i)=>`n${i}`).join(",");
  await writeFile(join(root,"index.html"),'<html><head></head><body><script type="module" src="/entry.ts"></script></body></html>');
  await writeFile(join(root,"entry.ts"),imports+`\nimport {a} from "./a.ts";import "./main.css";console.log(a,${values});import("./lazy.ts").then(x=>console.log(x.lazy));`);
  await writeFile(join(root,"a.ts"),'import "./nested.css"; import {b} from "./b.ts"; export const a=b+1;');
  await writeFile(join(root,"nested.css"),'aside { color: rgb(7,8,9) }');
  await writeFile(join(root,"b.ts"),'export const b=17;');
  await writeFile(join(root,"lazy.ts"),'import "./lazy.css"; export const lazy=3;');
  await writeFile(join(root,"main.css"),'body { color: rgb(1,2,3); --note: "@import literal" }');await writeFile(join(root,"lazy.css"),'body { background: rgb(4,5,6) }');
  const {build}=await import("vite"),witness=drawSourceWitnessPluginsV2(root,inputs);
  await build({root,configFile:false,logLevel:"silent",plugins:[witness.main as never],build:{outDir:"out",minify:false,rollupOptions:{output:{entryFileNames:"assets/entry.js",chunkFileNames:"assets/[name].js",assetFileNames:"assets/[name][extname]",manualChunks(id:string){if(id.endsWith("/a.ts"))return "a";if(id.endsWith("/b.ts"))return "b";if(id.endsWith("/lazy.ts"))return "lazy";}}}}});
  const manifest=JSON.parse(await readFile(join(root,"out/.semio-vite-sources.json"),"utf8"));
  expect(manifest.startup).toContain("assets/entry.js");expect(manifest.startup).toContain("assets/a.js");expect(manifest.startup).toContain("assets/b.js");expect(manifest.startup).not.toContain("assets/lazy.js");
  const css=manifest.outputs.filter((row:{path:string})=>row.path.endsWith(".css"));
  const withContent=await Promise.all(css.map(async(row:{path:string})=>({path:row.path,text:await readFile(join(root,"out",row.path),"utf8")})));
  const main=withContent.find((row:{text:string})=>row.text.includes("1,2,3")),nested=withContent.find((row:{text:string})=>row.text.includes("7,8,9")),lazy=withContent.find((row:{text:string})=>row.text.includes("4,5,6"));
  expect(main).toBeDefined();expect(main.text).toContain("@import literal");expect(nested).toBeDefined();expect(lazy).toBeDefined();expect(manifest.startup).toContain(main.path);expect(manifest.startup).toContain(nested.path);expect(manifest.startup).not.toContain(lazy.path);
  expect(manifest.startup.every((path:string)=>manifest.outputs.some((row:{path:string})=>row.path===path))).toBe(true);
  const changed=drawSourceWitnessPluginsV2(root,inputs),late={name:"alter-graph-after-html",generateBundle:{order:"post" as const,handler(_:unknown,bundle:Record<string,{type:string;imports?:string[]}>) {const entry=bundle["assets/entry.js"];if(entry?.type==="chunk")entry.imports!.push("assets/lazy.js");}}};
  await expect(build({root,configFile:false,logLevel:"silent",plugins:[changed.main as never,late as never],build:{outDir:"altered",minify:false,rollupOptions:{output:{entryFileNames:"assets/entry.js",chunkFileNames:"assets/[name].js",assetFileNames:"assets/[name][extname]",manualChunks(id:string){if(id.endsWith("/a.ts"))return "a";if(id.endsWith("/b.ts"))return "b";if(id.endsWith("/lazy.ts"))return "lazy";}}}}})).rejects.toThrow("startup graph changed");
 }finally{await rm(root,{recursive:true,force:true});}
});
