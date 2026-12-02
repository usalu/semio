/** 🏷️ Contract: `repo claim` lets an agent declare the files it is about to edit and see who edits what (language-agnostic scenarios, checked against an independent Python oracle), the claims are shared through the fleet store, and the land check names every staged path another live agent holds without ever stopping a landing.
 * @see ../🟦️.ts
 * @see ../⌨️command/🟦️.ts */
import{expect,test}from"bun:test";
import Ajv from"ajv";
import{spawnSync}from"node:child_process";
import{mkdirSync,mkdtempSync,rmSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{appendClaimEventV1,claimDirectoriesV1,type ClaimEventV1}from"../../../../../../../🔨️modules/📁️filesystem/🏷️file-claims/🟦️.ts";
import{CLAIM_COMMAND_POLICY_V1 as policy,claimAgentNameV1,claimPathFromInputV1,claimStoreV1,claimTicketV1,claimWarningLinesV1}from"../🟦️.ts";
import{runClaimCommandV1}from"../⌨️command/🟦️.ts";
import schema from"../🧬️schema/🔣️.json"with{type:"json"};
import fixture from"./🧫️fixtures/🔣️.json"with{type:"json"};

const scratch=():string=>mkdtempSync(join(tmpdir(),"claim-"));
const NOW=1000000000000;

async function run(root:string,argv:readonly string[],agent:string,at:number,environment:NodeJS.ProcessEnv={SEMIO_LANGUAGE:"en"}):Promise<{exit:number;lines:string[]}>{
 const lines:string[]=[];
 try{const exit=await runClaimCommandV1(root,argv,{environment,write:line=>lines.push(line),cwd:root,now:()=>at,agent,directories:claimDirectoriesV1({root,environment:{}})});return{exit,lines};}
 catch(error){return{exit:2,lines:[(error as Error).message]};}
}

test("the fixture satisfies the closed schema",()=>{
 const check=new Ajv({strict:false,allowUnionTypes:true}).compile({$schema:schema.$schema,definitions:schema.definitions,$ref:"#/definitions/Fixture"});
 expect(check(fixture),JSON.stringify(check.errors)).toBe(true);
});

test("every scenario ends each step with the exit code and the live claims of the fixture",async()=>{
 for(const scenario of fixture.scenarios){
  const root=scratch();
  try{
   for(const[index,step]of scenario.steps.entries()){
    const result=await run(root,step.argv,step.agent,step.at);
    expect(result.exit,`${scenario.id} #${index}: ${result.lines.join(" | ")}`).toBe(step.exit);
    const listed=JSON.parse((await run(root,["list","--json"],step.agent,step.at)).lines.join("\n")) as{claims:{path:string;agent:string}[]};
    expect(listed.claims.map(claim=>[claim.path,claim.agent]).sort(),`${scenario.id} #${index}`).toEqual(step.claims.map(claim=>[claim.path,claim.agent]).sort());
   }
  }finally{rmSync(root,{recursive:true,force:true});}
 }
});

test("the independent Python oracle reaches the same exits, claims, land warnings and agent names",()=>{
 const result=spawnSync("python3",["-I",join(import.meta.dir,"🐍️.py")],{encoding:"utf8"});
 expect(result.stderr).toBe("");expect(result.stdout).toContain(" 0 mismatches");expect(result.status).toBe(0);
});

test("a refusal names the holder, how long it holds, the ticket and the note, in the language asked",async()=>{
 const root=scratch();
 try{
  await run(root,["add","src/a.ts","--note=rewrite"],"A",NOW,{SEMIO_LANGUAGE:"en",SEMIO_TICKET_DIR:join(root,".🧬semio","🦑️repo","🎫️tickets","🎆️26","🌙️11","☀️29","TICKET-ONE")});
  const english=await run(root,["add","src/a.ts"],"B",NOW+5*60000);
  expect(english.exit).toBe(1);
  for(const part of["A","src/a.ts","5 min","🎆️26/🌙️11/☀️29/TICKET-ONE","rewrite"])expect(english.lines.join(" ")).toContain(part);
  const german=await run(root,["who","src/a.ts"],"B",NOW+5*60000,{SEMIO_LANGUAGE:"de"});
  expect(german.exit).toBe(0);expect(german.lines.join(" ")).toContain("Min.");expect(german.lines.join(" ")).toContain("rewrite");
  const nobody=await run(root,["who","other.ts"],"B",NOW,{SEMIO_LANGUAGE:"de"});
  expect(nobody.lines).toEqual(["niemand bearbeitet other.ts"]);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("a directory is claimed as a folder and an absolute path inside the checkout is made relative",async()=>{
 const root=scratch();
 try{
  mkdirSync(join(root,"pkg","deep"),{recursive:true});
  expect(claimPathFromInputV1(root,root,"pkg")).toBe("pkg/");
  expect(claimPathFromInputV1(root,root,join(root,"pkg","deep","f.ts"))).toBe("pkg/deep/f.ts");
  expect(claimPathFromInputV1(root,join(root,"pkg"),"deep/f.ts")).toBe("pkg/deep/f.ts");
  expect(claimPathFromInputV1(root,root,join(root,".."))).toBeUndefined();
  expect(claimPathFromInputV1(root,root,"/")).toBeUndefined();
  expect((await run(root,["add","pkg"],"A",NOW)).exit).toBe(0);
  expect((await run(root,["add",join(root,"pkg","deep","f.ts")],"B",NOW)).exit).toBe(1);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("every land case names exactly the staged paths another live agent holds",()=>{
 for(const row of fixture.land){
  const root=scratch(),directories=claimDirectoriesV1({root,environment:{}});
  try{
   for(const[index,claim]of row.claims.entries()){const event:ClaimEventV1={version:1,id:String(index).padStart(8,"0"),kind:"claimed",agent:claim.agent,path:claim.path,atMs:claim.atMs};expect(appendClaimEventV1(directories.write,event)).toBeDefined();}
   const lines=claimWarningLinesV1(directories,[row.lane],row.paths,"en",row.now);
   expect(lines.length,row.id).toBe(row.held.length);
   for(const[index,held]of row.held.entries())for(const part of[held.path,held.holder,held.heldPath])expect(lines[index],`${row.id}: ${part}`).toContain(part);
   for(const line of lines)expect(line.startsWith("warning: ")).toBe(true);
   expect(claimWarningLinesV1(directories,[row.lane],row.paths,"de",row.now).every(line=>line.startsWith("Warnung: "))).toBe(true);
  }finally{rmSync(root,{recursive:true,force:true});}
 }
});

test("a claims folder that does not exist is no claim and no warning",()=>{
 const root=scratch();
 try{
  const lines=claimWarningLinesV1({write:join(root,"none"),read:[join(root,"none")]},["H1"],["a.ts"],"en",NOW);
  expect(lines).toEqual([]);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("agent names derive from any session or lane id, and the vectors match the oracle",()=>{
 for(const row of fixture.agents)expect(claimAgentNameV1(row.input),row.input).toBe(row.agent);
 expect(policy.subcommands).toEqual(["add","release","list","who"]);
});

test("the ticket is the folder below the tickets root; without the variable there is none",()=>{
 expect(claimTicketV1({SEMIO_TICKET_DIR:"/x/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️29/SLUG/"})).toBe("🎆️26/🌙️11/☀️29/SLUG");
 expect(claimTicketV1({SEMIO_TICKET_DIR:"a/b/c"})).toBe("b/c");
 expect(claimTicketV1({})).toBeUndefined();
});

test("claims of every origin are shared through the fleet store named by the environment or machine.json",async()=>{
 const root=scratch(),store=scratch();
 try{
  mkdirSync(join(store,"v1","origins","m2"),{recursive:true});
  const one=await claimStoreV1(root,{SEMIO_FLEET_STORE_ROOT:store,SEMIO_FLEET_ORIGIN:"m1"});
  expect(one.write).toBe(join(store,"v1","origins","m1","claims"));
  expect((await claimStoreV1(root,{})).write).toBe(join(root,".cache","f","claims"));
  const lines:string[]=[],environment={SEMIO_LANGUAGE:"en"};
  const first=await runClaimCommandV1(root,["add","shared.ts"],{environment,write:line=>lines.push(line),cwd:root,now:()=>NOW,agent:"on-m1",directories:one});
  const two=await claimStoreV1(root,{SEMIO_FLEET_STORE_ROOT:store,SEMIO_FLEET_ORIGIN:"m2"});
  expect(two.read).toContain(join(store,"v1","origins","m1","claims"));
  const second=await runClaimCommandV1(root,["add","shared.ts"],{environment,write:line=>lines.push(line),cwd:root,now:()=>NOW+1,agent:"on-m2",directories:two});
  expect([first,second]).toEqual([0,1]);expect(lines[1]).toContain("on-m1");
 }finally{rmSync(root,{recursive:true,force:true});rmSync(store,{recursive:true,force:true});}
});

test("a store that is not mounted is skipped with the reason in both languages: the claims stay local, the command and the landing say so",async()=>{
 const root=scratch(),store=join(root,"not-mounted");
 try{
  const directories=await claimStoreV1(root,{SEMIO_FLEET_STORE_ROOT:store,SEMIO_FLEET_ORIGIN:"m1"});
  expect(directories.write).toBe(join(root,".cache","f","claims"));
  expect(directories.read).toEqual([directories.write]);
  expect(directories.skipped?.access).toBe("missing");
  expect(directories.skipped?.en).not.toBe(directories.skipped?.de);
  for(const language of["en","de"]as const){
   const lines:string[]=[];
   expect(await runClaimCommandV1(root,["list"],{environment:{SEMIO_LANGUAGE:language,SEMIO_FLEET_STORE_ROOT:store,SEMIO_FLEET_ORIGIN:"m1"},write:line=>lines.push(line),cwd:root,now:()=>NOW})).toBe(0);
   expect(lines[0]).toContain(directories.skipped![language]);
   expect(claimWarningLinesV1(directories,["H1"],["a.ts"],language,NOW)[0]).toContain(directories.skipped![language]);
  }
  const json:string[]=[];
  await runClaimCommandV1(root,["list","--json"],{environment:{SEMIO_LANGUAGE:"en",SEMIO_FLEET_STORE_ROOT:store,SEMIO_FLEET_ORIGIN:"m1"},write:line=>json.push(line),cwd:root,now:()=>NOW});
  expect(JSON.parse(json.join("\n")).skipped.access).toBe("missing");
 }finally{rmSync(root,{recursive:true,force:true});}
});
