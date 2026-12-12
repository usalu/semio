import {plugin} from "bun";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import {fileURLToPath} from "node:url";
import {createHash} from "node:crypto";
import assert from "node:assert/strict";
import spec from "./cas-401-overlay-spec.json" with {type:"json"};
import hashes from "./cas-401-method-hashes.json" with {type:"json"};
const rows=Object.fromEntries(Object.entries(spec).map(([p,v])=>[resolve(p),v])),fixture=fileURLToPath(new URL("./cas-401-method-fixture.json",import.meta.url));
const patch=readFileSync(new URL("./cas-401-method-stage.patch",import.meta.url),"utf8"),testMarker="--- a/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧪️tests/cas-recovery.test.ts\n",testDiff=patch.split(testMarker)[1]?.split("--- /dev/null\n")[0];assert.ok(testDiff);
const addition=testDiff.split("\n").filter(line=>line.startsWith("+")&&!line.startsWith("+++")).map(line=>line.slice(1)).join("\n");
plugin({name:"diagnostic-regression-overlay",setup(build){
 build.onResolve({filter:/content-http-method\.json$/},()=>({path:fixture}));
 build.onLoad({filter:/\/(?:🗄️content\/🟦️\.ts|🛰️remote-operation\/🔌️client\/🟦️\.ts|🛰️remote-operation\/🧬️schema\/🔣️\.json|🛰️remote-operation\/🧪️tests\/cas-recovery\.test\.ts)$/},args=>{
  const row=rows[args.path],all=hashes[args.path.replace(process.cwd()+"/","")],source=readFileSync(args.path,"utf8");assert.ok(all);assert.equal(createHash("sha256").update(source).digest("hex"),all.pre);
  let edited=source;if(row){for(const [before,after] of row.replacements){assert.equal(edited.split(before).length,2);edited=edited.replace(before,after);}}else edited+=addition+"\n";
  assert.equal(createHash("sha256").update(edited).digest("hex"),all.post);
  return args.path.endsWith(".json")?{contents:"export default "+edited,loader:"js"}:{contents:edited,loader:"ts"};
 });
}});
