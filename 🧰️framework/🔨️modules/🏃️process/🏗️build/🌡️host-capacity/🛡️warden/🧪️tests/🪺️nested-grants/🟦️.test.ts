import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import windowsBirth from "./windows-birth.json";
import {classifyWardenSubjectsV1,grantedWardenSubjectsV1,type HostWardenRowV1} from "../../🟦️.ts";

const workspace="/ws",bun="/rt/bun",stage=`${bun} ${workspace}/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/🧱️stages/📜️script.ts /tmp/request.json /tmp/result.json`;
const row=(pid:number,parent:number,megabytes:number,command:string):HostWardenRowV1=>({pid,parent,group:1,memoryKilobytes:megabytes*1024,stopped:false,elapsedSeconds:100,start:"s"+pid,command});
const rows=[
 row(1,0,10,"/sbin/launchd"),
 row(10,1,60,`${bun} ./📜️script.ts dev playground bim react prototype`),
 row(11,10,150,`${bun} ${workspace}/📜️script.ts dev playground bim react prototype`),
 row(12,11,900,stage),
 row(13,12,700,`/x/cargo build --manifest-path ${workspace}/Cargo.toml`),
 row(14,13,600,`/x/rustc --crate-name foo ${workspace}/a.rs`),
];
const grant=(id:string,pid:number,reservedMegabytes:number)=>({id,pid,reservedMegabytes,startMs:Date.now()-100_000});
const subjects=classifyWardenSubjectsV1(rows,undefined,{workspaces:[workspace]});
const byPid=(list:readonly {pid:number}[],pid:number)=>list.find(subject=>subject.pid===pid) as {pid:number;kind:string;megabytes:number;grantMegabytes?:number};

test("a playground stage child is a subject of its own and the server subject does not carry its megabytes",()=>{
 expect(byPid(subjects,12).kind).toBe("playground-stage");
 expect(byPid(subjects,11).kind).toBe("script");
 expect(byPid(subjects,11).megabytes).toBe(150);
 expect(byPid(subjects,12).megabytes).toBe(900);
 expect(byPid(subjects,13).kind).toBe("cargo");
 expect(byPid(subjects,14).kind).toBe("local-unit");
});

test("each recorded grant sets its own limit and unbooked descendants inherit the nearest grant",()=>{
 const granted=grantedWardenSubjectsV1(rows,subjects,[grant("root",10,1280),grant("stage",12,1536)],Date.now());
 expect(byPid(granted,11).grantMegabytes).toBe(1280);
 const stageGrant=1536;
 expect(byPid(granted,12).grantMegabytes).toBe(stageGrant);
 expect(byPid(granted,13).grantMegabytes).toBe(stageGrant);
 expect(byPid(granted,14).grantMegabytes).toBe(stageGrant);
 const own=grantedWardenSubjectsV1(rows,subjects,[grant("root",10,1280),grant("stage",12,1536),grant("cargo",13,2048)],Date.now());
 const cargoGrant=2048;
 expect(byPid(own,13).grantMegabytes).toBe(cargoGrant);
 expect(byPid(own,14).grantMegabytes).toBe(cargoGrant);
 expect(byPid(own,12).grantMegabytes).toBe(stageGrant);
});

test("a holder that is no subject carries its tree without the trees of descendants that hold a grant of their own, as an independent recursive query counts",()=>{
 const plain=[row(1,0,10,"/sbin/launchd"),row(20,1,40,"/bin/zsh"),row(21,20,300,"/bin/sleep 1"),row(22,21,500,"/bin/sleep 2"),row(23,20,200,"/bin/sleep 3")];
 const granted=grantedWardenSubjectsV1(plain,[],[grant("outer",20,1000),grant("inner",21,800)],Date.now());
 const database=new Database(":memory:");
 try{
  database.run("create table p(pid integer,parent integer,mb integer,own integer)");
  for(const item of plain)database.run("insert into p values(?,?,?,?)",[item.pid,item.parent,item.memoryKilobytes/1024,item.pid===21?1:0]);
  const count=(pid:number)=>(database.query("with recursive t(pid,mb) as (select pid,mb from p where pid=?1 union all select p.pid,p.mb from p join t on p.parent=t.pid where p.own=0) select sum(mb) as mb from t").get(pid) as {mb:number}).mb;
  expect(byPid(granted,20).megabytes).toBe(count(20));
  expect(byPid(granted,20).megabytes).toBe(240);
  expect(byPid(granted,21).megabytes).toBe(800);
  expect(byPid(granted,21).grantMegabytes).toBe(800);
 }finally{database.close();}
});


test("Windows grants follow exact census process birth, not zero elapsed time",()=>{
 const db=new Database(":memory:");try{for(const entry of windowsBirth){const actual={...row(42,1,128,"bun"),start:"",elapsedSeconds:0,...entry.birth===null?{}:{birthEpochMs:entry.birth}};const oracle=db.query("select ?1 is not null and ?1=?2 as accepted").get(entry.birth,entry.start) as {accepted:number};expect(Boolean(oracle.accepted),entry.name).toBe(entry.expected);const grants=[{id:"windows",pid:42,reservedMegabytes:256,startMs:entry.start}];expect(grantedWardenSubjectsV1([actual],[],grants,100000).some(value=>value.pid===42),entry.name).toBe(entry.expected);}}finally{db.close();}
});
