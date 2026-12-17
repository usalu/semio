import{expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{existsSync,lstatSync,mkdirSync,mkdtempSync,readFileSync,readlinkSync,rmSync,symlinkSync,writeFileSync}from"node:fs";
import{tmpdir}from"node:os";
import{join,relative}from"node:path";
import{RELINK_POLICY_V1,realRelinkPortsV1,relinkAndRetireV1,relinkHoldersFromLsofV1,relinkReplacementV1,relinkTreeBytesV1,swapLinkAtomicV1,type RelinkPortsV1}from"../🟦️.ts";
import relocatedLinks from "./relocated-links.json" with {type:"json"};
import commandCustody from "./command-custody.json" with {type:"json"};
import ts from "typescript";

const signal=new AbortController().signal;

test("the cache GC command keeps linked images without invoking unadmitted dependency publication",()=>{
 const source=readFileSync(new URL("../../⌨️command/🟦️.ts",import.meta.url),"utf8");
 const tree=ts.createSourceFile("command.ts",source,ts.ScriptTarget.Latest,true);
 const identifiers=new Set<string>(),strings=new Set<string>();
 const visit=(node:ts.Node):void=>{
  if(ts.isIdentifier(node))identifiers.add(node.text);
  if(ts.isStringLiteralLike(node))strings.add(node.text);
  ts.forEachChild(node,visit);
 };
 visit(tree);
 expect(commandCustody.forbiddenSymbols.filter(symbol=>identifiers.has(symbol))).toEqual([]);
 expect(commandCustody.forbiddenModules.filter(module=>strings.has(module))).toEqual([]);
 expect([...strings].some(text=>text.includes(commandCustody.retentionMessage))).toBe(true);
});
const fake=(over:Partial<RelinkPortsV1>={},calls:string[]=[]):RelinkPortsV1=>({
 target:()=>"/c/.cache/b/d/m/j/x/node_modules",measure:()=>1000,holders:()=>[],
 build:async()=>{calls.push("build");},verify:()=>true,swap:()=>{calls.push("swap");return true;},discard:()=>{calls.push("discard");},retire:async()=>{calls.push("retire");return"retired";},...over,
});

test("the relink builds, verifies, swaps and only then retires; the order is the whole safety",async()=>{
 const calls:string[]=[],row=await relinkAndRetireV1({partition:"dependencies",link:"/c/node_modules",replacement:"/c/.cache/b/relink-dependencies-1/node_modules",ports:fake({},calls),signal});
 expect(calls).toEqual(["build","swap","retire"]);expect(row.result).toBe("relinked-retired");expect(row.message).toContain(" / ");expect(row.message).toContain("Ersatz");
});

test("a holder, a tree over the cap, a failed or unequal build and a platform without atomic swap keep image and link untouched",async()=>{
 const run=async(over:Partial<RelinkPortsV1>)=>{const calls:string[]=[];const row=await relinkAndRetireV1({partition:"dependencies",link:"/l",replacement:"/r",ports:fake(over,calls),signal});return{row,calls};};
 let seen=await run({holders:()=>[{pid:7,command:"bun",path:"/c/.cache/b/d/m/x"}]});expect(seen.row.reason).toBe("held");expect(seen.calls).toEqual([]);
 seen=await run({measure:()=>"over"});expect(seen.row.reason).toBe("too-big");expect(seen.calls).toEqual([]);
 seen=await run({build:async()=>{throw Error("disk full");}});expect(seen.row.reason).toBe("failed");expect(seen.calls).toEqual(["discard"]);
 seen=await run({verify:()=>false});expect(seen.row.reason).toBe("failed");expect(seen.calls).toEqual(["build","discard"]);
 seen=await run({swap:()=>false});expect(seen.row.reason).toBe("unsupported");expect(seen.calls).toEqual(["build","discard"]);
 seen=await run({target:()=>undefined});expect(seen.row.reason).toBe("no-link");
 let at=0;seen=await run({holders:()=>at++===0?[]:[{pid:9,command:"cargo",path:"/c/.cache/b/d/m/y"}]});expect(seen.row.result).toBe("relinked-kept");expect(seen.calls).toEqual(["build","swap"]);
 seen=await run({retire:async()=>"held"});expect(seen.row.result).toBe("relinked-kept");expect(seen.row.reason).toBe("held");
});

test("the lsof field text gives the holders below the image, never this process, equal to a Python parse",()=>{
 const text="p100\ncbun\nn/c/.cache/b/d/m/j/x/node_modules/a.js\nn/c/.cache/b/d/m/j/y\np200\ncvim\nn/other/file\np300\ncself\nn/c/.cache/b/d/m/z\np400\ncpnpm\nn/c/.cache/b/dx/m/q\n";
 const rows=relinkHoldersFromLsofV1(text,["/c/.cache/b/d"],300);
 const model=`import json,sys\nroots=json.loads(sys.argv[2]);own=int(sys.argv[3]);out=[];pid=0\nfor l in sys.argv[1].split("\\n"):\n    t,r=l[:1],l[1:]\n    if t=="p": pid=int(r)\n    elif t=="n" and pid!=own and pid>0 and any(r==x or r.startswith(x+"/") for x in roots) and pid not in out: out.append(pid)\nprint(json.dumps(out))`;
 const run=spawnSync("python3",["-I","-c",model,text,JSON.stringify(["/c/.cache/b/d"]),"300"],{encoding:"utf8"});
 expect(run.status,run.stderr).toBe(0);expect(rows.map(row=>row.pid)).toEqual(JSON.parse(run.stdout));expect(rows.map(row=>row.pid)).toEqual([100]);
});

test("the atomic swap is one rename equal to Python os.replace, and a reader never sees the link missing",()=>{
 const root=mkdtempSync(join(tmpdir(),"semio-relink-"));
 try{
  mkdirSync(join(root,"a"));mkdirSync(join(root,"b"));symlinkSync(join(root,"a"),join(root,"link"));
  expect(swapLinkAtomicV1(join(root,"link"),join(root,"b"))).toBe(true);expect(readlinkSync(join(root,"link"))).toBe(join(root,"b"));
  const model="import os,sys\nl,t=sys.argv[1:3]\nos.symlink(t,l+'.py')\nos.replace(l+'.py',l)\nprint(os.readlink(l))";
  const run=spawnSync("python3",["-I","-c",model,join(root,"link"),join(root,"a")],{encoding:"utf8"});
  expect(run.status,run.stderr).toBe(0);expect(run.stdout.trim()).toBe(join(root,"a"));
  expect(lstatSync(join(root,"link")).isSymbolicLink()).toBe(true);expect(existsSync(join(root,"link.relink-"+process.pid))).toBe(false);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("the real ports copy a tree with its links verbatim outside the image, verify it, swap the link, and the old target may go",async()=>{
 const root=mkdtempSync(join(tmpdir(),"semio-relink-"));
 try{
  const image=join(root,".cache","b","d"),target=join(image,"m","j","k","node_modules");
  mkdirSync(join(target,"pkg"),{recursive:true});writeFileSync(join(target,"pkg","index.js"),"x".repeat(1000));symlinkSync("pkg",join(target,"alias"));
  const link=join(root,"node_modules");symlinkSync(target,link);
  const replacement=relinkReplacementV1(image,"dependencies",5);
  expect(replacement.startsWith(image)).toBe(false);
  let retired=false;
  const ports=realRelinkPortsV1({link,imageRoots:[image],retire:async()=>{retired=true;rmSync(image,{recursive:true,force:true});return"retired";},lsof:()=>""});
  const row=await relinkAndRetireV1({partition:"dependencies",link,replacement,ports,signal});
  expect(row.result).toBe("relinked-retired");expect(retired).toBe(true);
  expect(readlinkSync(link)).toBe(replacement);expect(readFileSync(join(link,"pkg","index.js"),"utf8").length).toBe(1000);expect(readlinkSync(join(link,"alias"))).toBe("pkg");expect(existsSync(image)).toBe(false);
  expect(relinkTreeBytesV1(replacement,10)).toBe("over");expect(relinkTreeBytesV1(replacement,10_000)).toBeGreaterThan(900);
 }finally{rmSync(root,{recursive:true,force:true});}
});

test("the caps are declared: only the dependencies image relinks, within a bounded size",()=>{
 expect(RELINK_POLICY_V1.partitions).toEqual(["dependencies"]);expect(RELINK_POLICY_V1.maximumBytes).toBeLessThanOrEqual(16*1024**3);expect(RELINK_POLICY_V1.heldMaximum).toBe(0);
});

for(const fixture of relocatedLinks)test(`relink refuses ${fixture.name}`,async()=>{
 if(process.platform==="win32")return;
 const root=mkdtempSync(join(tmpdir(),"semio-relink-"));
 try{
  const image=join(root,".cache","b","d"),source=join(image,"m","generation","node_modules");
  mkdirSync(source,{recursive:true});
  const asset=join(fixture.target==="workspace"?root:image,"package.js");
  writeFileSync(asset,"readable original dependency");
  const linkName="package-link";
  symlinkSync(fixture.target==="workspace"?relative(source,asset):asset,join(source,linkName));
  const replacement=relinkReplacementV1(image,"dependencies",5);
  const ports=realRelinkPortsV1({link:join(root,"node_modules"),imageRoots:[image],retire:async()=>{throw Error("unexpected retirement");}});
  await ports.build(source,replacement,signal);
  const model="import json,sys\nfrom pathlib import Path\nprint(json.dumps([Path(path).is_file() for path in sys.argv[1:]]))";
  const independent=spawnSync("python3",["-I","-c",model,join(source,linkName),join(replacement,linkName)],{encoding:"utf8"});
  expect(independent.status,independent.stderr).toBe(0);
  expect(JSON.parse(independent.stdout)).toEqual([true,fixture.copiedReadable]);
  expect(ports.verify(source,replacement)).toBe(false);
 }finally{rmSync(root,{recursive:true,force:true});}
});
