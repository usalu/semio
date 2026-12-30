import assert from "node:assert/strict";
import {dirname,join,resolve,sep} from "node:path";
import {pathToFileURL} from "node:url";
import {path as app} from "./ifc-earlier-property-app-shadow.ts";
import {updates as sources} from "./ifc-earlier-property-portable.ts";
const proto=dirname(app),output=process.argv[2];
assert.ok(output&&resolve(output).startsWith(resolve(import.meta.dirname,"🗑️generated")+sep));
const build=Bun.build.bind(Bun);
Bun.build=options=>build({...options,plugins:[...(options.plugins??[]),{name:"earlier-property-build",setup(builder){builder.onResolve({filter:/[.]ts$/},args=>{const target=resolve(args.resolveDir,args.path);return sources.has(target)?{path:target}:undefined;});builder.onLoad({filter:/[.]ts$/},args=>{const contents=sources.get(resolve(args.path));return contents===undefined?undefined:{contents,loader:"ts",resolveDir:dirname(args.path)};});}}]});
try{await import(pathToFileURL(join(proto,"build.ts")).href);}finally{Bun.build=build;}
