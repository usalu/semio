/** 🪦️ Contract: publishing workspace members never lists an unlisted package manifest the fleet has deleted and that was not written since, lists new and recreated ones, holds unlisted ones back while the replica of this machine cannot be asked, and lists them on a machine without a replica. An SQLite oracle decides the same cases.
 * @see ./🧫️fixtures/🔣️.json */
import {expect,test} from "bun:test";
import Ajv from "ajv";
import {Database} from "bun:sqlite";
import {existsSync,mkdirSync,mkdtempSync,readFileSync,rmSync,utimesSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {publishSelectedCargoWorkspaceMembershipV1} from "../../../🟦️.ts";
import {renderProgressV1,withProgressSinkV1,type ProgressEventV1} from "../../../../../../../../../🔨️modules/🏃️process/🏗️build/🗣️language/📣️progress/🟦️.ts";
import fixtures from "./🧫️fixtures/🔣️.json" with {type:"json"};
import schema from "./🧬️schema/🔣️.json" with {type:"json"};

type Row=Readonly<{operation:string;at:number}>;
const path="crates/beta/Cargo.toml",origin="g1-m02",hlc=(at:number):string=>`${fixtures.now+at}-000000-${origin}`;

function oracle(row:(typeof fixtures.cases)[number]):boolean{
 if(row.replica!=="store")return row.replica==="none";
 const db=new Database(":memory:");
 try{
  db.run("create table event(operation text,at integer)");
  for(const event of [...row.journal,...row.snapshot] as Row[])db.run("insert into event values(?,?)",[event.operation,event.at]);
  const newest=db.query("select operation,at from event order by at desc limit 1").get() as Row|null;
  return !(newest?.operation==="delete"&&row.writtenAt<=newest.at);
 }finally{db.close();}
}

function scratch(row:(typeof fixtures.cases)[number]):string{
 const root=mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR??tmpdir(),"deleted-member-")),write=(file:string,text:string):void=>{mkdirSync(join(root,file,".."),{recursive:true});writeFileSync(join(root,file),text);};
 write("Cargo.toml",'[workspace]\nresolver="2"\nmembers=["crates/alpha"]\n[workspace.metadata.semio.repository]\nschema-version=1\nmember-manifests=["crates/*/Cargo.toml"]\nowner-manifests=[]\nexclude-patterns=[]\n');
 for(const name of ["alpha","beta"])write(`crates/${name}/Cargo.toml`,`[package]\nname="${name}"\nversion="0.1.0"\nworkspace="../.."\n`);
 const written=new Date(fixtures.now+row.writtenAt);utimesSync(join(root,path),written,written);
 if(row.replica==="none")return root;
 write(".cache/f/machine.json",JSON.stringify({version:1,originId:"g1-m22",groupId:"g1",storeRoot:join(root,"store")}));
 if(row.replica==="unreachable")return root;
 write(`store/v1/origins/${origin}/segments/000000000000.jsonl`,(row.journal as Row[]).map(event=>JSON.stringify({version:1,hlc:hlc(event.at),operation:event.operation,path,...event.operation==="put"?{sha256:"a".repeat(64),bytes:1,executable:false}:{},base:null})+"\n").join(""));
 for(const event of row.snapshot as Row[])write(`store/v1/snapshots/g1-server/${hlc(-2000)}.json`,JSON.stringify({version:1,hlc:hlc(-2000),manifest:{[path]:{hlc:hlc(event.at),operation:event.operation}},cursors:{}}));
 return root;
}

test("the cases are the closed shape of their schema",()=>{
 const validate=new Ajv({strict:false}).compile(schema);
 expect(validate(fixtures),JSON.stringify(validate.errors)).toBe(true);
});

for(const row of fixtures.cases)test(row.id,()=>{
 const root=scratch(row),events:ProgressEventV1[]=[];
 try{
  const owner={directory:".",manifest:"Cargo.toml",lock:"Cargo.lock",contribution:{schemaVersion:1 as const,members:["crates/alpha"],exclude:[]},memberManifests:["crates/*/Cargo.toml"]};
  const before=readFileSync(join(root,path),"utf8");
  withProgressSinkV1(event=>{events.push(event);},()=>publishSelectedCargoWorkspaceMembershipV1(root,owner,"write",[owner]));
  expect(oracle(row)).toBe(row.added);
  expect((Bun.TOML.parse(readFileSync(join(root,"Cargo.toml"),"utf8")) as {workspace:{members:string[]}}).workspace.members).toEqual(row.added?["crates/alpha","crates/beta"]:["crates/alpha"]);
  expect(existsSync(join(root,path))&&readFileSync(join(root,path),"utf8")===before).toBe(true);
  expect(events.length).toBe(row.line===null?0:1);
  if(row.line!==null)for(const language of ["en","de"] as const)expect(renderProgressV1(events[0]!,language)).toStartWith(fixtures.lines[row.line as "deleted"|"unknown"][language].replace("{path}",path));
 }finally{rmSync(root,{recursive:true,force:true});}
});
