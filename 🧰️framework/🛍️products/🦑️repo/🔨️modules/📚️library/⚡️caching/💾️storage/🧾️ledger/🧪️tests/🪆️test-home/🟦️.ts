/** 🪆️ Contract: no test process reaches the `~` of the machine through the cache ledger: the `host` root of the real ledger lies in a made-up home below the folder of the test process, is refused without one, and every other process resolves `~/.l` as before. It only resolves paths. A Python model decides the resolution cases.
 * @see ./🔣️.json, ../../🟦️.ts */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {cacheHomeDirectoryV1} from "../../🟦️.ts";
import {testPythonV1} from "../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import fixtures from "./🔣️.json" with {type:"json"};

const python=testPythonV1()??"python3";
const model=`
import json,sys
row=json.load(sys.stdin)
if row["artifact"] is None and row["nodeEnv"]!="test": print(json.dumps(row["home"]))
elif not row["artifact"]: print(json.dumps("refused"))
else: print(json.dumps("own" if row["home"]=="own" else "made-up"))
`;
const scratch=():string=>{const base=process.env.SEMIO_TEST_ARTIFACT_DIR||tmpdir();mkdirSync(base,{recursive:true});return realpathSync(mkdtempSync(join(base,"test-home-")));};

for(const row of fixtures.cases)test(row.id,()=>{
 const answer=spawnSync(python,["-I","-c",model],{input:JSON.stringify(row),encoding:"utf8",timeout:20000});expect(answer.status,answer.stderr).toBe(0);expect(JSON.parse(answer.stdout)).toBe(row.expected);
 const own=join("/","semio-own"),machine=join("/","semio-machine"),homes={machine,own:join(own,"a","home")};
 const environment={...row.artifact===null?{}:{SEMIO_TEST_ARTIFACT_DIR:row.artifact?own:""},...row.nodeEnv===null?{}:{NODE_ENV:row.nodeEnv}},resolved=()=>cacheHomeDirectoryV1(environment,homes[row.home as keyof typeof homes]);
 if(row.expected==="refused")expect(resolved).toThrow(/SEMIO_TEST_ARTIFACT_DIR.* \/ .*SEMIO_TEST_ARTIFACT_DIR/u);
 else expect(resolved()).toBe(row.expected==="made-up"?join(own,"home"):homes[row.expected as keyof typeof homes]);
});

const ledger=join(import.meta.dir,"..","..","🟦️.ts");
const program=`
import {homedir} from "node:os";
import {cacheLedgerV1,cacheRootDirectoryV1} from ${JSON.stringify(ledger)};
console.log(JSON.stringify({home:homedir(),host:cacheRootDirectoryV1(process.argv[2],cacheLedgerV1(),"host")}));
`;
/** 🔎️ Resolves the `host` root of the real ledger in a child process with exactly this environment: it only computes paths and touches nothing below them. */
function child(environment:(own:string)=>Record<string,string>){
 const root=scratch(),own=join(root,"own"),script=join(root,"resolve.ts");mkdirSync(own);writeFileSync(script,program);
 const run=spawnSync(process.execPath,[script,join(root,"workspace")],{encoding:"utf8",timeout:90000,env:{PATH:process.env.PATH!,HOME:join(root,"machine"),...environment(own)}});
 return{root,own,run};
}

test("the real ledger resolves its host root inside the folder of a test process",()=>{
 const found=child(own=>({NODE_ENV:"test",SEMIO_TEST_ARTIFACT_DIR:own}));
 try{expect(found.run.status,found.run.stderr).toBe(0);expect(JSON.parse(found.run.stdout).host).toBe(join(found.own,"home",".l"));}
 finally{rmSync(found.root,{recursive:true,force:true});}
},120_000);

test("a test process without a folder of its own gets no host root at all",()=>{
 const found=child(()=>({NODE_ENV:"test"}));
 try{expect(found.run.status).not.toBe(0);expect(found.run.stdout).toBe("");expect(found.run.stderr).toContain("SEMIO_TEST_ARTIFACT_DIR");}
 finally{rmSync(found.root,{recursive:true,force:true});}
},120_000);

test("outside tests the host root is the snapshot folder of the home, unchanged",()=>{
 const found=child(()=>({}));
 try{expect(found.run.status,found.run.stderr).toBe(0);const seen=JSON.parse(found.run.stdout) as {home:string;host:string};expect(seen.host).toBe(join(seen.home,".l"));}
 finally{rmSync(found.root,{recursive:true,force:true});}
},120_000);
