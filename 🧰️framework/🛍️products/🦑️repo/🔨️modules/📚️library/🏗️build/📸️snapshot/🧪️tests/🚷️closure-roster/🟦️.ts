/** 🚷️ Contract: the snapshot closure leaves out exactly the names the build graph's never-input roster declares (ignored output a peer, a test or a tool fills while a command reads) besides its own excluded segments, whether it is listed from the tree or named by a journal event, and still holds every root a tool imports, `.storybook` included. An independent Python walker over the same roster answers the same tree.
 * @see ../../../🕸️graph/🧭️roster/🧬️schema/🔣️.json */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import {NEVER_INPUT_V1} from "../../../🕸️graph/🧭️roster/🟨️.mjs";
import {snapshotInClosureV1} from "../../⏩️advance/🟦️.ts";
import {snapshotEnumerateV1} from "../../🟦️.ts";

const put=(root:string,file:string)=>{mkdirSync(dirname(join(root,file)),{recursive:true});writeFileSync(join(root,file),"x");};
const tree=[".storybook/📖️stories/a.ts","🧰️framework/src/a.ts","🧰️framework/local/b.ts","🧰️framework/old/b.ts","🧰️framework/reports/b.ts","🧰️framework/generated/b.ts","🧰️framework/target-x/b.rs","🧰️framework/.tmp-1/b.ts","🧰️framework/src/run.log.1","🧰️framework/local-first/c.ts","🧰️framework/retarget/c.ts","🧰️framework/node_modules/p/i.js","package.json"];
const walker=`import json,os,sys
n=json.load(open(sys.argv[2]))["$defs"]["NeverInput"]["const"];ex=set(["node_modules","target",".cache",".git","🗑️generated","🤖️generated"])
def dead(name,d):
    if name in ex:return True
    if d:return name in n["directoryNames"] or any(name.startswith(p) for p in n["directoryPrefixes"])
    return any(i in name for i in n["fileInfixes"])
out=[]
for base,dirs,files in os.walk(sys.argv[1]):
    dirs[:]=[d for d in dirs if not dead(d,True)]
    for f in files:
        if not dead(f,False):out.append(os.path.relpath(os.path.join(base,f),sys.argv[1]))
print(json.dumps(sorted(out),ensure_ascii=False))`;

test("the closure listing and the journal rule drop the roster names, keep the roots and agree with an independent walker",()=>{
 const root=mkdtempSync(join(tmpdir(),"semio-roster-"));
 try{
  for(const file of tree)put(root,file);
  const rule={...(JSON.parse(JSON.stringify({roots:["🧰️framework",".storybook"],rustRoots:["✏️s"],rootInputs:[".cargo/config",".cargo/config.toml"],excludedSegments:["node_modules","target",".cache",".git","🗑️generated","🤖️generated"]})))};
  const listed=[...snapshotEnumerateV1(root,[],{...rule,rootFiles:"*"} as never).keys()].sort();
  expect(listed).toEqual(["package.json",".storybook/📖️stories/a.ts","🧰️framework/local-first/c.ts","🧰️framework/retarget/c.ts","🧰️framework/src/a.ts"].sort());
  for(const file of tree)expect(snapshotInClosureV1(file,[],rule as never),file).toBe(listed.includes(file));
  const schema=join(dirname(fileURLToPath(import.meta.url)),"../../../🕸️graph/🧭️roster/🧬️schema/🔣️.json");
  const oracle=spawnSync("python3",["-I","-c",walker,root,schema],{encoding:"utf8"});
  const keep=(JSON.parse(oracle.stdout) as string[]).filter(path=>path===".storybook/📖️stories/a.ts"||path==="package.json"||path.startsWith("🧰️framework/")).sort();
  expect(keep).toEqual(listed);
  expect(NEVER_INPUT_V1.directoryNames).toContain("local");
 }finally{rmSync(root,{recursive:true,force:true});}
});
