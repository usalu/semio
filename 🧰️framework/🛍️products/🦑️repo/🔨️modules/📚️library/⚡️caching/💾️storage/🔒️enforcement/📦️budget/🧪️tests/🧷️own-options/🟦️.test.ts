/** 🧷️ Law: the options the fence sets are named exactly once, the producer takes those and no other, and this test process itself carries them.
 * @see ../../🚧️fence/🧷️own-options/🟨️.mjs */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {pathToFileURL} from "node:url";
import {resolve} from "node:path";
import {FENCE_OPTIONS_V1,onlyFenceOptionsV1} from "../../🚧️fence/🧷️own-options/🟨️.mjs";

const fence=resolve(import.meta.dir,"../../🚧️fence/🟨️.mjs"),ORACLE="import json,sys,pathlib\nrows,fence=json.load(sys.stdin),sys.argv[1]\nown={'BUN_OPTIONS':'--preload='+fence,'NODE_OPTIONS':'--import='+pathlib.Path(fence).as_uri()}\nprint(json.dumps([all(row.get(name,'') in ('',own[name]) for name in own) for row in rows]))";

test("the names are the ones the fence really set in this process",()=>{
 expect(FENCE_OPTIONS_V1.NODE_OPTIONS).toBe("--import="+pathToFileURL(fence).href);
 expect(process.env["NODE_OPTIONS"]).toContain(FENCE_OPTIONS_V1.NODE_OPTIONS);
 if(FENCE_OPTIONS_V1.BUN_OPTIONS!==undefined)expect(process.env["BUN_OPTIONS"]).toContain(FENCE_OPTIONS_V1.BUN_OPTIONS);
});

test("only nothing or exactly the options of the fence pass; more, less, another file or the other variable's option does not, as the Python oracle decides it",()=>{
 const {BUN_OPTIONS:bun="--preload="+fence,NODE_OPTIONS:node}=FENCE_OPTIONS_V1,rows:Record<string,string>[]=[{}, {BUN_OPTIONS:"",NODE_OPTIONS:""},{NODE_OPTIONS:node},...FENCE_OPTIONS_V1.BUN_OPTIONS===undefined?[]:[{BUN_OPTIONS:bun},{BUN_OPTIONS:bun,NODE_OPTIONS:node}],
  {NODE_OPTIONS:node+" --conditions=foreign"},{NODE_OPTIONS:"--conditions=foreign "+node},{NODE_OPTIONS:node+" "},{NODE_OPTIONS:node.slice(0,-1)},{NODE_OPTIONS:"--import=file:///tmp/other.mjs"},{BUN_OPTIONS:"--preload=/tmp/other.mjs"},{BUN_OPTIONS:bun+" --preserve-symlinks",NODE_OPTIONS:node},{BUN_OPTIONS:node},{NODE_OPTIONS:bun},{NODE_OPTIONS:"--preserve-symlinks"}];
 const oracle=spawnSync(process.platform==="win32"?"python":"python3",["-I","-c",ORACLE,fence],{input:JSON.stringify(rows),encoding:"utf8"});
 expect(oracle.status,oracle.stderr).toBe(0);
 const got=rows.map(row=>onlyFenceOptionsV1(row));
 expect(got).toEqual(JSON.parse(oracle.stdout));expect(got.filter(Boolean)).toHaveLength(FENCE_OPTIONS_V1.BUN_OPTIONS===undefined?3:5);
});
