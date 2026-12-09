import {expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {READY_STAGES_V1,readyBinaryStaleV1,readyDecideV1,readyInstalledGenerationV1} from "../../🟦️.ts";

const one="a".repeat(64),two="b".repeat(64);

/** 🧬️ The plan declares one stage that installs the binary and it runs before every stage that runs generators or builds. */
test("the stage that installs the binary is declared once and precedes the workspace stage",()=>{
 const names=READY_STAGES_V1.map(stage=>stage.name),binary=READY_STAGES_V1.filter(stage=>stage.installsBinary===true);
 expect(binary.map(stage=>stage.name)).toEqual(["repo-mcp"]);
 expect(names.indexOf("repo-mcp")).toBeLessThan(names.indexOf("workspace"));
 expect(names.indexOf("repo-mcp")).toBeLessThan(names.indexOf("tools"));
});

test("a stage done for another generation than the installed one is stale, an unknown installation is not judged",()=>{
 expect(readyBinaryStaleV1({recorded:{generation:one},installed:one})).toBe(false);
 expect(readyBinaryStaleV1({recorded:{generation:one},installed:two})).toBe(true);
 expect(readyBinaryStaleV1({recorded:{},installed:two})).toBe(true);
 expect(readyBinaryStaleV1({recorded:undefined,installed:two})).toBe(false);
 expect(readyBinaryStaleV1({recorded:{generation:one},installed:undefined})).toBe(false);
});

test("the installed generation is read from the pointer of the installation and nothing else counts",()=>{
 const home=mkdtempSync(join(tmpdir(),"ready-generation-"));
 try{
  expect(readyInstalledGenerationV1(home,{},"linux")).toBeUndefined();
  const root=join(home,".local","share","semio","repo");
  mkdirSync(root,{recursive:true});
  writeFileSync(join(root,"current.json"),JSON.stringify({version:1,generation:one,source:"x",mode:"prototype"}));
  expect(readyInstalledGenerationV1(home,{},"linux")).toBe(one);
  writeFileSync(join(root,"current.json"),JSON.stringify({generation:"nope"}));
  expect(readyInstalledGenerationV1(home,{},"linux")).toBeUndefined();
 }finally{rmSync(home,{recursive:true,force:true});}
});

test("with the install stage dropped the next run starts at it, before the generator stage",()=>{
 const stages=READY_STAGES_V1.map(stage=>({name:stage.name,digest:`d-${stage.name}`})),done=Object.fromEntries(stages.map(stage=>[stage.name,stage.digest]));
 delete done["repo-mcp"];
 const decision=readyDecideV1({server:false,digest:"x",stages,done,marker:true,repo:true,human:false,lease:"free",inflight:null,memoryOk:true,failure:null,now:1});
 expect(decision.action).toBe("run");
 expect(stages[decision.stageIndex]!.name).toBe("repo-mcp");
});
