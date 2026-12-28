/** 🪡️ Law behind the tool-check vectors: the sealed Node loader loads a `.tsx` file (compiled by its captured TypeScript compiler, the JSX runtime recorded as an installed import), so a reference to one is no finding; without the recorded import or the compiler identity it does not load.
 * @see ../🧫️fixtures/🔣️.json @see ../../../../../📚️library/🏗️build/📥️source/🔏️closure/🟢️node/🟨️.mjs */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdtempSync,readFileSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join,resolve} from "node:path";
import {buildSourceClosureNodeArgumentsV1} from "../../../../../📚️library/🏗️build/📥️source/🔏️closure/🟢️node/🟨️.mjs";
import {manifestOfFilesV1} from "../../../../../📚️library/🏗️build/📥️source/🔏️closure/🧪️tests/🗃️contents/🟦️.ts";
import {strictParseCompilerMarkerV1} from "../../../../../📚️library/🏗️build/📥️source/🔏️closure/🟢️node/🔬️strict-parse/🟦️.ts";
import {runtimeExecutableForV1} from "../../../../../../../../📦️packages/🟦️typescript/⚙️runtime/🏷️identity/🟦️.ts";
import compiler from "../../../../../📚️library/🏗️build/📥️source/🔏️closure/🧬️schema/🔣️.json";
import policy from "../../../../../📚️library/🏗️build/📥️source/🔏️closure/🟢️node/🔬️strict-parse/🔣️.json";

const ROOT=resolve(import.meta.dir,"../../../../../../../../..");
const RUNTIMES=["react/jsx-runtime","react/jsx-dev-runtime"];

test("the real sealed loader evaluates a .tsx module, and only with its recorded runtime import and compiler identity",()=>{
 const store=mkdtempSync(join(tmpdir(),"tool-tsx-"));
 try{
  const marker=strictParseCompilerMarkerV1(ROOT),specifier=compiler.definitions.JsxCompiler.const.specifier,node=runtimeExecutableForV1(policy.runtime as Parameters<typeof runtimeExecutableForV1>[0]);
  const react="installed:react@"+(JSON.parse(readFileSync(join(ROOT,"node_modules/react/package.json"),"utf8")) as {version:string}).version;
  const files={"tool/entry.mjs":'export async function runCapturedBuildSourceV1(){const {Host}=await import("./view.tsx");const made=Host();console.log(JSON.stringify({type:made.type,text:made.props.children}));}\n',"tool/view.tsx":"export function Host(){return <div>loaded</div>;}\n"};
  const load=(view:Readonly<Record<string,string>>)=>{
   const made=manifestOfFilesV1(store,ROOT,"tool/entry.mjs",files,path=>path.endsWith(".tsx")?view:{"./view.tsx":"tool/view.tsx"});
   const prepared=buildSourceClosureNodeArgumentsV1(JSON.parse(made.text),JSON.parse(readFileSync(join(ROOT,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️source/🔏️closure/🧬️schema/🔣️.json"),"utf8")).definitions.Policy.const,256,node);
   return spawnSync(node,[...prepared.argv].slice(prepared.argv[0]===node?1:0),{input:prepared.bootstrap,encoding:"utf8",env:{...process.env,...made.environment},timeout:40000,cwd:ROOT});
  };
  const missing=load({[specifier]:marker});
  expect(missing.status).not.toBe(0);
  const runtime=RUNTIMES.filter(name=>missing.stderr.includes(name));
  expect(runtime,missing.stderr).toHaveLength(1);
  const loaded=load({[runtime[0]!]:react,[specifier]:marker});
  expect(loaded.status,loaded.stderr).toBe(0);
  expect(JSON.parse(loaded.stdout.trim().split("\n").at(-1)!)).toEqual({type:"div",text:"loaded"});
  expect(load({[runtime[0]!]:react}).status).not.toBe(0);
 }finally{rmSync(store,{recursive:true,force:true});}
},120000);
