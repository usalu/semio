/** 🧰️ Checks the production literal argv wrapper through the pinned third-party Nx exec. */
import assert from "node:assert/strict";
import {mkdir,mkdtemp,readFile,realpath,rm,symlink,writeFile} from "node:fs/promises";
import {join} from "node:path";
import {pathToFileURL} from "node:url";

const [source,dependencies,parent]=process.argv.slice(2);
assert(source&&dependencies&&parent);
const library="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library";
const from=(path:string)=>import(pathToFileURL(join(source,library,path)).href);
const {nxOperationArgumentsV1}=await from("⚡️caching/🚀️bootstrap/🛠️tools/⚙️operations/🟦️.ts");
const corpus=JSON.parse(await readFile(join(source,library,"⚡️caching/🚀️bootstrap/🛠️tools/⚙️operations/🧪️tests/🧮️arguments/🔣️.json"),"utf8"));
const nodeModules=await realpath(dependencies),nx=await realpath(join(nodeModules,"nx"));
const lock=Bun.JSONC.parse(await readFile(join(source,"bun.lock"),"utf8")) as any;
const installed=JSON.parse(await readFile(join(nx,"package.json"),"utf8"));
assert.equal("nx@"+installed.version,lock.packages.nx[0]);
assert.equal(typeof installed.bin.nx,"string");
const root=await mkdtemp(join(parent,"nx-argv-"));
try{
 await writeFile(join(root,"package.json"),JSON.stringify({name:"nx-exec-proof",private:true,workspaces:["p/*"]}));
 await writeFile(join(root,"nx.json"),"{}");
 await symlink(nodeModules,join(root,"node_modules"),process.platform==="win32"?"junction":"dir");
 for(const name of ["app","outside"]){
  const dir=join(root,"p",name);await mkdir(dir,{recursive:true});
  await writeFile(join(dir,"package.json"),JSON.stringify({name,version:"1.0.0",nx:{}}));
 }
 const expected=corpus.exec.literal as string[];
 const child="console.log(JSON.stringify({name:process.env.SEMIO_PROJECT_NAME,root:process.env.SEMIO_PROJECT_ROOT,cwd:process.cwd(),argv:process.argv.slice(1)}))";
 const args=nxOperationArgumentsV1(["exec","--projects=app","--",process.execPath,"-e",child,"--",...expected]);
 const env={PATH:process.env.PATH,HOME:process.env.HOME,USERPROFILE:process.env.USERPROFILE,SYSTEMROOT:process.env.SYSTEMROOT,ComSpec:process.env.ComSpec,NX_DAEMON:"false",NX_NO_CLOUD:"true",NX_WORKSPACE_DATA_DIRECTORY:join(root,"data")};
 const processHandle=Bun.spawn([process.execPath,join(nx,installed.bin.nx),...args],{cwd:root,env,stdout:"pipe",stderr:"pipe"});
 const timer=setTimeout(()=>processHandle.kill("SIGINT"),15000);
 const [status,out,err]=await Promise.all([processHandle.exited,processHandle.stdout.text(),processHandle.stderr.text()]).finally(()=>clearTimeout(timer));
 assert.equal(status,0,out+"\n"+err);
 const observed=out.split("\n").filter(line=>line.startsWith("{")).map(line=>JSON.parse(line));
 assert.deepEqual(observed,[{name:"app",root:"p/app",cwd:join(root,"p","app"),argv:expected}]);
 console.log(JSON.stringify({nx:installed.version,observed:observed.length,literalArgs:expected.length}));
}finally{await rm(root,{recursive:true,force:true});}
