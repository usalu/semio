import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {existsSync,mkdirSync,mkdtempSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {machineTestFileNeedsPortsV1,trackedCheckoutV1,type TrackedCheckoutRunV1} from "../../🟦️.ts";
import {testFileNeedV1} from "../../../🟦️.ts";
import policy from "../../../🔣️.json" with {type:"json"};

const git=(directory:string,...args:string[])=>{const run=spawnSync("git",["-c","user.name=t","-c","user.email=t@t",...args],{cwd:directory,encoding:"utf8"});expect(run.status,run.stderr).toBe(0);};
const scratch=(body:(directory:string)=>void|Promise<void>)=>async()=>{const directory=realpathSync(mkdtempSync(join(tmpdir(),"semio-tracked-")));try{await body(directory);}finally{rmSync(directory,{recursive:true,force:true});}};
const write=(base:string,path:string,text:string)=>{mkdirSync(dirname(join(base,path)),{recursive:true});writeFileSync(join(base,path),text);};
const home="a/🔣️.json";

test("a checkout holds the tracked-checkout condition only as the top of its own work tree that tracks the policy file: no repository, a folder inside a repository, an untracked policy and a policy file dropped from the index all fail it",scratch(async directory=>{
 const plain=join(directory,"plain"),repository=join(directory,"repository");
 write(plain,home,"{}");
 expect(await trackedCheckoutV1(plain,home)).toBe(false);
 write(repository,home,"{}");write(repository,"inner/"+home,"{}");
 git(repository,"init","-q");
 expect(await trackedCheckoutV1(repository,home),"untracked policy file").toBe(false);
 git(repository,"add",home,"inner/"+home);
 expect(await trackedCheckoutV1(repository,home)).toBe(true);
 expect(await trackedCheckoutV1(join(repository,"inner"),home),"a folder inside a repository is no checkout").toBe(false);
 expect(await trackedCheckoutV1(join(repository,"inner"),"inner/"+home),"nor with the path below the repository").toBe(false);
 expect(await trackedCheckoutV1(join(directory,"absent"),home)).toBe(false);
 git(repository,"rm","-q","--cached",home);
 expect(await trackedCheckoutV1(repository,home),"a policy file dropped from the index").toBe(false);
}));

test("the condition runs git inside its own repository only: the environment of the caller never redirects it and no folder above the root is searched",async()=>{
 const seen:{args:readonly string[];cwd:string;environment:Readonly<Record<string,string>>}[]=[];
 const fake:TrackedCheckoutRunV1=async(args,cwd,environment)=>{seen.push({args,cwd,environment});return args[0]==="rev-parse"?{status:0,stdout:cwd+"\n"}:{status:0,stdout:""};};
 const root=realpathSync(tmpdir());
 expect(await trackedCheckoutV1(root,home,{GIT_DIR:"/elsewhere",GIT_WORK_TREE:"/else",PATH:"/bin",HOME:undefined},fake)).toBe(true);
 expect(seen.map(row=>row.args[0])).toEqual(["rev-parse","ls-files"]);
 for(const row of seen){
  expect(row.environment.GIT_CEILING_DIRECTORIES).toBe(dirname(root));
  expect(Object.keys(row.environment).filter(name=>name.startsWith("GIT_")&&name!=="GIT_CEILING_DIRECTORIES")).toEqual([]);
  expect(row.environment.PATH).toBe("/bin");
 }
 expect(await trackedCheckoutV1(root,home,{},async()=>({status:128,stdout:""}))).toBe(false);
 expect(await trackedCheckoutV1(root,home,{},async args=>args[0]==="rev-parse"?{status:0,stdout:"/not/the/root\n"}:{status:0,stdout:""})).toBe(false);
});

test("the machine answers the tracked-checkout condition from its checkout, and the policy declares it as one only the live checkout meets and asks for it on every test file that reads the git index",scratch(async directory=>{
 const rule={kind:"tracked-checkout"} as never,repository=join(directory,"repository");
 write(repository,policy.home,"{}");
 const ports=machineTestFileNeedsPortsV1({root:repository,repo:undefined,environment:process.env,platform:"linux"});
 expect(await ports.condition("x",rule)).toBe(false);
 git(repository,"init","-q");git(repository,"add",policy.home);
 expect(await ports.condition("x",rule)).toBe(true);
 const declared=policy.needs.conditions["tracked-checkout" as keyof typeof policy.needs.conditions] as unknown as {kind:string;checkoutOnly:boolean};
 expect(declared).toEqual({kind:"tracked-checkout",checkoutOnly:true});
 const files=policy.needs.files.filter(row=>(row as {conditions?:string[]}).conditions?.includes("tracked-checkout"));
 expect(files.length).toBeGreaterThan(30);
 let root=import.meta.dir;while(!existsSync(join(root,"MODULE.bazel"))&&dirname(root)!==root)root=dirname(root);
 expect(files.map(row=>row.file).filter(file=>!existsSync(join(root,file)))).toEqual([]);
 expect(files.map(row=>testFileNeedV1(row.file)?.conditions?.includes("tracked-checkout"))).toEqual(files.map(()=>true));
}));
