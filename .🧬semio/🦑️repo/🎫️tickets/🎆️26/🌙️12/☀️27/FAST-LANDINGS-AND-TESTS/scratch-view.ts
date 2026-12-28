/** 🪟️ A scratch tree for tests of stages that are not live: the folders of the import closure of the given tests, each file from the last stage that writes it, else from the checkout. Prints its path. Usage: bun scratch-view.ts <target> <stage[,stage]...> <test>... */
import {copyFileSync,constants,existsSync,mkdirSync,readdirSync,readFileSync,symlinkSync} from "node:fs";
import {dirname,join} from "node:path";
const root=process.cwd(),[target,list,...tests]=process.argv.slice(2),stages=list!.split(",").map(name=>join(process.env.HOME!,".local/share/semio",name,"tree")).reverse(),gone=new Set(list!.split(",").flatMap(name=>JSON.parse(readFileSync(join(process.env.HOME!,".local/share/semio",name,"stage.json"),"utf8")).deletes??[]) as string[]);
const {landSpecifiersV1}=await import(root+"/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🔭️scan/🟦️.ts");
const at=(path:string):string|undefined=>gone.has(path)&&!stages.some(tree=>existsSync(join(tree,path)))?undefined:[...stages,root].map(tree=>join(tree,path)).find(existsSync);
for(const match of readFileSync(root+"/bunfig.toml","utf8").matchAll(/"\.\/([^"]+\.ts)"/gu))tests.push(match[1]!);
const done=new Set<string>(),folders=new Set<string>(),queue=[...tests],missing:string[]=[];
const place=(path:string)=>{const from=at(path),to=join(target!,path);if(from===undefined||existsSync(to))return;mkdirSync(dirname(to),{recursive:true});copyFileSync(from,to,constants.COPYFILE_FICLONE);};
while(queue.length){
 const path=queue.pop()!;if(done.has(path))continue;done.add(path);
 const from=at(path);if(from===undefined){missing.push(path);continue;}
 const folder=dirname(path);
 if(!folders.has(folder)){folders.add(folder);for(const base of [root,...stages]){let rows;try{rows=readdirSync(join(base,folder),{withFileTypes:true});}catch{continue;}for(const row of rows)if(row.isFile())place(folder+"/"+row.name);else if(row.isDirectory()&&/schema|fixtures|texts|oracle/u.test(row.name))for(const name of readdirSync(join(base,folder,row.name),{withFileTypes:true}))if(name.isFile())place(folder+"/"+row.name+"/"+name.name);}}
 if(!/\.[mc]?[jt]sx?$/u.test(path)||/\.d\.[mc]?ts$/u.test(path))continue;
 for(const name of landSpecifiersV1(readFileSync(from,"utf8"),true))if(name.startsWith(".")){const next=join(folder,name);const found=[next,next+".ts",next+"/index.ts"].find(option=>/\.\w+$/u.test(option)&&at(option)!==undefined);queue.push(found??next);}
}
for(const name of ["package.json","tsconfig.json","tsconfig.base.json","bunfig.toml","rust-toolchain.toml","nx.json","Cargo.toml"])place(name);
if(!existsSync(join(target!,"node_modules")))symlinkSync(join(root,"node_modules"),join(target!,"node_modules"));
console.log(target,"files in the closure",done.size,"folders",folders.size,"missing",missing.length,missing.slice(0,8));
