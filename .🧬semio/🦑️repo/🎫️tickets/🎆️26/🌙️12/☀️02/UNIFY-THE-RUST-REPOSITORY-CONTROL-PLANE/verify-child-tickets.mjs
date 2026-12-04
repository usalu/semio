import assert from "node:assert/strict";
import {execFileSync} from "node:child_process";
import {realpathSync, mkdirSync, mkdtempSync, readFileSync, rmSync, symlinkSync, writeFileSync} from "node:fs";
import {dirname,join,resolve} from "node:path";
import Ajv2020 from "ajv/dist/2020.js";
import {Client} from "@modelcontextprotocol/sdk/client/index.js";
import {StdioClientTransport} from "@modelcontextprotocol/sdk/client/stdio.js";

const checkout=process.cwd(),target=join(import.meta.dirname,"🗑️generated"),root=realpathSync(mkdtempSync(join(target,"ct-")));
const modules=join(checkout,"🧰️framework/🛍️products/🦑️repo/🔨️modules");
const read=path=>JSON.parse(readFileSync(path,"utf8"));
const vector=read(join(modules,"🎫️tickets/🧪️tests/🧫️fixtures/child-tickets.json"));
const pageSchema=read(join(modules,"🔌️mcp/🧬️schema/🎫️ticket-page.json"));
const validate=new Ajv2020({strict:false}).compile(pageSchema);
const [native,...companions]=process.argv.slice(2).map(resolveFromCheckout);
function resolveFromCheckout(path){return resolve(checkout,path);}
const write=(file,data)=>{assert.ok(file.length<=256,file);mkdirSync(dirname(file),{recursive:true});writeFileSync(file,JSON.stringify(data));};
const env={...process.env,SEMIO_LANGUAGE:"en",SEMIO_WORKSPACE_ROOT:root,REPO_ROOT:root,SEMIO_RUN_DIRECTORY:target,SEMIO_MCP_ROOT_SCOPE:"repository"};
function command(args){
 const result=execFileSync(native,[...args,"--json"],{cwd:root,env,encoding:"utf8",stdio:["ignore","pipe","pipe"]});
 try{return JSON.parse(result);}catch{throw Error(result);}
}
try{
 write(join(root,"package.json"),{workspaces:[]});
 write(join(root,"📋️project.json"),{});
 let date;
 for(const row of vector.open){
  const flags=["--emoji=🎫️","--goal=proof","--title="+row.title,"--client=codex","--no-issue","--no-management"];
  if(row.parent)flags.push("--parent="+row.parent);
  const {ticketOpen}=command(["ticket","open",...flags]);
  assert.equal(ticketOpen.slug,row.slug);
  date??=[ticketOpen.year,ticketOpen.month,ticketOpen.day];
  assert.deepEqual([ticketOpen.year,ticketOpen.month,ticketOpen.day],date);
 }
 const [y,m,d]=date.map(value=>String(value).padStart(2,"0"));
 const day=join(root,".🧬semio","🦑️repo","🎫️tickets","🎆️"+y,"🌙️"+m,"☀️"+d);
 for(const row of vector.hidden)write(join(day,row.slug,"🎫️ticket.json"),{title:"Artifact",status:"open",parent:row.parent});
 if(process.platform!=="win32"){
  const source=join(root,"outside","🎫️ticket.json");
  write(source,{title:"Linked",status:"open",parent:"FAMILY"});
  symlinkSync(dirname(source),join(day,vector.linked[0]),"dir");
  mkdirSync(join(day,vector.linked[1]),{recursive:true});
  symlinkSync(source,join(day,vector.linked[1],"🎫️ticket.json"),"file");
 }
 const {repo}=command(["ticket","list","--year="+y,"--month="+m,"--day="+d]);
 assert.deepEqual(repo.tickets.map(row=>row.slug),vector.listed);
 const {ticket}=command(["ticket","show","--slug=DEEP-PROOF"]);
 assert.equal(ticket.slug,vector.latest);
 for(const binary of [native,...companions]){
  const mcp=new Client({name:"child-ticket-proof",version:"1"});
  const transport=new StdioClientTransport({command:binary,args:["mcp","--repo",root],cwd:root,env});
  try{
   await mcp.connect(transport);
   let cursor;
   const listed=[];
   for(let index=0;index<vector.listed.length+1;index++){
    const uri=`repo://tickets/page?year=${Number(y)+2000}&month=${Number(m)}&day=${Number(d)}&limit=1`+(cursor?"&cursor="+cursor:"");
    const result=await mcp.readResource({uri});
    const page=JSON.parse(result.contents[0].text);
    assert.ok(validate(page),JSON.stringify(validate.errors));
    for(const entry of page.items)listed.push(entry.path.split("/").slice(3).join("/"));
    cursor=page.nextCursor;
    if(!cursor)break;
   }
   assert.deepEqual(listed,vector.listed);
   console.log(binary,"opened hierarchy matches public CLI and SDK cursor pages",listed);
  }finally{await mcp.close();}
 }
 if(process.platform!=="win32"){
  rmSync(join(day,vector.linked[0]));
  rmSync(join(day,vector.linked[1],"🎫️ticket.json"));
 }
 const path=[Number(y)+2000,m,d,"FAMILY"].join("/");
 command(["ticket","change",path,"--title="+vector.retitle.title,"--no-management"]);
 const renamed=command(["ticket","show","--slug=DEEP-PROOF"]);
 assert.equal(renamed.ticket.slug,vector.retitle.grandchild);
 assert.equal(read(join(day,vector.retitle.grandchild,"🎫️ticket.json")).parent,vector.retitle.child);
 assert.equal(read(join(day,vector.retitle.child,"🎫️ticket.json")).parent,vector.retitle.slug);
 console.log("Public ticket change preserved the visible descendant chain");
}finally{rmSync(root,{recursive:true,force:true});}
