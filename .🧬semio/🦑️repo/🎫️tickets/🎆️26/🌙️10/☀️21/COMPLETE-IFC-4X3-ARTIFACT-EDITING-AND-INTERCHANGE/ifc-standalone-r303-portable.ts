/** 🧪 Builds or strictly checks the composed IFC source before installing it. */
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFileSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { dirname, join, relative, resolve, sep } from "node:path";
import { pathToFileURL } from "node:url";
import { fixedStationUpdates } from "./ifc-fixed-station-overlay.ts";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";
export const app=join(root,"🧪️prototype/app.ts"),html=join(root,"🧪️prototype/index.html"),build=join(root,"🧪️prototype/build.ts");
export const updates=fixedStationUpdates();
export const hash=(s:string|Buffer)=>createHash("sha256").update(s).digest("hex");
export const scope="ifc-standalone-fixed-reference-station";
export const plan=[...updates].map(([file,result])=>({file:relative(process.cwd(),file).replaceAll(String.fromCharCode(92),"/"),before:hash(readFileSync(file)),after:hash(result),bytes:Buffer.byteLength(result)}));
if (import.meta.main) {
  const argument = process.argv[2] ?? "";
  const scratch = resolve(import.meta.dirname,"🗑️generated");
  const prototype = dirname(app);
  if (argument === "--plan") {
    const receipt = JSON.stringify({version:1,scope,files:plan},null,2)+"\n";
    writeFileSync(join(scratch,"ifc-standalone-r303-plan.json"),receipt);
    console.log(JSON.stringify({scope,files:plan.length,plan:hash(receipt)}));
  } else if (argument === "--typecheck") {
    const ts: typeof import("typescript") = createRequire(import.meta.url)("typescript");
    const options = {target:ts.ScriptTarget.ES2024,module:ts.ModuleKind.ESNext,moduleResolution:ts.ModuleResolutionKind.Bundler,
      allowImportingTsExtensions:true,strict:true,skipLibCheck:true,noEmit:true};
    const host = ts.createCompilerHost(options);
    const load = host.getSourceFile.bind(host), exists = host.fileExists.bind(host), read = host.readFile.bind(host);
    host.fileExists = name => updates.has(resolve(name)) || exists(name);
    host.readFile = name => updates.get(resolve(name)) ?? read(name);
    host.getSourceFile = (name,lang,onError,fresh) => {
      const source = updates.get(resolve(name));
      return source === undefined ? load(name,lang,onError,fresh) : ts.createSourceFile(name,source,lang,true);
    };
    const entrypoints = [app,join(prototype,"edition-worker.ts"),...updates.keys()].filter(file=>file.endsWith(".ts"));
    const failures = ts.getPreEmitDiagnostics(ts.createProgram([...new Set(entrypoints)],options,host));
    assert.equal(failures.length,0,ts.formatDiagnosticsWithColorAndContext(failures,{
      getCurrentDirectory:process.cwd,getCanonicalFileName:path=>path,getNewLine:()=>"\n",
    }));
    console.log(JSON.stringify({strict:true,files:plan.length}));
  } else {
    assert.ok(resolve(argument).startsWith(scratch+sep) && join(resolve(argument),"edition-worker.js").length<=256);
    const original = Bun.build.bind(Bun);
    Bun.build = options => original({...options,plugins:[...(options.plugins??[]),{
      name:"ifc-worker-preview-composed",
      setup(builder) {
        builder.onResolve({filter:/[.]ts$/u},({path,resolveDir})=>{
          const target=resolve(resolveDir,path);
          if(updates.has(target))return {path:target};
        });
        builder.onLoad({filter:/[.]ts$/u},({path})=>{
          const contents=updates.get(resolve(path));
          if(contents!==undefined) return {contents,loader:"ts",resolveDir:dirname(path)};
        });
      },
    }]});
    const old = '  readFile(join(root, "index.html"), "utf8"),\n  readFile(join(root, "app.ts"), "utf8"),';
    const buildSource = (updates.get(build)??readFileSync(build,"utf8"));
    assert.equal(buildSource.split(old).length,2);
    const rendered = buildSource.replace(old,()=>[html,app].map(file=>`  Promise.resolve(${JSON.stringify(updates.get(file)??readFileSync(file,"utf8"))}),`).join("\n"));
    Bun.plugin({name:"ifc-worker-preview-build-inputs",setup(builder){
      builder.onLoad({filter:/build[.]ts$/u},({path})=>path===build?{contents:rendered,loader:"ts",resolveDir:prototype}:undefined);
    }});
    try { await import(pathToFileURL(build).href); }
    finally { Bun.build=original; }
  }
}
