/** 🧭️ Contract: an owner that runs long with no row names what it waits on, in English and German, and the name changes with the wait: the farm child, then the memory governor, then the process itself. Oracle: the lines of `reportParkedOwnersV1` at each point of one `stagedPrepareV1`. */
import{expect,test}from"bun:test";
import{reportParkedOwnersV1,stagedPrepareV1}from"../../🟨️.mjs";

const lineAt=(name:string)=>{const lines:string[]=[];reportParkedOwnersV1([{name,seconds:200,rows:0}],new Map(),(line:string)=>lines.push(line));return lines[0]??"";};

test("the parked line names the farm child, then the memory governor, then the process",async()=>{
 const name="@semio-tech/norm-x-rs";let atFarm="",atResume="",release=()=>{};
 const gate=new Promise<void>(resolve=>{release=resolve;});
 const away=async(work:()=>Promise<unknown>)=>{const value=await work();atResume=lineAt(name);await gate;return value;};
 const run=stagedPrepareV1(name,away,async()=>{atFarm=lineAt(name);return true;});
 await Bun.sleep(20);release();expect(await run).toBe(true);
 const atProcess=lineAt(name);
 expect(atFarm).toContain("farm child");expect(atFarm).not.toContain("memory governor to let");
 expect(atResume).toContain("memory governor");expect(atResume).toContain("Speichersteuerung");
 expect(atProcess).toContain("owner pipeline of this process");expect(atProcess).toContain("Owner-Pipeline dieses Prozesses");
 for(const line of [atFarm,atResume,atProcess]){expect(line).toContain(" / Graph: ");expect(line).toContain("0 rows");expect(line).toContain("ohne Zeile");}
});

test("a failing farm preparation still leaves the process stage",async()=>{
 const name="@semio-tech/norm-y-rs";
 await expect(stagedPrepareV1(name,async(work:()=>Promise<unknown>)=>work(),async()=>{throw new Error("boom");})).rejects.toThrow("boom");
 expect(lineAt(name)).toContain("owner pipeline of this process");
});

test("an owner with rows that stops adding rows is named parked too, once its rows stand still for the parked time",()=>{
 const lines:string[]=[],told=new Map(),say=(line:string)=>lines.push(line),name="@semio-tech/norm-z-rs";
 reportParkedOwnersV1([{name,seconds:300,rows:5220}],told,say,0);
 reportParkedOwnersV1([{name,seconds:360,rows:5220}],told,say,60_000);
 expect(lines).toEqual([]);
 reportParkedOwnersV1([{name,seconds:430,rows:5220}],told,say,130_000);
 expect(lines.length).toBe(1);expect(lines[0]).toContain("no new row of its 5220 for 130 s");expect(lines[0]).toContain("keine neue Zeile von 5220");
 reportParkedOwnersV1([{name,seconds:440,rows:5221}],told,say,140_000);
 reportParkedOwnersV1([{name,seconds:600,rows:5221}],told,say,300_000);
 expect(lines.length).toBe(2);expect(lines[1]).toContain("for 160 s");
});
