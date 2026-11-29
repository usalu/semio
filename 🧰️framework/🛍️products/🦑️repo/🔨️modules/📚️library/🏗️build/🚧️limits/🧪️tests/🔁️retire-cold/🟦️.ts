import {expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join,sep} from "node:path";
import {limitsCheckV1,limitsFormatV1,validateLimitsReportV1,type LimitsFindingRowV1} from "../../🟦️.ts";
import {deriveContractV1} from "../../🔁️retire-cold/🟦️.ts";

const parts=import.meta.dir.split(sep),repo=parts.slice(0,parts.indexOf("🧰️framework")).join(sep),contract=deriveContractV1(repo)!;
const scratch=(run:(directory:string)=>void|Promise<void>)=>async()=>{const directory=mkdtempSync(join(tmpdir(),"semio-derive-"));try{await run(directory);}finally{rmSync(directory,{recursive:true,force:true});}};
const write=(directory:string,file:string,text:string)=>{mkdirSync(dirname(join(directory,file)),{recursive:true});writeFileSync(join(directory,file),text);};
const FULL='snapshot = S, diff = D, schema = "s"';
const aggregate=(name:string,attributes:string,variants:readonly string[]=["One"],kind="enum")=>`#[derive(dsl::Mutations)]\n#[mutations(${attributes})]\npub ${kind} ${name} {\n${variants.map(variant=>` ${variant}(${variant}),`).join("\n")}\n}\n`;
const findings=(directory:string,paths:readonly string[])=>limitsCheckV1(directory,paths,{contract,telemetry:join(directory,"none")}).rows.filter((row):row is LimitsFindingRowV1=>row.kind==="derive").map(row=>[row.item,row.code]).sort((a,b)=>a.join()<b.join()?-1:1);

test("the contract the derive reads is the contract the check reads: the setting, the hot values and the leaf-free folders",()=>{
 expect(contract).toMatchObject({version:1,setting:"retire_cold",aggregateSource:"🦀️.rs"});
 expect(contract.hotValues).toEqual(["Dictionary","OrderedMap","ColdOwner"]);
 for(const row of Object.values(JSON.parse(readFileSync(join(repo,"🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/✨️derive/🧬️schema/🔣️retire-cold.json"),"utf8")).messages as Record<string,{en:string;de:string}>)){
  const names=(text:string)=>[...text.matchAll(/\{(\w+)\}/gu)].map(match=>match[1]).sort().join();expect(names(row.en)).toBe(names(row.de));
 }
});

test("one pass lists every type that owns a hot value without the setting and every attribute the derive would refuse, and nothing that is fine",scratch(directory=>{
 write(directory,"hot/🦀️.rs",aggregate("Hot",FULL,["One","Two"]));
 write(directory,"hot/one/🦀️.rs","pub struct One { pub rows: semio::Dictionary }\n");
 write(directory,"hot/two/🦀️.rs","pub struct Two(pub OrderedMap<u8, u8>);\n");
 write(directory,"cold/🦀️.rs",aggregate("Cold",FULL+", retire_cold = retire_cold"));write(directory,"cold/one/🦀️.rs","pub struct One { pub d: Dictionary }\n");
 write(directory,"body/🦀️.rs",aggregate("Body",FULL));write(directory,"body/one/🦀️.rs","pub fn make() -> usize { let d = Dictionary::new(); d.len() }\npub struct One;\n");
 write(directory,"tests/🦀️.rs",aggregate("Tests",FULL));write(directory,"tests/🧪️tests/🦀️.rs","pub struct Probe { d: Dictionary }\n");
 write(directory,"bad/🦀️.rs",aggregate("NoSchema","snapshot = S, diff = D")+aggregate("HalfReference",FULL+", reference = R")+aggregate("Both",FULL+", group, grouped")+aggregate("Root",FULL+", grouped, retire_cold = x, retained")+aggregate("Struct",FULL,["One"],"struct"));
 expect(findings(directory,["hot","cold","body","tests","bad"])).toEqual([["Both","exclusive"],["Hot","retire-cold-missing"],["HalfReference","reference-pair"],["NoSchema","attribute-missing"],["Root","grouped-conflict"],["Struct","enum-only"]].sort((a,b)=>a.join()<b.join()?-1:1));
 const report=limitsCheckV1(directory,["hot"],{contract,telemetry:join(directory,"none")});
 expect(validateLimitsReportV1(report)).toEqual([]);
 const [row]=report.rows as readonly LimitsFindingRowV1[];
 expect(row).toMatchObject({kind:"derive",code:"retire-cold-missing",file:"hot/🦀️.rs",item:"Hot",line:3,detail:{setting:"retire_cold",leaves:"one, two",values:"Dictionary, OrderedMap"}});
 const english=limitsFormatV1(report,"en").join("\n"),german=limitsFormatV1(report,"de").join("\n");
 expect(english).toContain("OVER hot/🦀️.rs:3: Hot - the leaves one, two own hot values (Dictionary, OrderedMap) but #[mutations(retire_cold = <fn(Self)>)] is missing");
 expect(german).toContain("DARÜBER hot/🦀️.rs:3: Hot - die Blätter one, two besitzen heiße Werte (Dictionary, OrderedMap)");expect(german).not.toContain("is missing");
}));

test("editing a leaf alone finds its aggregate above it, and fixing the aggregate clears the finding",scratch(directory=>{
 write(directory,"agg/🦀️.rs",aggregate("Hot",FULL));write(directory,"agg/leaf/🦀️.rs","pub struct One { pub d: Dictionary }\n");
 expect(findings(directory,["agg/leaf/🦀️.rs"])).toEqual([["Hot","retire-cold-missing"]]);
 write(directory,"agg/🦀️.rs",aggregate("Hot",FULL+", retire_cold = retire_hot"));
 expect(findings(directory,["agg/leaf/🦀️.rs"])).toEqual([]);
 write(directory,"agg/🦀️.rs",aggregate("Root",FULL+", grouped"));
 expect(findings(directory,["agg"])).toEqual([]);
}));

test("without the derive contract in the tree the check stays silent about hot values and still reports the refusals of the derive",scratch(directory=>{
 write(directory,"agg/🦀️.rs",aggregate("Hot","snapshot = S"));write(directory,"agg/leaf/🦀️.rs","pub struct One { pub d: Dictionary }\n");
 expect(limitsCheckV1(directory,["agg"],{telemetry:join(directory,"none")}).rows.filter(row=>row.kind==="derive").map(row=>row.kind==="derive"?row.code:"")).toEqual(["attribute-missing"]);
}));
