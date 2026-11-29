import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join,sep} from "node:path";
import {rustAggregatesV1,rustHotTypesV1,rustTokensV1} from "../../🧾️rust-source/🟦️.ts";

const parts=import.meta.dir.split(sep),root=parts.slice(0,parts.indexOf("🧰️framework")).join(sep);
const table=JSON.parse(readFileSync(join(root,"🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/✨️derive/🧪️tests/🔬️retire-cold/🔣️.json"),"utf8")) as {hotValues:string[];keywords:string[];cases:{name:string;source:string;found:string[]}[]};
const python=(mode:string,cases:unknown):unknown=>{
 const directory=mkdtempSync(join(tmpdir(),"semio-limits-py-"));
 try{writeFileSync(join(directory,"c.json"),JSON.stringify(cases));const run=spawnSync("python3",["-I",join(import.meta.dir,"..","🐍️rust.py"),mode,join(directory,"c.json")],{encoding:"utf8"});expect(run.status,run.stderr).toBe(0);return JSON.parse(run.stdout);}
 finally{rmSync(directory,{recursive:true,force:true});}
};

test("hot values are found in type positions exactly as the table says, the table the derive's own Rust test reads (oracle: Python)",()=>{
 const expected=python("hot",table.cases.map(one=>({source:one.source,hotValues:table.hotValues,keywords:table.keywords}))) as string[][];
 table.cases.forEach((one,at)=>{
  const found=[...rustHotTypesV1(rustTokensV1(one.source),new Set(table.hotValues),table.keywords)].sort();
  expect(found,one.name).toEqual(one.found);
  expect(expected[at],one.name).toEqual(one.found);
 });
});

const AGGREGATES=[
 "#[derive(Debug, dsl::Mutations)]\n#[mutations(snapshot = S, diff = D, schema = \"x.y\", retire_cold = retire_x)]\npub enum A {\n /// doc\n One(One),\n #[serde(skip)] Two(Two<u8, u8>),\n}",
 "#[derive(Mutations)]\nstruct B { a: u8 }",
 "enum NoDerive { A(A) }",
 "#[derive(Mutations)] #[mutations(schema = \"a)b,c\", snapshot = S)] pub(crate) enum C { X(X), Y(Y) }\n#[derive(Clone)]\nenum Other { A }\n#[derive(dsl::Mutations)]\n// between\n#[mutations(group)]\nenum G { A(A) }",
 "/* #[derive(Mutations)] enum Hidden { A } */ const S: &str = \"#[derive(Mutations)] enum Text { A }\";",
 "#[derive(Mutations)]\n#[mutations(grouped, snapshot = S, diff = D, schema = \"s\", reference = R)]\nenum Root { One(One), Two(Two) }",
];

test("aggregates are read with their mutations keys and variants as an independent tokenizer reads them, comments and strings hide nothing real",()=>{
 const cases=AGGREGATES.map(source=>({source,derive:"Mutations",attribute:"mutations"})),expected=python("aggregates",cases) as {name:string;kind:string;keys:string[];variants:string[]}[][];
 AGGREGATES.forEach((source,at)=>{
  const found=rustAggregatesV1(rustTokensV1(source),"Mutations","mutations").map(one=>({name:one.name,kind:one.kind,keys:[...one.keys],variants:one.variants.map(variant=>variant.name)}));
  expect(found,source).toEqual(expected[at]!);
 });
 const first=rustAggregatesV1(rustTokensV1(AGGREGATES[0]!),"Mutations","mutations")[0]!;
 expect(first.keys).toEqual(["snapshot","diff","schema","retire_cold"]);expect(first.values.retire_cold).toBe("retire_x");expect(first.values.schema).toBe("\"x.y\"");
 expect(first.variants.map(variant=>[variant.name,variant.line])).toEqual([["One",5],["Two",6]]);
 expect(rustAggregatesV1(rustTokensV1(AGGREGATES[3]!),"Mutations","mutations").map(one=>[one.name,one.keys.join("+")])).toEqual([["C","schema+snapshot"],["G","group"]]);
 expect(rustAggregatesV1(rustTokensV1(AGGREGATES[4]!),"Mutations","mutations")).toEqual([]);
});
