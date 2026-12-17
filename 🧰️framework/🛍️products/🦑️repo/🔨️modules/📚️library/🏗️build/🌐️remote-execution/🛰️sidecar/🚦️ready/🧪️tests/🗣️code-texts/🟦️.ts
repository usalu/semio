/** 🗣️ Every readiness code has a refusal text in every declared language, so recording a failure can never crash the readiness loop; the code list is read from the source by an independent Python parser. */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {fileURLToPath} from "node:url";

test("every ReadyCodeV1 has an English and a German text (independent Python check)",()=>{
 const path=(name:string)=>fileURLToPath(new URL(name,import.meta.url));
 const program="import json,re,sys\nsrc=open(sys.argv[1],encoding='utf-8').read()\ncodes=sorted(set(re.findall(r'\"([a-z-]+)\"',re.search(r'export type ReadyCodeV1=([^;]+);',src).group(1))))\ntexts=json.load(open(sys.argv[2],encoding='utf-8'))['definitions']['Texts']['const']\nprint(json.dumps({'codes':len(codes),'missing':{l:[c for c in codes if c not in t] for l,t in texts.items()}}))";
 const run=spawnSync("python3",["-I","-c",program,path("../../🟦️.ts"),path("../../🧬️schema/🔣️.json")],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);
 const result=JSON.parse(run.stdout) as {codes:number;missing:Record<string,string[]>};
 expect(result.codes).toBeGreaterThan(10);expect(Object.keys(result.missing).sort()).toEqual(["de","en"]);
 expect(result.missing).toEqual({en:[],de:[]});
});

test("every ReadyCodeV1 is an allowed refusal code of the readiness record schema",()=>{
 const path=(name:string)=>fileURLToPath(new URL(name,import.meta.url));
 const program="import json,re,sys\nsrc=open(sys.argv[1],encoding='utf-8').read()\ncodes=set(re.findall(r'\"([a-z-]+)\"',re.search(r'export type ReadyCodeV1=([^;]+);',src).group(1)))\nallowed=set(json.load(open(sys.argv[2],encoding='utf-8'))['definitions']['Refusal']['properties']['code']['enum'])\nprint(json.dumps(sorted(codes-allowed)))";
 const run=spawnSync("python3",["-I","-c",program,path("../../🟦️.ts"),path("../../🧬️schema/🔣️.json")],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);expect(JSON.parse(run.stdout)).toEqual([]);
});
