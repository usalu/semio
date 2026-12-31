/** 🏗️ Builds the combined candidate under the ticket's generated directory. */
import assert from "node:assert/strict";
import {dirname,join,resolve,sep} from "node:path";
import {pathToFileURL} from "node:url";
import {app,inspectionTransportSources} from "./ifc-depth-inspection-transport.ts";
import {apply} from "./ifc-r336-overlay.ts";
const sources=inspectionTransportSources(apply(await Bun.file(app).text())),proto=dirname(app),output=process.argv[2];assert.ok(output&&resolve(output).startsWith(resolve(import.meta.dirname,"🗑️generated")+sep));
const build=Bun.build.bind(Bun);Bun.build=options=>build({...options,plugins:[...(options.plugins??[]),{name:"depth-inspection-shadow",setup(builder){builder.onResolve({filter:/[.]ts$/},args=>{const target=resolve(args.resolveDir,args.path);return sources.has(target)?{path:target}:undefined});builder.onLoad({filter:/[.]ts$/},args=>{const contents=sources.get(resolve(args.path));return contents===undefined?undefined:{contents,loader:"ts",resolveDir:dirname(args.path)}})}}]});try{await import(pathToFileURL(join(proto,"build.ts")).href)}finally{Bun.build=build}
