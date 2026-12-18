import{expect,test}from"bun:test";
import{spawn,spawnSync}from"node:child_process";
import{fileURLToPath}from"node:url";
import{readProcessStartV1}from"../../../../../../../../🔨️modules/🏃️process/🔖️identity/🟦️.ts";
import{childPinEnvironmentV1,ownedPinEnvironmentV1,parsePinOwnerV1,pinOwnerTokenV1,pinReachesChildrenV1,pinScopePolicyV1,pinScopeV1,scopedPinEnvironmentV1,type PinScopeProbeV1}from"../🟦️.ts";
import data from"./🔣️.json"with{type:"json"};

type RowV1=(typeof data.cases)[number];
const probeOf=(row:RowV1):PinScopeProbeV1=>({own:row.probe.own,parent:row.probe.parent,start:pid=>(row.probe.starts as Record<string,number|"gone"|"unknown">)[String(pid)]??"gone",ancestors:()=>row.probe.ancestors});
const environmentOf=(row:RowV1)=>({...row.environment.pin?{SEMIO_SEALED_PARTITION_PIN:"token"}:{},...row.environment.digest?{SEMIO_SEALED_PARTITION_DIGEST:"d"}:{},...row.environment.owner?{[pinScopePolicyV1.owner]:row.environment.owner}:{}});

test("a pin is honoured only by a process of the live run that owns it, for every language-agnostic vector",()=>{
 for(const row of data.cases)expect(pinScopeV1(environmentOf(row),()=>probeOf(row)),row.name).toBe(row.expected as never);
});
test("a top-level command loses every pin variable, an inheriting one keeps its environment untouched",()=>{
 const rows=new Map(data.cases.map(row=>[row.expected,row])),all=Object.fromEntries(pinScopePolicyV1.scoped.map(name=>[name,"x"])),keep={KEEP:"1"};
 const inherit=rows.get("inherit")!,dropped=scopedPinEnvironmentV1({...all,...keep,[pinScopePolicyV1.owner]:"4242:1000"},()=>probeOf(rows.get("notAncestor")!));
 expect(dropped).toEqual(keep);
 const same={...keep,[pinScopePolicyV1.owner]:inherit.environment.owner!,SEMIO_SEALED_PARTITION_PIN:"t"};
 expect(scopedPinEnvironmentV1(same,()=>probeOf(inherit))).toBe(same);
 const plain={KEEP:"1"};expect(scopedPinEnvironmentV1(plain,()=>{throw Error("never read without a pin");})).toBe(plain);
});
test("a command of unbounded run time hands no pin to the processes it starts",()=>{
 for(const row of data.reach)expect(pinReachesChildrenV1(row.argv),row.name).toBe(row.expected);
 const all=Object.fromEntries(pinScopePolicyV1.scoped.map(name=>[name,"x"]));
 expect(childPinEnvironmentV1(["repo","dashboard"],{...all,KEEP:"1"})).toEqual({KEEP:"1"});
 expect(childPinEnvironmentV1(["repo","run","a:b"],all)).toBe(all);
});
test("an owner token names process and creation time and round-trips",()=>{
 expect(pinOwnerTokenV1({pid:7,startMs:9})).toBe("7:9");expect(parsePinOwnerV1("7:9")).toEqual({pid:7,startMs:9});
 for(const bad of["","7","7:","0:9","7:0","a:b","7:9:1",undefined])expect(parsePinOwnerV1(bad as never),String(bad)).toBeUndefined();
 expect(ownedPinEnvironmentV1({KEEP:"1"},{pid:7,startMs:9})).toEqual({KEEP:"1",[pinScopePolicyV1.owner]:"7:9"});
});
test("an independent Python model of the decision agrees with every vector",()=>{
 const run=spawnSync("python3",["-I",fileURLToPath(new URL("./🐍️.py",import.meta.url))],{encoding:"utf8"});
 expect(run.stdout+run.stderr).toContain(`${data.cases.length} scope cases and ${data.reach.length} reach cases agree`);
 expect(run.status).toBe(0);
});

const probeScript=`import{pinScopeV1}from${JSON.stringify(fileURLToPath(new URL("../🟦️.ts",import.meta.url)))};process.stdout.write(pinScopeV1(process.env));`;
const scopeIn=(command:string[],environment:Record<string,string>):string=>spawnSync(command[0]!,command.slice(1),{encoding:"utf8",env:{...process.env,...environment}}).stdout.trim();
test("on the real process table a pin is inherited by a child and a grandchild of its owner, and dropped by a process of another tree, of an owner that ended and of a reused pid",async()=>{
 const bun=process.execPath,env={SEMIO_SEALED_PARTITION_PIN:"token",[pinScopePolicyV1.owner]:pinOwnerTokenV1()};
 expect(scopeIn([bun,"-e",probeScript],env),"child").toBe("inherit");
 expect(scopeIn(["sh","-c",`"$0" -e "$1"`,bun,probeScript],env),"grandchild below a shell that stays").toBe("inherit");
 const sibling=spawn("sleep",["30"],{stdio:"ignore"});
 try{
  const start=readProcessStartV1(sibling.pid!);expect(typeof start).toBe("number");
  expect(scopeIn([bun,"-e",probeScript],{...env,[pinScopePolicyV1.owner]:`${sibling.pid}:${start}`}),"owner alive in another tree").toBe("notAncestor");
  expect(scopeIn([bun,"-e",probeScript],{...env,[pinScopePolicyV1.owner]:`${sibling.pid}:${Number(start)+3_600_000}`}),"owner pid reused").toBe("ownerGone");
 }finally{sibling.kill();}
 const ended=spawn("true",[],{stdio:"ignore"}),pid=ended.pid!;await new Promise(done=>ended.once("close",done));
 expect(scopeIn([bun,"-e",probeScript],{...env,[pinScopePolicyV1.owner]:`${pid}:${Date.now()}`}),"owner ended").toBe("ownerGone");
 expect(scopeIn([bun,"-e",probeScript],{SEMIO_SEALED_PARTITION_PIN:"token"}),"ambient pin without owner").toBe("ownerAbsent");
});
