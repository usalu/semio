import{pathToFileURL}from"node:url";import{resolve}from"node:path";import{writeFileSync}from"node:fs";
const m=await import(pathToFileURL(resolve(import.meta.dirname,"bun-under-check.ts")).href);
writeFileSync(resolve(import.meta.dirname,"loader-aux.js"),m.sourceClosureLoaderV1(true));
