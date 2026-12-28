import{expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{dirname,join}from"node:path";
import{fileURLToPath}from"node:url";
import{publicationSpreadV1,sealedExplicitActionV1,sealedPolicyV1}from"../../🟦️.ts";
import table from"./spread.json"with{type:"json"};

const here=dirname(fileURLToPath(import.meta.url));

test("every machine waits its own time inside the window of the policy, equal to the Python oracle",()=>{
 expect(table.windowMilliseconds).toBe(sealedPolicyV1.promotion.spreadMilliseconds);
 const got=table.hosts.map(host=>publicationSpreadV1(host,table.windowMilliseconds));
 expect(got).toEqual(JSON.parse(spawnSync("python3",["-I",join(here,"🐍️.py"),here],{encoding:"utf8"}).stdout));
 expect(new Set(got).size).toBe(got.length);
 expect(Math.max(...got)).toBeLessThan(table.windowMilliseconds);
 expect(publicationSpreadV1("any",0)).toBe(0);
});

test("an unasked promotion waits the own time of the machine, an asked one and a machine without tools never",()=>{
 const now=1_000_000_000;
 for(const row of table.actions){
  const got=sealedExplicitActionV1({now,promotedAtMs:now-row.promotedAgo,checked:undefined,restarted:row.restarted===true,current:row.current===true,stage:row.stage===true,spread:row.spread,drifted:()=>true,changedAtMs:()=>now-row.changedAgo,blocked:()=>false});
  expect(got.action,row.name).toBe(row.expect as "run");
 }
});
