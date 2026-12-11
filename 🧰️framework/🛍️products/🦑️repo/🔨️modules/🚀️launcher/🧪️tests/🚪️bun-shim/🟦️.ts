/** 🚪️ Contract: the managed bun entry starts the Bun that the checkout pins from any directory of the checkout, never one that merely stands first on the PATH, and hands over to the next bun outside a checkout; the cases are shared language-agnostic data, an independent Python judge reaches the same decision from the layout, and the installer publishes the entry only over nothing or over an earlier copy of itself.
 * @see ../../🚪️shims/bun
 * @see ../../🚪️shims/bun.cmd
 * @see ../../🚪️shims/🟨️.mjs
 * @see ./🐍️.py */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {chmodSync,copyFileSync,existsSync,lstatSync,mkdirSync,mkdtempSync,readFileSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join,sep} from "node:path";
import {fileURLToPath} from "node:url";
import {bunShimFilesV1,ownBunShimV1,publishBunShimV1} from "../../🚪️shims/🟨️.mjs";
import fixture from "./🔣️.json" with {type:"json"};

const shims=fileURLToPath(new URL("../../🚪️shims/",import.meta.url)),judge=fileURLToPath(new URL("./🐍️.py",import.meta.url));
const scratch=<T>(body:(directory:string)=>T):T=>{const directory=mkdtempSync(join(existsSync("/tmp")?"/tmp":tmpdir(),"semio-bun-shim-"));try{return body(directory);}finally{rmSync(directory,{recursive:true,force:true});}};
const fake=(directory:string,version:string)=>{
 mkdirSync(directory,{recursive:true});
 writeFileSync(join(directory,"bun"),`#!/bin/sh\ncase "$1" in\n --version) echo ${version};;\n path) echo "pathHead=\${PATH%%:*}";;\n *) a=$1; shift; r="$a"; for x in "$@"; do r="$r|$x"; done; echo "ran ${version} $r";;\nesac\n`);
 chmodSync(join(directory,"bun"),0o755);writeFileSync(join(directory,"version"),version+"\n");
};
const layout=(base:string,provisioned:readonly string[],launcher:boolean)=>{
 const root=join(base,"checkout"),bin=join(base,"bin"),decoy=join(base,"decoy"),store=join(root,".cache","b","t","m","bun");
 mkdirSync(join(root,"a","b","c d"),{recursive:true});mkdirSync(bin,{recursive:true});mkdirSync(join(base,"outside"),{recursive:true});
 writeFileSync(join(root,"package.json"),`{\n  "name": "workspace",\n  "workspaces": ["x"],\n  "packageManager": "bun@${fixture.pin}",\n  "z": 1\n}\n`);
 writeFileSync(join(root,"📋️project.json"),"{}");
 provisioned.forEach((version,index)=>{const directory=join(store,`h${index}`);fake(directory,version);});
 fake(decoy,fixture.decoy);
 copyFileSync(join(shims,"bun"),join(bin,"bun"));chmodSync(join(bin,"bun"),0o755);
 return {root,bin,decoy};
};

test.skipIf(process.platform==="win32")("every shared case starts the version the fixture states, with the arguments untouched",()=>{
 for(const row of fixture.cases)scratch(base=>{
  mkdirSync(join(base,"launcher"),{recursive:true});
  const {root,bin,decoy}=layout(base,row.provisioned,row.launcher);
  if(row.launcher){writeFileSync(join(base,"launcher","repo"),`#!/bin/sh\nr="$1 $2 $3 $4 $5"; shift 5; a="$1"; shift; for x in "$@"; do a="$a|$x"; done; echo "repo $r $a"\n`);chmodSync(join(base,"launcher","repo"),0o755);}
  const cwd=row.cwd==="!outside"?join(base,"outside"):join(root,row.cwd);
  const environment:Record<string,string>={PATH:[bin,decoy,...row.launcher?[join(base,"launcher")]:[],"/usr/bin","/bin"].join(":"),HOME:base};
  if("root" in row)environment.SEMIO_WORKSPACE_ROOT=root;
  const result=spawnSync(join(bin,"bun"),row.arguments,{cwd,env:environment,encoding:"utf8"});
  expect(result.status,row.name+" "+result.stderr).toBe(row.status);
  if("stdout" in row){
   const lines=result.stdout.trim().split("\n");
   expect(lines.length,row.name).toBe(row.stdout.length);
   row.stdout.forEach((line,index)=>{
    if(line.startsWith("pathHead="))expect(lines[index]!.endsWith(line.slice("pathHead=".length).replaceAll("/",sep)),row.name).toBe(true);
    else expect(lines[index],row.name).toBe(line.startsWith("repo ")?"repo "+line.slice(5):line);
   });
  }
  for(const text of (row as {stderrIncludes?:string[]}).stderrIncludes??[])expect(result.stderr,row.name).toContain(text);
 });
});

