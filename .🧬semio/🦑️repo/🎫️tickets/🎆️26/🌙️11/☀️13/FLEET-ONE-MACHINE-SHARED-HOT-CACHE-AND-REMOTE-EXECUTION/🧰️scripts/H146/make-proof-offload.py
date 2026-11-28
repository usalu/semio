"""H146 (from H141): proof overlay of stage-offload inside the ticket folder, so an idle fleet worker runs the staged worker, client, command and tests through the real runner. Every relative import of a proof member points at the proof copy when the target is a member, else at the live file. Usage: python3 make-proof-offload.py <stage-tree-dir>; prints the proof test files (checkout-relative)."""
import os,re,shutil,sys
ROOT="/Users/ueli/Documents/semio"
TREE=sys.argv[1]
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"
OUT=os.path.join(ROOT,T,"🧰️scripts/H146/proof")
B="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/"
TF=B+"🔬️test-file/";CT=B+"🌐️remote-execution/🚀️offload/🔬️checkout-test/"
STAGED={TF+"🔣️.json":"tf/policy.json",TF+"🧬️schema/🔣️.json":"tf/schema.json",TF+"⌨️command/🟦️.ts":"tf/command.ts",
 CT+"🧬️schema/🔣️.json":"ct/schema.json",CT+"📐️policy/🟦️.ts":"ct/policy.ts",CT+"👷️worker/🟦️.ts":"ct/worker.ts",CT+"🔌️client/🟦️.ts":"ct/client.ts",
 CT+"🧪️tests/🟦️.ts":"ct/tests.ts",CT+"🧪️tests/🌐️scheduler/🟦️.ts":"ct/scheduler.ts"}
LIVE={CT+"🧪️tests/🔣️.json":"ct/tests.json",CT+"🧪️tests/🐍️.py":"ct/🐍️.py"}
where={**{k:os.path.join(OUT,v) for k,v in STAGED.items()},**{k:os.path.join(OUT,v) for k,v in LIVE.items()}}
shutil.rmtree(OUT,ignore_errors=True)
spec=re.compile(r'''((?:from|import)\s*\(?\s*["'])(\.{1,2}/[^"']+)(["'])''')
def rewrite(rel,dest,src):
    text=open(src,encoding="utf8").read();base=os.path.dirname(os.path.join(ROOT,rel))
    def sub(m):
        target=os.path.normpath(os.path.join(base,m.group(2)));final=where.get(os.path.relpath(target,ROOT),target)
        r=os.path.relpath(final,os.path.dirname(dest));return m.group(1)+(r if r.startswith(".") else "./"+r)+m.group(3)
    os.makedirs(os.path.dirname(dest),exist_ok=True);open(dest,"w",encoding="utf8").write(spec.sub(sub,text))
for rel,dest in where.items(): rewrite(rel,dest,os.path.join(TREE,rel) if rel in STAGED else os.path.join(ROOT,rel))
mini=os.path.join(OUT,"tf/tests.ts")
open(mini,"w",encoding="utf8").write('''import {expect,test} from "bun:test";
import {existsSync,mkdtempSync,readFileSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import Ajv from "ajv";
import {runTestFileCliV1} from "./command.ts";
import policy from "./policy.json" with {type:"json"};
import schema from "./schema.json" with {type:"json"};
import {validateTestFileDocumentV1} from "%s/🟦️.ts";
const root="%s",here="%sтests/🧫️fixtures";
'''.replace("%s/🟦️.ts",os.path.relpath(os.path.join(ROOT,TF,"🟦️.ts"),os.path.dirname(mini))).replace("%s",ROOT,1).replace("%sтests",TF+"🧪️tests"))
open(mini,"a",encoding="utf8").write('''test("the policy names the verdict channel under the staged schema",()=>{expect(policy.result.variable).toBe("SEMIO_TEST_FILE_RESULT");expect(schema.definitions.Policy.required).toContain("result");const check=new Ajv({strict:false,allowUnionTypes:true}).compile({$schema:schema.$schema,definitions:schema.definitions,$ref:"#/definitions/Policy"});expect(check(policy),JSON.stringify(check.errors?.[0])).toBe(true);});
test("the JSON verdict goes to its own channel when the environment names a file",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"semio-test-file-verdict-")),channel=join(directory,"nested","verdict.json"),lines:string[]=[],call=(file:string,environment:NodeJS.ProcessEnv)=>runTestFileCliV1(root,["--json",file],{...process.env,SEMIO_LANGUAGE:"en",...environment},line=>{lines.push(line);},{notice:()=>{}});
 try{
  expect(await call(here+"/🟢️passing/🟦️.ts",{[policy.result.variable]:channel})).toBe(0);
  expect(lines,"the verdict never travels on the standard output").toEqual([]);
  const verdict=JSON.parse(readFileSync(channel,"utf8"));
  expect(validateTestFileDocumentV1("Result",verdict)).toEqual([]);
  expect(verdict.status).toBe("passed");
  expect(existsSync(channel+".part")).toBe(false);
  expect(await call(here+"/🔴️failing/🟦️.ts",{[policy.result.variable]:channel})).toBe(1);
  expect(JSON.parse(readFileSync(channel,"utf8")).status).toBe("failed");
  expect(await call(here+"/🟢️passing/🟦️.ts",{})).toBe(0);
  expect(JSON.parse(lines.join("\\n")).status).toBe("passed");
 }finally{rmSync(directory,{recursive:true,force:true});}
});
''')
for f in ["tf/tests.ts","ct/tests.ts","ct/scheduler.ts"]: print(os.path.relpath(os.path.join(OUT,f),ROOT))
