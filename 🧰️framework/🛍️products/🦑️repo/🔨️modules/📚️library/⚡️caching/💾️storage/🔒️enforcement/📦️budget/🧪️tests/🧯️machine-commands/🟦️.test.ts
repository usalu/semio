import {expect,test} from "bun:test";
import Ajv from "ajv";
import {chmodSync,mkdirSync,mkdtempSync,readFileSync,realpathSync,rmSync,writeFileSync,existsSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import {repositoryCheckoutRootV1} from "../../🧭️root/🟦️.ts";
import {machineCommandRefusalV1} from "../../🚧️fence/🧯️machine-commands/🟨️.mjs";
import policy from "../../🚧️fence/🧯️machine-commands/🔣️.json";
import {sandboxParentsV1} from "../../../../../../../../../../🔨️modules/🏃️process/🧪️testing/🏖️sandbox/📐️layout/🟦️.ts";
import schema from "../../🚧️fence/🧯️machine-commands/🧬️schema/🔣️.json";
import fixture from "./🔣️.json";

const preload=join(import.meta.dir,"../../🚧️fence/📜️script.ts"),probe=join(import.meta.dir,"🔬️probe.mjs"),data=join(import.meta.dir,"🔣️.json");

/** 🎭️ An invented folder: stand-ins for every listed program that only write their line, and an invented `hdiutil info` answer in which `disk7` belongs to the own image and `disk8` to a foreign one. */
function invented():{root:string;bin:string;temporary:string;outside:string;log:string}{
 const root=realpathSync(mkdtempSync(join(tmpdir(),"machine-commands-"))),bin=join(root,"bin"),temporary=join(root,"own"),log=join(root,"calls.log"),outside="/Users/Shared/semio-invented-outside";
 mkdirSync(bin);mkdirSync(temporary);mkdirSync(join(root,"artifacts"));writeFileSync(log,"");
 const answer=`<key>image-path</key><string>${temporary}/${fixture.ownImage}</string><string>/dev/disk7s1</string><key>image-path</key><string>${outside}/x.dmg</string><string>/dev/disk8s1</string>`;
 for(const program of fixture.programs){writeFileSync(join(bin,program),`#!/bin/sh\necho "${program} $*" >> '${log}'\n${program==="hdiutil"?`[ "$1" = info ] && printf '%s' '${answer}'\n`:""}exit 0\n`);chmodSync(join(bin,program),0o755);}
 return {root,bin,temporary,outside,log};
}

test("the policy satisfies its schema, as ajv judges it",()=>{
 const validate=new Ajv({strict:true}).compile(schema);
 expect(validate(policy),JSON.stringify(validate.errors)).toBe(true);
});

test.skipIf(process.platform==="win32")("a test process starts no listed program with a changing command, by any way of starting, and every reading command starts",()=>{
 const box=invented();
 try{
  const oracle=Bun.spawnSync(["python3","-I",join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"../../🚧️fence/🧯️machine-commands/🔣️.json"),data]);
  expect(oracle.exitCode,oracle.stderr.toString()).toBe(0);
  expect(JSON.parse(oracle.stdout.toString())).toEqual(fixture.cases.map(row=>row.refused));
  const environment=Object.fromEntries(Object.entries(process.env).filter(([name])=>!name.startsWith("SEMIO_")&&name!=="BUN_OPTIONS"&&name!=="NODE_OPTIONS"));
  const run=Bun.spawnSync([process.execPath,"--preload",preload,probe,data,box.bin,box.temporary,box.outside,join(box.root,"artifacts")],{cwd:box.temporary,env:{...environment,TMPDIR:box.temporary,SEMIO_TEST_ARTIFACT_DIR:join(box.root,"artifacts"),SEMIO_WORKSPACE_ROOT:repositoryCheckoutRootV1(import.meta.dir)!,BUN_RUNTIME_TRANSPILER_CACHE_PATH:"0"}});
  expect(run.exitCode,run.stderr.toString()).toBe(0);
  const answer=JSON.parse(run.stdout.toString()) as {cases:string[];ways:string[];made:string[]},said=(verdict:string):boolean=>verdict.startsWith("A test may not run");
  expect(answer.cases.map((verdict,index)=>[fixture.cases[index]!.argv.join(" "),said(verdict)?true:verdict==="started"?false:verdict])).toEqual(fixture.cases.map(row=>[row.argv.join(" "),row.refused]));
  expect(answer.made.map(said),answer.made.join("\n")).toEqual([false,true]);
  expect(answer.ways.map(said),answer.ways.join("\n")).toEqual(fixture.ways.map(()=>true));
  expect(answer.cases[0]).toContain("Ein Test darf keinen Befehl");
  expect(answer.cases[0]).toContain("tmutil thinlocalsnapshots / 1 4");
  expect(answer.cases[0]).toContain("probe.mjs");
  const lines=readFileSync(box.log,"utf8");
  expect(lines).not.toContain("thinlocalsnapshots");
  for(const word of["bootstrap","bootout","kickstart","eraseDisk","deleteVolume","sudo","pkill","killall"])expect(lines,word).not.toContain(word);
  expect(lines).toContain("tmutil listlocalsnapshotdates /");
 }finally{rmSync(box.root,{recursive:true,force:true});}
},60000);

test("the short folders the runner hands to a test are its own, and nothing else below them",()=>{
 for(const row of fixture.handed)expect(machineCommandRefusalV1([row.argv],{test:"x",own:row.own})!==undefined,row.name).toBe(row.refused);
 const own=sandboxParentsV1({environment:{SEMIO_TEST_ARTIFACT_DIR:import.meta.dir}}).roots;
 expect(own).toContain(realpathSync(import.meta.dir));
 expect(own.filter(folder=>folder===realpathSync("/tmp")||folder==="/tmp")).toEqual([]);
});

test("an exception names its test file, its programs and what else must hold",()=>{
 const box=invented(),place=(word:string):string=>word.replaceAll("$BIN",box.bin).replaceAll("$OUT",box.outside);
 try{
  for(const row of fixture.exceptions){
   const environment=Object.fromEntries(Object.entries(row.environment as Record<string,string>).map(([name,value])=>[name,place(value)]));
   expect(machineCommandRefusalV1([row.argv],{test:"/checkout/"+row.test,environment})!==undefined,row.name).toBe(row.refused);
  }
  for(const row of policy.exceptions)expect(existsSync(join(repositoryCheckoutRootV1(import.meta.dir)!,"🧰️framework/🛍️products/🦑️repo/🔨️modules",row.test)),row.test).toBe(true);
 }finally{rmSync(box.root,{recursive:true,force:true});}
});
