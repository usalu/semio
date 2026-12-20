import {test} from "bun:test";
import {readdirSync,readFileSync,lstatSync,readlinkSync,statSync,existsSync} from "node:fs";
import {join} from "node:path";
test("store probe round 7",()=>{
 const root=join(process.cwd(),".cache","b","d","m"),out:string[]=[],j=join(root,"j");
 const say=(line:string)=>out.push(line);
 let names:string[]=[];try{names=readdirSync(j);}catch(e){say("no j: "+e);}
 for(const name of names.sort()){
  const dir=join(j,name);let info="";
  try{const d=JSON.parse(readFileSync(join(dir,"bindings.json"),"utf8"));info=d.scope+" refs="+JSON.stringify(d.ownerReferences.map((r:any)=>[r.scope,r.generation.slice(0,20)]))+" members="+d.members.length;}catch(e){info="no ready receipt; entries="+(()=>{try{return readdirSync(dir).join(",")}catch{return"?"}})();}
  say(name+" "+info);
  const link=join(dir,"node_modules","@semio-tech","print");
  try{const f=lstatSync(link);say("  print link "+(f.isSymbolicLink()?"-> "+readlinkSync(link)+" stat="+existsSync(link):"kind other"));}catch(e){say("  print link absent");}
  try{say("  node_modules entries "+readdirSync(join(dir,"node_modules")).length+" @semio-tech entries "+readdirSync(join(dir,"node_modules","@semio-tech")).length);}catch(e){say("  node_modules unreadable");}
 }
 try{say("pointer: "+readdirSync(join(root,"pointer")).join(","));}catch{}
 try{say("generation: "+readdirSync(join(root,"generation")).filter(n=>!n.includes(".frontier")).join("\n   "));}catch{}
 for(const n of ["♻️mit-bestand","."]){try{say(n+"/node_modules -> "+readlinkSync(join(process.cwd(),n,"node_modules")));}catch{say(n+" node_modules not a link");}}
 console.log("PROBE\n"+out.join("\n"));
});
