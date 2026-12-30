/** ⚖️ Oracle of the native tickets and schedule section: the TypeScript route answers the shared inputs; `SEMIO_WRITE_VECTORS=1` pins the answers. */
import {expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,readFileSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join,relative} from "node:path";
import cases from "./🔣️.json" with {type:"json"};
import {healthFormatV1,healthSectionV1} from "../../🟦️.ts";
import {healthDetailsOfCargoV1,healthTicketDigestV1,healthTicketFactsV1,healthTicketFindV1,healthTicketKeyV1,healthTicketPlanV1,healthTicketSyncV1} from "../../🎫️tickets/🟦️.ts";

const TICKETS=[".🧬semio","🦑️repo","🎫️tickets","🎆️26","🌙️12","☀️22"];
async function answers(){
 const root=realpathSync(mkdtempSync(join(tmpdir(),"tickets-")));
 const put=(file:string,text:string)=>{mkdirSync(dirname(file),{recursive:true});writeFileSync(file,text);};
 try{
  for(const ticket of cases.tickets)put(join(root,...TICKETS,ticket.slug,"🎫️ticket.json"),JSON.stringify({status:ticket.status}));
  const output=cases.cargo.map(row=>JSON.stringify(row)).join("\n")+"\nplain line\n{broken";
  const details=healthDetailsOfCargoV1(output,[cases.root]);
  const errors=new Map([...details].map(([crate,rows])=>[crate,rows[0]!.error]));
  const facts=healthTicketFactsV1({job:cases.job as never,state:"done",errors,built:new Set(cases.built),details,blame:crate=>crate==="a"?cases.blame as never:undefined});
  const actions=healthTicketPlanV1(facts,slug=>healthTicketFindV1(root,slug));
  const calls:string[][]=[];
  const run=async(argv:readonly string[])=>{calls.push([...argv]);if(argv[1]==="open")put(join(root,...TICKETS,"REPAIR-A-TEST-BUILD","🎫️ticket.json"),'{"status":"open"}');return argv[1]==="reopen"?{code:2,stdout:"",stderr:"one\ntwo\nthree\n"}:{code:0,stdout:"",stderr:""};};
  const sync=()=>healthTicketSyncV1({root,actions,revision:{id:cases.look.revision} as never,origin:cases.look.origin,command:cases.look.command},{run,now:()=>cases.look.now});
  const results=await sync();
  const read=(slug:string,file:string)=>{try{return readFileSync(join(root,...TICKETS,slug,file),"utf8");}catch{return null;}};
  const marker=(slug:string)=>{const text=read(slug,"compile-health.json");return text===null?null:JSON.parse(text);};
  const section=healthSectionV1(cases.records as never,cases.now);
  return JSON.parse(JSON.stringify({
   keys:cases.keys.map(([crate,family])=>healthTicketKeyV1(crate!,family!,"Cargo.toml")),
   details:[...details].map(([crate,rows])=>[crate,rows]),
   actions:actions.map(action=>[action.kind,action.fact.key.slug]),
   digest:healthTicketDigestV1(details.get("a")!),
   results:results.map(row=>[row.kind,row.slug,row.id??null,row.failed??null]),
   calls,report:read("REPAIR-A-TEST-BUILD","first-errors.md"),
   markers:["REPAIR-A-TEST-BUILD","REPAIR-FINE-TEST-BUILD"].map(marker),
   section,lines:{en:healthFormatV1(section,"en"),de:healthFormatV1(section,"de"),short:healthFormatV1(section,"en",1),none:healthFormatV1(undefined,"de")},
  }));
 }finally{rmSync(root,{recursive:true,force:true});}
}

test("the pinned answers are the TypeScript answers",async()=>{
 const file=join(import.meta.dir,"📌️answers.json"),found=await answers();
 if(process.env["SEMIO_WRITE_VECTORS"]==="1")writeFileSync(file,JSON.stringify(found,null,1)+"\n");
 expect(found).toEqual(JSON.parse(readFileSync(file,"utf8")));
});
