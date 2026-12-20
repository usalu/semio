import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import {join} from "node:path";

/** 🔗️ Every flag a tool passes to its command is a flag that command accepts in the tool-neutral catalogue. */
const modules=join(import.meta.dir,"../../.."),read=(...path:string[]):any=>JSON.parse(readFileSync(join(modules,...path),"utf8"));
const catalogue=read("📚️library","🏗️build","⚙️operations","🔣️catalog.json"),policy=read("🔌️mcp","🖼️assets","🏗️build-surface.json");

const label=(spec:any)=>[spec.operation,spec.subcommand].filter(Boolean).join(" ");

/** 🧭️ Direct derivation: declared or bound flags minus the catalogue flags of the subcommand, else of the operation. */
function violations(tools:any[]):string[]{
 const result:string[]=[];
 for(const spec of tools){
  const operation=catalogue.operations.find((row:any)=>row.name===spec.operation);
  if(!operation){result.push(`${label(spec)}: unknown operation`);continue;}
  const sub=spec.subcommand?operation.subcommands?.find((row:any)=>row.name===spec.subcommand):undefined;
  if(spec.subcommand&&!sub){result.push(`${label(spec)}: unknown subcommand`);continue;}
  const accepted=new Set<string>(sub?.flags??operation.flags);
  for(const flag of [...(spec.flags??[]),...Object.keys(spec.bind??{})]) if(!accepted.has(flag)) result.push(`${label(spec)}: ${flag}`);
 }
 return result.sort();
}

/** 🧮️ Independent oracle: SQLite JSON tables joined with set difference, sharing no code with the derivation above. */
function oracle(tools:any[]):string[]{
 const db=new Database(":memory:");
 try{
  db.run("create table accepted(op text,sub text,flag text)");
  db.run("create table used(op text,sub text,flag text)");
  const insert=db.prepare("insert into accepted values(?,?,?)");
  for(const op of catalogue.operations){
   for(const flag of op.flags) insert.run(op.name,"",flag);
   for(const sub of op.subcommands??[]) for(const flag of sub.flags??op.flags) insert.run(op.name,sub.name,flag);
  }
  const use=db.prepare("insert into used values(?,?,?)");
  for(const spec of tools) for(const flag of [...(spec.flags??[]),...Object.keys(spec.bind??{})]) use.run(spec.operation,spec.subcommand??"",flag);
  const rows=db.query("select op,sub,flag from used except select op,sub,flag from accepted").all() as {op:string,sub:string,flag:string}[];
  return rows.map(row=>`${row.sub?`${row.op} ${row.sub}`:row.op}: ${row.flag}`).sort();
 }finally{db.close();}
}

test("every tool passes only flags its command accepts",()=>{
 expect(violations(policy.tools)).toEqual([]);
 expect(oracle(policy.tools)).toEqual([]);
});

test("the contract detects an unsupported bound flag",()=>{
 const status=policy.tools.find((spec:any)=>spec.operation==="remote-cache"&&spec.subcommand==="status");
 const faulty=[...policy.tools,{...status,flags:["--json"],bind:{"--json":true}}];
 expect(violations(faulty)).toEqual(["remote-cache status: --json","remote-cache status: --json"]);
 expect(oracle(faulty)).toEqual(["remote-cache status: --json"]);
});

test("structured output is promised only for commands that print JSON",()=>{
 for(const spec of policy.tools.filter((row:any)=>row.bind?.["--json"]===true)){
  const operation=catalogue.operations.find((row:any)=>row.name===spec.operation);
  const row=catalogue.flags.find((flag:any)=>flag.name==="--json");
  expect(row.operations).toContain(operation.name);
 }
});