test.skipIf(process.platform==="win32"||spawnSync("python3",["--version"]).status!==0)("an independent judge reaches the same decision from the layout alone",()=>{
 for(const row of fixture.cases)scratch(base=>{
  mkdirSync(join(base,"launcher"),{recursive:true});
  const {root}=layout(base,row.provisioned,row.launcher),cwd=row.cwd==="!outside"?join(base,"outside"):join(root,row.cwd);
  const decision=JSON.parse(spawnSync("python3",["-I",judge,"root" in row?root:cwd,row.launcher?"1":"0"],{encoding:"utf8"}).stdout) as {outcome:string};
  const expected=row.cwd==="!outside"&&!("root" in row)?"path":row.status===2?"refused":row.launcher&&row.stdout?.[0]?.startsWith("repo ")?"launcher":"pinned";
  expect(decision.outcome,row.name).toBe(expected);
 });
});

test("the Windows entry follows the same decision order as the POSIX entry and stays ASCII",()=>{
 const batch=readFileSync(join(shims,"bun.cmd"),"utf8"),posix=readFileSync(join(shims,"bun"),"utf8");
 expect(/^[\x00-\x7f]*$/u.test(batch)).toBe(true);
 for(const needle of ["packageManager","workspaces","*project.json",".cache\\b\\t\\m\\bun","--version","repo tools exec --light bun --","is not provisioned","wurde im PATH nicht gefunden"])expect(batch,needle).toContain(needle);
 for(const needle of ["packageManager","workspaces","*project.json",".cache/b/t/m/bun","--version","repo tools exec --light bun --","is not provisioned"])expect(posix,needle).toContain(needle);
 expect(batch.indexOf("goto pinned")).toBeLessThan(batch.indexOf("repo tools exec"));
 expect(posix.indexOf("exec \"$candidate\"")).toBeLessThan(posix.indexOf("repo tools exec"));
 expect(ownBunShimV1(join(shims,"bun.cmd"))&&ownBunShimV1(join(shims,"bun"))).toBe(true);
});

test.skipIf(process.platform==="win32")("the installer publishes the entry over nothing or over its own earlier copy and never over anything else",()=>{
 scratch(base=>{
  const first=publishBunShimV1(base,"linux");
  expect(first).toEqual({published:["bun"],current:[],refused:[]});
  expect(lstatSync(join(base,"bun")).mode&0o111).not.toBe(0);
  expect(readFileSync(join(base,"bun"),"utf8")).toBe(readFileSync(join(shims,"bun"),"utf8"));
  expect(publishBunShimV1(base,"linux")).toEqual({published:[],current:["bun"],refused:[]});
  writeFileSync(join(base,"bun"),"#!/bin/sh\n# The managed bun entry, an earlier copy\nexit 1\n");
  expect(publishBunShimV1(base,"darwin").published).toEqual(["bun"]);
  writeFileSync(join(base,"bun"),"#!/bin/sh\necho foreign\n");
  expect(publishBunShimV1(base,"linux")).toEqual({published:[],current:[],refused:["bun"]});
  expect(readFileSync(join(base,"bun"),"utf8")).toBe("#!/bin/sh\necho foreign\n");
  rmSync(join(base,"bun"));symlinkSync("/bin/sh",join(base,"bun"));
  expect(publishBunShimV1(base,"linux").refused).toEqual(["bun"]);
  expect(lstatSync(join(base,"bun")).isSymbolicLink()).toBe(true);
  expect(existsSync(join(base,"bun.cmd"))).toBe(false);
  expect(bunShimFilesV1("win32")).toEqual(["bun.cmd"]);
  expect(publishBunShimV1(join(base,"w"),"win32").published).toEqual(["bun.cmd"]);
 });
});
