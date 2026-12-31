/** 📦️ Which Cargo.toml files on live name something that live lacks: path dependencies and patches, workspace members, the `workspace` pointer, and the paths of lib, bin, test, bench, example and build. One pass over all manifests outside target, node_modules and .🧬semio (old copies); a glob counts as satisfied when anything matches; `exclude` is not judged. Exit 1 when something is missing. Reads only.
 * Usage: bun missing-crates.ts <live root> */
import {existsSync,readFileSync,readdirSync} from "node:fs";
import {join,normalize} from "node:path";
const root=process.argv[2]!,skip=new Set(["target","node_modules",".git",".cache","dist","🎫️tickets","🗑️generated"]),bad:[string,string,string][]=[],broken:string[]=[];let count=0;
const table=(value:unknown):Record<string,any>=>value!==null&&typeof value==="object"&&!Array.isArray(value)?value as Record<string,any>:{};
const judge=(top:string):void=>{
 const file=join(top,"Cargo.toml"),name=file.slice(root.length+1);count++;let t:Record<string,any>;
 try{t=table(Bun.TOML.parse(readFileSync(file,"utf8")));}catch(error){broken.push(name+": "+String((error as Error).message).slice(0,90));return;}
 const need=(kind:string,...parts:string[])=>{const path=normalize(join(top,...parts));if(!existsSync(path))bad.push([kind,path.slice(root.length+1),name]);};
 const deps=(rows:unknown,kind:string)=>{for(const [key,value] of Object.entries(table(rows)))if(typeof table(value).path==="string")need(kind+" "+key,table(value).path,"Cargo.toml");};
 const kinds=["dependencies","dev-dependencies","build-dependencies"];
 for(const kind of kinds)deps(t[kind],kind);
 for(const value of Object.values(table(t.target)))for(const kind of kinds)deps(table(value)[kind],kind);
 deps(table(t.workspace).dependencies,"workspace dependency");
 for(const member of table(t.workspace).members??[]){if(/[*?[]/u.test(member)){if([...new Bun.Glob(member).scanSync({cwd:top,onlyFiles:false})].length===0)bad.push(["member",member,name]);}else need("member",member,"Cargo.toml");}
 for(const value of Object.values(table(t.patch)))deps(value,"patch");
 if(typeof table(t.package).workspace==="string")need("workspace",t.package.workspace,"Cargo.toml");
 if(typeof table(t.package).build==="string")need("build",t.package.build);
 if(typeof table(t.lib).path==="string")need("lib",t.lib.path);
 for(const kind of["bin","test","bench","example"])for(const row of Array.isArray(t[kind])?t[kind]:[])if(typeof row.path==="string")need(kind+" "+(row.name??""),row.path);
};
const walk=(top:string):void=>{
 if(top===join(root,".🧬semio"))return;
 let rows;try{rows=readdirSync(top,{withFileTypes:true});}catch{return;}
 for(const row of rows){if(row.isDirectory()){if(!skip.has(row.name))walk(join(top,row.name));}else if(row.name==="Cargo.toml")judge(top);}
};
walk(root);
console.log("manifests",count,"| unreadable",broken.length,"| missing",bad.length,"in",new Set(bad.map(row=>row[2])).size,"manifests");
for(const row of broken)console.log("UNREADABLE",row);
for(const [kind,path,by] of bad)console.log(kind,"|",path,"| named by",by);
process.exit(bad.length+broken.length>0?1:0);
