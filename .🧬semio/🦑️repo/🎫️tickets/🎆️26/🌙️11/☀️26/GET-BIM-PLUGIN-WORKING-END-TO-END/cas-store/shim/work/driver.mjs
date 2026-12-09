import{pathToFileURL}from"node:url";import{resolve}from"node:path";
const m=await import(pathToFileURL(resolve(import.meta.dirname,process.env.LIVE_BASE?"bun-live-check.ts":"bun-under-check.ts")).href);
const AsyncFunction=Object.getPrototypeOf(async function(){}).constructor;
const variants={aux:[true],plain:[false],overlay:[true,{prefixes:["a/"],suffix:".scheduling.json"}],stdin:[true,undefined,0],warm:[true,undefined,4,{manifest:"m.json",retention:"r.ts",maximumModules:8}]};
for(const[name,args]of Object.entries(variants)){const text=m.sourceClosureLoaderV1(...args);try{new AsyncFunction(text);console.log("syntax ok",name,text.length);}catch(e){console.log("SYNTAX ERR",name,e.message);}}
