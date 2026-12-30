/** 📮️ Law by behaviour alone, so the same bytes are red on a text without the rule: an exit 0 without a passed row for the asked file is no pass of the fleet, and naming no test ends with an exit code of its own.
 * @see ../../../🚉️land/🛰️remote/🟦️.ts `landRemoteFleetV1` */
import {expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {readProcessTestTableV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🗂️suites/🟦️.ts";
import {readTestFilePolicyV1} from "../../🟦️.ts";
import {readLandPolicyV1} from "../../../🚉️land/🟦️.ts";
import {landFailedTestNamesV1} from "../../../🚉️land/🔬️gates/🟦️.ts";
import {landRemoteFleetV1} from "../../../🚉️land/🛰️remote/🟦️.ts";
import {runTestFileCliV1} from "../../⌨️command/🟦️.ts";

const small=():Readonly<{root:string;ports:object;done:()=>void}>=>{
 const root=mkdtempSync(join(tmpdir(),"semio-no-test-")),base=readTestFilePolicyV1();
 mkdirSync(join(root,"area/shared/🧪️tests"),{recursive:true});writeFileSync(join(root,"area/shared/🟦️.ts"),"export const shared=1;\n");writeFileSync(join(root,"area/shared/🧪️tests/🟦️.ts"),'import {test} from "bun:test";\nimport "../🟦️.ts";\ntest("x",()=>{});\n');
 const policy={...base,tables:[{id:"t",root:"area",table:"area/suites.json",owner:"t",route:"x",project:"@s/x",launchers:false}],affected:{...base.affected,scanRoots:["area"]}},tables=new Map([["t",readProcessTestTableV1({version:1,suites:[{id:"shared",budgetMs:300000,typecheck:"none",trees:["shared"]}],codeSuites:[],helpers:[]})]]);
 return {root,ports:{directory:root,run:{tables,policy},affected:{cacheDirectory:join(root,"cache")}},done:()=>rmSync(root,{recursive:true,force:true})};
};
const ASKED="lib/🧪️tests/🟦️.ts",answer=async(files:readonly object[])=>landRemoteFleetV1("/root",{},{offload:(async()=>({kind:"done",origin:"g1-m99",exitCode:0,seconds:1,stderr:"",streamed:false,result:{files}})) as never,sleep:async()=>{}},readLandPolicyV1())({gate:{kind:"tests",paths:[ASKED]},changeset:{entries:[],bytes:new Map()} as never,language:"en",notice:()=>{}});

test("exit 0 with a passed row for the asked file is a pass",async()=>{expect(await answer([{file:ASKED,status:"passed",pass:2,fail:0}])).toMatchObject({kind:"verdict",passed:true});});
test("exit 0 without any row is no pass",async()=>{const found=await answer([]);expect(found.kind==="verdict"&&found.passed).toBe(false);});
test("exit 0 with a passed row for another file is no pass",async()=>{const found=await answer([{file:"lib/🧪️tests/b.ts",status:"passed",pass:2,fail:0}]);expect(found.kind==="verdict"&&found.passed).toBe(false);});
test("a file that does not load is a red with a name",()=>{expect(landFailedTestNamesV1("\nx.test.ts:\n\n# Unhandled error between tests\n-------------------------------\nerror: Cannot find module './gone.ts'\n-------------------------------\n\n 0 pass\n 1 fail\n 1 error\n")).toHaveLength(1);});
test("a word that names no test does not end with exit 0",async()=>{const {root,ports,done}=small();try{expect(await runTestFileCliV1(root,["--affected","--json","--","file"],{SEMIO_LANGUAGE:"en"},()=>{},{...ports,notice:()=>{}})).not.toBe(0);}finally{done();}},60000);
