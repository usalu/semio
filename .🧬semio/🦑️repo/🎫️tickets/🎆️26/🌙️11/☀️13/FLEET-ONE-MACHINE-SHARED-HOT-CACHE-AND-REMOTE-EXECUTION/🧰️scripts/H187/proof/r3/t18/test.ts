/** 🗂️ Contract of the owner registry: the reclaim decision of an unowned directory equals an independent Python model, the abandoned class of today's fleet records (a ticket tree below a member directory, 17.2 GiB on g1-m04) is found and reclaimed only when idle, unheld, unleased and unattached, an owned ticket folder is never touched, and every identity check can veto.
 * @see ../🟦️.ts */
import{afterAll,expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{mkdirSync,mkdtempSync,rmSync,utimesSync,writeFileSync,existsSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{fileURLToPath}from"node:url";
import{validateJsonSchemaSubset}from"../../../../../../../../../../../../🧰️framework/🛍️products/🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import{HOST_BUDGET_OWNERS_POLICY_V1 as policy,collectHostBudgetOwnersV1,decideUnownedReclaimV1,hostBudgetOwnerCandidatesV1,hostBudgetOwnerClassOfV1,hostBudgetOwnerLinesV1,scanHostBudgetOwnersV1,type HostBudgetOwnerPortsV1}from"../m16.ts";
import schema from"../m19.json"with{type:"json"};

const DAY=86400000,NOW=Date.UTC(2026,10,28,12,0,0),oracle=fileURLToPath(new URL("file:///Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/🧰️scripts/H187/proof/r3/m17.py")),scratch:string[]=[];
afterAll(()=>{for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const python=(args:readonly string[]):string=>{const run=spawnSync("python3",["-I",oracle,...args],{encoding:"utf8",maxBuffer:2**26});expect(run.status,run.stderr).toBe(0);return run.stdout;};

test("the reclaim decision equals the Python model on 400 seeded identity facts and every reason occurs",()=>{
 const rows=JSON.parse(python(["gen","400","180"])) as(Parameters<typeof decideUnownedReclaimV1>[0]&{expected:unknown})[];
 const seen=new Set<string>();
 rows.forEach((row,index)=>{
  expect(validateJsonSchemaSubset(schema.definitions.Decision,row,schema),`row ${index}`).toEqual([]);
  const decision=decideUnownedReclaimV1(row);expect(decision,`row ${index}`).toEqual(row.expected);seen.add(decision.reason);
 });
 expect([...seen].sort()).toEqual(["attached","attached-unknown","held","holders-unknown","lease-unknown","leased","link","owned","quiet","reclaim","unmeasured","young"]);
});

const real={member:[".🧬semio","🦑️repo","🎫️tickets","🎆️26","🌙️11","☀️22","GET-PUZZLE-PLUGIN-WORKING-END-TO-END"],bytes:18503108961};
const touch=(path:string,days:number):void=>{const at=new Date(NOW-days*DAY);utimesSync(path,at,at);};
const make=(root:string,segments:readonly string[],days:number):string=>{
 const folder=join(root,...segments);mkdirSync(folder,{recursive:true});
 const file=join(folder,"output.log");writeFileSync(file,"x".repeat(100));touch(file,days);touch(folder,days);return folder;
};
const checkout=():string=>{const root=mkdtempSync(join(tmpdir(),"owners-"));scratch.push(root);return root;};
const ports=(extra:Partial<HostBudgetOwnerPortsV1>={}):HostBudgetOwnerPortsV1=>({now:()=>NOW,holders:async()=>[],leased:async()=>false,attached:async()=>false,...extra});

test("the class of a path is its pattern: a ticket folder of the checkout is owned, the same folder below a member directory (the m04 hub class of the fleet records) is not",()=>{
 const tickets=real.member.slice(0,3),ownFolder=[...real.member],memberFolder=["🌎️hub",...real.member];
 expect(hostBudgetOwnerClassOfV1(ownFolder)?.owner).toBe("ticket");
 const member=hostBudgetOwnerClassOfV1(memberFolder);expect(member?.id).toBe("member-ticket-folder");expect(member?.owner).toBeNull();
 expect(hostBudgetOwnerClassOfV1([...tickets,"🎆️26"])).toBeUndefined();
 expect(hostBudgetOwnerClassOfV1(["🌎️hub",".🧬semio","🦑️repo","🎫️tickets","🎆️26","🌙️11","☀️22","X"].map(part=>part.normalize("NFD")))?.id,"a decomposed spelling is the same name").toBe("member-ticket-folder");
 expect(policy.unownedReclaimAfterMilliseconds).toBe(7*DAY);
});

test("the scan finds the abandoned member ticket tree and reclaims it only after the idle age, never an owned ticket folder, and says why for every refusal",async()=>{
 const root=checkout();
 const hub=make(root,["🌎️hub",...real.member],10),young=make(root,["🌎️hub",".🧬semio","🦑️repo","🎫️tickets","🎆️26","🌙️11","☀️28","YOUNG"],2),own=make(root,[...real.member.slice(0,6),"OWN"],40);
 make(root,["node_modules",".🧬semio","🦑️repo","🎫️tickets","🎆️26","🌙️11","☀️01","IGNORED"],40);
 const rows=await scanHostBudgetOwnersV1(root,ports(),{});
 const byPath=Object.fromEntries(rows.map(row=>[row.path,row]));
 expect(Object.keys(byPath).sort()).toEqual([own,hub,young].map(path=>path.slice(root.length+1)).sort());
 expect(byPath[hub.slice(root.length+1)]!.decision).toEqual({action:"reclaim",reason:"reclaim"});
 expect(byPath[young.slice(root.length+1)]!.decision.reason).toBe("young");
 expect(byPath[own.slice(root.length+1)]!.decision.reason).toBe("owned");
 const lines=hostBudgetOwnerLinesV1(rows);
 expect(lines.length).toBe(4);expect(lines.join("\n")).toContain("herrenlos");expect(lines.join("\n")).toContain("unowned");expect(lines.join("\n")).not.toContain("OWN");
});

test("every identity check vetoes the reclaim and an owned folder, a link and a folder beyond the budget are never removed",async()=>{
 const vetoes:[string,Partial<HostBudgetOwnerPortsV1>][]=[
  ["held",{holders:async()=>[4242]}],["holders-unknown",{holders:async()=>null}],
  ["leased",{leased:async()=>true}],["lease-unknown",{leased:async()=>null}],
  ["attached",{attached:async()=>true}],["attached-unknown",{attached:async()=>null}],
 ];
 for(const[reason,extra]of vetoes){
  const root=checkout(),hub=make(root,["🌎️hub",...real.member],10),removed:string[]=[];
  const result=await collectHostBudgetOwnersV1(root,ports({...extra,remove:async path=>{removed.push(path);}}),{});
  expect(result.rows.find(row=>row.path===hub.slice(root.length+1))!.decision.reason,reason).toBe(reason);
  expect(removed,reason).toEqual([]);expect(existsSync(hub)).toBe(true);
 }
 const root=checkout(),hub=make(root,["🌎️hub",...real.member],10);
 const tight=await scanHostBudgetOwnersV1(root,ports(),{entryBudget:0});
 expect(tight.find(row=>row.path===hub.slice(root.length+1))!.decision.reason,"too big for the budget").toBe("unmeasured");
 const linked=await scanHostBudgetOwnersV1(root,ports({link:path=>path===hub}),{});
 expect(linked.find(row=>row.path===hub.slice(root.length+1))!.decision.reason).toBe("link");
});

test("the collector removes one idle unheld tree, judges again before the removal, reports progress, honours a dry run and the signal, and a process that arrives meanwhile keeps the folder",async()=>{
 const root=checkout(),hub=make(root,["🌎️hub",...real.member],10),second=make(root,["🌎️other",...real.member],12);
 const dry=await collectHostBudgetOwnersV1(root,ports(),{dryRun:true});
 expect(dry.removed.length).toBe(2);expect(existsSync(hub)&&existsSync(second)).toBe(true);
 let calls=0;const progress:string[]=[];
 const racing=await collectHostBudgetOwnersV1(root,ports({holders:async path=>path===hub&&++calls>1?[777]:[],progress:(done,total)=>progress.push(done+"/"+total)}),{});
 expect(racing.removed.map(path=>path.split("/")[0])).toEqual(["🌎️other"]);
 expect(existsSync(hub),"the arrival kept it").toBe(true);expect(existsSync(second)).toBe(false);
 const controller=new AbortController(),abort=checkout();make(abort,["🌎️hub",...real.member],10);controller.abort();
 await expect(collectHostBudgetOwnersV1(abort,ports({signal:controller.signal}),{})).rejects.toThrow();
 const failing=await collectHostBudgetOwnersV1(root,ports({remove:async()=>{throw Error("busy");}}),{});
 expect(failing.failed.map(row=>row.message)).toEqual(["busy"]);
 expect((await hostBudgetOwnerCandidatesV1(root)).length).toBeGreaterThanOrEqual(1);
});
