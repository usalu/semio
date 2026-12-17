import {test} from "bun:test";
import {join,dirname,relative} from "node:path";
import {readFileSync,writeFileSync,readdirSync,existsSync,mkdirSync,rmdirSync} from "node:fs";

/** 🧾️ Registers the crates a boundary split created, idempotently and from the manifests: every `Cargo.lock` holding the original gets the new packages and the re-derived dependency lists, `📋️build-owners.json` and the profile constraints get the new rows, line inserts add workspace members and dependencies. Plans are `boundary-split-plans/*.json`; run with `repo test-file`. */
const root=process.env.SEMIO_ROOT??"/Users/ueli/Documents/semio",ticket=join(root,".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️10/GET-NORM-PLUGIN-WORKING-END-TO-END"),plans=join(ticket,"boundary-split-plans"),mutex=join(ticket,"🗑️generated/boundary-audit/register.lock");
type Created={name:string;dir:string};
type Plan={original:string;originalDir:string;created:Created[];consumers?:{package:string;add?:string[];remove?:string[]}[];inserts?:{file:string;anchor:string;lines:string[]}[];constraints?:boolean};
const toml=(path:string):any=>(Bun as any).TOML.parse(readFileSync(path,"utf8"));
const workspaceDependencies=(dir:string,manifest:any):any=>{
 const declared=manifest.package?.workspace;
 for(let at=declared?join(root,dir,declared):join(root,dir,".."),n=0;n<16;n++,at=join(at,"..")){
  const file=join(at,"Cargo.toml");
  if(existsSync(file)){const parsed=toml(file);if(parsed.workspace)return parsed.workspace.dependencies??{};}
 }
 return {};
};
const names=(dir:string,manifest:any,member:boolean):string[]=>{
 const out=new Set<string>(),shared=workspaceDependencies(dir,manifest),take=(table:any)=>{for(const [key,spec] of Object.entries<any>(table??{})){const renamed=typeof spec==="object"&&typeof spec.package==="string"?spec.package:typeof spec==="object"&&spec.workspace&&typeof shared[key]==="object"&&typeof shared[key].package==="string"?shared[key].package:key;out.add(renamed);}};
 for(const section of member?["dependencies","dev-dependencies","build-dependencies"]:["dependencies","build-dependencies"])take(manifest[section]);
 for(const target of Object.values<any>(manifest.target??{}))for(const section of member?["dependencies","dev-dependencies","build-dependencies"]:["dependencies","build-dependencies"])take(target[section]);
 return [...out];
};
const header=/^\[\[package\]\]\n/m;
const parse=(text:string)=>{const chunks=text.split(/(?=^\[\[package\]\]\n)/m);return {head:header.test(chunks[0]??"")?"":chunks.shift()!,blocks:chunks};};
const nameOf=(block:string)=>/^name = "([^"]+)"/m.exec(block)![1]!;
const depsOf=(block:string):string[]=>{const m=/^dependencies = \[\n([\s\S]*?)^\]\n/m.exec(block);return m?m[1]!.split("\n").map(l=>l.trim()).filter(Boolean).map(l=>l.replace(/^"|",?$/g,"")):[];};
const render=(name:string,version:string,deps:string[])=>`[[package]]\nname = "${name}"\nversion = "${version}"\n`+(deps.length?`dependencies = [\n${[...new Set(deps)].sort().map(d=>` "${d}",\n`).join("")}]\n`:"")+"\n";
const withDeps=(block:string,deps:string[])=>{const body=block.replace(/\n+$/,"\n"),stripped=body.replace(/^dependencies = \[\n[\s\S]*?^\]\n/m,"");return stripped.replace(/\n$/,"\n")+(deps.length?`dependencies = [\n${[...new Set(deps)].sort().map(d=>` "${d}",\n`).join("")}]\n`:"")+"\n";};
const lines=(deps:string[],pool:string[],lockNames:Map<string,number>,created:Set<string>,warn:(s:string)=>void):string[]=>{
 const out:string[]=[];
 for(const d of deps){
  const hit=pool.filter(l=>l.split(" ")[0]===d);
  if(hit.length)out.push(...hit);
  else if(created.has(d)||lockNames.get(d)===1)out.push(d);
  else warn(`dependency ${d} unresolved`);
 }
 return out;
};
test("register boundary splits",async()=>{
 for(;;){try{mkdirSync(mutex);break;}catch{await Bun.sleep(200);}}
 try{
  const listed=Bun.spawnSync(["git","ls-files","-z","-co","--exclude-standard","--","*Cargo.lock"],{cwd:root}).stdout.toString().split("\0").filter(p=>p.endsWith("Cargo.lock")&&!p.includes("🎫️tickets"));
  const owners=JSON.parse(readFileSync(join(root,"📋️build-owners.json"),"utf8")),constraintsPath=join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🎚️mode/🦀️profile/📋️constraints/🔣️.json");
  const constraints=JSON.parse(readFileSync(constraintsPath,"utf8"));let ownersChanged=false,constraintsChanged=false;
  for(const file of readdirSync(plans).filter(f=>f.endsWith(".json")).sort()){
   const plan:Plan=JSON.parse(readFileSync(join(plans,file),"utf8")),createdNames=new Set(plan.created.map(c=>c.name)),warn=(s:string)=>console.log("WARN",file,s);
   const manifests=new Map(plan.created.map(c=>[c.name,toml(join(root,c.dir,"Cargo.toml"))])),original=toml(join(root,plan.originalDir,"Cargo.toml"));
   for(const lock of listed){
    const path=join(root,lock),text=readFileSync(path,"utf8");if(!text.includes(`name = "${plan.original}"\n`))continue;
    const member=dirname(lock)==="."||plan.originalDir.startsWith(dirname(lock)+"/"),{head,blocks}=parse(text),lockNames=new Map<string,number>();for(const b of blocks)lockNames.set(nameOf(b),(lockNames.get(nameOf(b))??0)+1);
    const at=blocks.findIndex(b=>nameOf(b)===plan.original),oldBlock=blocks[at]!,version=/^version = "([^"]+)"/m.exec(oldBlock)![1]!;
    const pool=[...depsOf(oldBlock),...plan.created.flatMap(c=>{const b=blocks.find(x=>nameOf(x)===c.name);return b?depsOf(b):[];})];
    const rebuilt=new Map<string,string[]>();
    for(const c of plan.created)rebuilt.set(c.name,lines(names(c.dir,manifests.get(c.name),member),pool,lockNames,createdNames,s=>warn(`${lock}: ${c.name} ${s}`)));
    const originalLines=lines(names(plan.originalDir,original,member),pool,lockNames,createdNames,s=>warn(`${lock}: ${plan.original} ${s}`));
    blocks[at]=withDeps(oldBlock,originalLines);
    for(const c of plan.created){
     const present=blocks.findIndex(b=>nameOf(b)===c.name);
     if(present>=0)blocks[present]=withDeps(blocks[present]!,rebuilt.get(c.name)!);
     else{const index=blocks.findIndex(b=>nameOf(b)>c.name);blocks.splice(index<0?blocks.length:index,0,render(c.name,version,rebuilt.get(c.name)!));}
    }
    for(const consumer of plan.consumers??[]){
     const i=blocks.findIndex(b=>nameOf(b)===consumer.package);if(i<0)continue;
     const current=depsOf(blocks[i]!).filter(d=>!(consumer.remove??[]).includes(d.split(" ")[0]!));
     for(const add of consumer.add??[])if(!current.some(d=>d.split(" ")[0]===add))current.push(add);
     blocks[i]=withDeps(blocks[i]!,current);
    }
    const fixed=blocks.map((b,i)=>i<blocks.length-1&&!b.endsWith("\n\n")?b.replace(/\n*$/,"\n\n"):b);
    const out=head+fixed.join("").replace(/\n\n+$/,"\n");if(out!==text)writeFileSync(path,out);
   }
   const entry=owners.owners.findIndex((o:any)=>o.name===plan.original);
   if(entry>=0)for(const c of plan.created){
    if(owners.owners.some((o:any)=>o.name===c.name))continue;
    const base=owners.owners[entry],projectFile=base.manifest.endsWith("project.json")?"📋️project.json":"Cargo.toml";
    owners.owners.splice(entry+1,0,{name:c.name,root:c.dir,manifest:c.dir+"/"+projectFile,packages:[]});ownersChanged=true;
    const source=join(root,plan.originalDir,"📋️project.json"),target=join(root,c.dir,"📋️project.json");
    if(projectFile==="📋️project.json"&&existsSync(source)&&!existsSync(target))writeFileSync(target,readFileSync(source,"utf8").replace(`"${plan.original}"`,`"${c.name}"`));
   }
   if(plan.constraints){
    const walk=(node:any)=>{
     if(Array.isArray(node)){
      const i=node.findIndex(x=>x&&x.package===plan.original);
      if(i>=0)for(const c of [...plan.created].reverse())if(!node.some(x=>x&&x.package===c.name)){node.splice(i+1,0,{...node[i],package:c.name});constraintsChanged=true;}
      node.forEach(walk);
     }else if(node&&typeof node==="object")Object.values(node).forEach(walk);
    };
    walk(constraints);
   }
   for(const insert of plan.inserts??[]){
    const path=join(root,insert.file),rows=readFileSync(path,"utf8").split("\n"),i=rows.findIndex(r=>r.includes(insert.anchor));
    if(i<0){warn(`anchor not found ${insert.file} ${insert.anchor}`);continue;}
    const fresh=insert.lines.filter(l=>l.trim()!==""&&!rows.includes(l));
    if(fresh.length===0)continue;
    rows.splice(i+1,0,...insert.lines);writeFileSync(path,rows.join("\n"));
   }
  }
  if(ownersChanged)writeFileSync(join(root,"📋️build-owners.json"),JSON.stringify(owners,null,2)+"\n");
  if(constraintsChanged)writeFileSync(constraintsPath,JSON.stringify(constraints,null,2)+"\n");
  console.log("done owners",ownersChanged,"constraints",constraintsChanged);
 }finally{rmdirSync(mutex);}
},300000);
