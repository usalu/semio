/** ✍️ Contract of the ticket output drivers: every driver that resolves its ticket output registers the process (pid and start time) as a live writer of that ticket before it writes, once per ticket, the record of a dead process is reclaimed by the next reader, and a refused ticket registers nothing.
 * @see ../🟦️.ts */
import{afterAll,expect,test}from"bun:test";
import{existsSync,mkdirSync,mkdtempSync,readdirSync,realpathSync,rmSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join}from"node:path";
import{ownProcessIdentityV1}from"../../../../../../../../../../../../🧰️framework/🔨️modules/🏃️process/🔖️identity/🟦️.ts";
import{liveTicketWritersV1,registerTicketWriterV1,ticketWriterFolderV1}from"../m136.ts";
import{releaseTicketOutputWriters,ticketOutput,type TicketOutputOperations}from"../m3.ts";

const scratch:string[]=[];afterAll(()=>{releaseTicketOutputWriters();for(const path of scratch)rmSync(path,{recursive:true,force:true});});
const checkout=():{root:string;ticket:string}=>{
 const root=realpathSync(mkdtempSync(join(tmpdir(),"ticket-output-")));scratch.push(root);
 const ticket=join(root,".🧬semio","🦑️repo","🎫️tickets","🎆️26","🌙️11","☀️28","DRIVER-RUN");mkdirSync(ticket,{recursive:true});writeFileSync(join(ticket,"🎫️ticket.json"),"{}");return{root,ticket};
};
const real=(root:string,register:TicketOutputOperations["register"]):TicketOutputOperations=>({realpath:realpathSync,exists:existsSync,makeDirectory:path=>mkdirSync(path,{recursive:true}),register});
const fake={pid:4242,startMs:1_700_000_000_000};

test("a driver registers its process as a writer before it gets its output folder, and the registry names pid, start time, purpose and time from the injected clock",()=>{
 const{root,ticket}=checkout(),seen:string[]=[];
 const output=ticketOutput(root,["--ticket",ticket],{},real(root,directory=>{seen.push(directory);expect(existsSync(join(directory,"🗑️generated"))).toBe(false);registerTicketWriterV1(root,directory,"fake driver",{identity:fake,now:()=>1234});}));
 expect(output).toBe(join(ticket,"🗑️generated","nx"));expect(seen).toEqual([ticket]);
 expect(liveTicketWritersV1(root,ticket,{dead:()=>false})).toEqual([expect.objectContaining({pid:4242,startMs:fake.startMs,purpose:"fake driver",atMs:1234,ticket:".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️28/DRIVER-RUN"})]);
});

test("the record of a process that died is reclaimed by the next reader and a reused pid with another start time is no writer",()=>{
 const{root,ticket}=checkout();registerTicketWriterV1(root,ticket,"first",{identity:fake,now:()=>1});registerTicketWriterV1(root,ticket,"second",{identity:{pid:4243,startMs:5},now:()=>2});
 const folder=ticketWriterFolderV1(root,ticket);expect(readdirSync(folder)).toHaveLength(2);
 expect(liveTicketWritersV1(root,ticket,{dead:identity=>identity.startMs!==fake.startMs}).map(row=>row.purpose)).toEqual(["first"]);expect(readdirSync(folder)).toEqual([`4242-${fake.startMs}.json`]);
 expect(liveTicketWritersV1(root,ticket,{dead:()=>true})).toEqual([]);expect(readdirSync(folder)).toEqual([]);
});

test("the default registration declares this very process once per ticket however often the output is resolved, and releasing removes it",()=>{
 const{root,ticket}=checkout(),own=ownProcessIdentityV1();
 const first=ticketOutput(root,["--ticket",ticket,"extra"],{}),again=ticketOutput(root,["--ticket",ticket],{});expect(again).toBe(first);
 expect(liveTicketWritersV1(root,ticket).map(row=>[row.pid,row.startMs])).toEqual([[own.pid,own.startMs]]);expect(readdirSync(ticketWriterFolderV1(root,ticket))).toHaveLength(1);
 releaseTicketOutputWriters();expect(liveTicketWritersV1(root,ticket)).toEqual([]);
});

test("a call without a ticket or with a folder that is no ticket registers nothing",()=>{
 const{root,ticket}=checkout(),outside=join(root,"elsewhere");mkdirSync(outside);writeFileSync(join(outside,"🎫️ticket.json"),"{}");
 expect(()=>ticketOutput(root,[],{})).toThrow("Select the active ticket");expect(()=>ticketOutput(root,["--ticket",outside],{})).toThrow("existing repository ticket");
 expect(existsSync(ticketWriterFolderV1(root,ticket))).toBe(false);expect(existsSync(ticketWriterFolderV1(root,outside))).toBe(false);
});
