import {afterAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdtempSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import {testPythonV1} from "../../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
import {OFFLOAD_REASONS_V1} from "../../📐️policy/🟦️.ts";
import {bumpOffloadCountersV1,readOffloadReasonCountersV1,readOffloadUnmappedPrefixesV1,unmappedPathClassV1,unmappedPathPrefixV1,UNMAPPED_PATH_V1} from "../../📊️counters/🟦️.ts";
import vectors from "./🔣️.json" with {type:"json"};

const roots:string[]=[],fresh=():string=>{const root=mkdtempSync(join(tmpdir(),"semio-unmapped-"));roots.push(root);return root;};
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});

test("the class and the bounded path prefix of an unmapped-path decline follow the vectors and the independent oracle",()=>{
 expect(vectors.prefixComponents).toBe(UNMAPPED_PATH_V1.prefixComponents);expect(vectors.maximumPrefixes).toBe(UNMAPPED_PATH_V1.maximumPrefixes);
 for(const row of vectors.cases){expect(unmappedPathClassV1(row.detail),row.name).toBe(row.class);expect(unmappedPathPrefixV1(row.detail)??null,row.name).toBe(row.prefix);}
 const run=spawnSync(testPythonV1()??"python3",["-I",fileURLToPath(new URL("./🐍️.py",import.meta.url))],{input:JSON.stringify({prefixComponents:vectors.prefixComponents,details:vectors.cases.map(row=>row.detail)}),encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);expect(JSON.parse(run.stdout)).toEqual(vectors.cases.map(row=>[row.class,row.prefix]));
 for(const name of UNMAPPED_PATH_V1.classes)expect(OFFLOAD_REASONS_V1.includes("unmapped-path."+name),name).toBe(true);
});

test("a decline counts its class beside the reason, the paths are counted by prefix, bounded to the maximum, and the top ones read back",()=>{
 const root=fresh();
 bumpOffloadCountersV1(root,{},"unmapped-path","no --remap-path-prefix covers the module directory /Users/ueli/.l/h1/a/b: x");
 bumpOffloadCountersV1(root,{},"unmapped-path","no --remap-path-prefix covers the module directory /Users/ueli/.l/h1/c: x");
 bumpOffloadCountersV1(root,{},"unmapped-path","no --remap-path-prefix covers the working directory: x");
 bumpOffloadCountersV1(root,{},"cheap","no --remap-path-prefix covers the working directory: x");
 expect(readOffloadReasonCountersV1(root)).toEqual({"unmapped-path":3,"unmapped-path.module-dir":2,"unmapped-path.working-dir":1,cheap:1});
 expect(readOffloadUnmappedPrefixesV1(root,5)).toEqual([{prefix:"/Users/ueli/.l/h1",count:2}]);
 for(let at=0;at<UNMAPPED_PATH_V1.maximumPrefixes+10;at++)bumpOffloadCountersV1(root,{},"unmapped-path","environment x /p"+at+"/q/r/s/t");
 expect(readOffloadUnmappedPrefixesV1(root,1000).length,"never more than the bound").toBeLessThanOrEqual(UNMAPPED_PATH_V1.maximumPrefixes);
 expect(readOffloadUnmappedPrefixesV1(root,2)[0]).toEqual({prefix:"/Users/ueli/.l/h1",count:2});
});

test("a local-slot refusal counts the state of the fleet beside the reason, and only the two known states",()=>{
 const root=fresh();
 bumpOffloadCountersV1(root,{},"local-slot","fleet-idle");bumpOffloadCountersV1(root,{},"local-slot","fleet-idle");bumpOffloadCountersV1(root,{},"local-slot","fleet-busy");
 bumpOffloadCountersV1(root,{},"local-slot","anything else");bumpOffloadCountersV1(root,{},"local-slot");bumpOffloadCountersV1(root,{},"cheap","fleet-idle");
 expect(readOffloadReasonCountersV1(root)).toEqual({"local-slot":5,"local-slot.fleet-idle":2,"local-slot.fleet-busy":1,cheap:1});
 for(const name of ["local-slot.fleet-idle","local-slot.fleet-busy"])expect(OFFLOAD_REASONS_V1.includes(name),name).toBe(true);
});
