import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {fileURLToPath} from "node:url";
import policy from "../../../🔣️policy.json";
import schema from "../🧬️schema/🔣️.json";
import fixture from "./🧫️fixtures/🔣️.json";
import {mkdirSync,mkdtempSync,rmSync,statSync,statfsSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {repositoryPartitionHeadroomPlanV1} from "../../../🟦️.ts";
import {ElasticHeadroomRefusedErrorV1,ElasticHeadroomShortfallErrorV1,elasticHeadroomPlanV1,renderElasticHeadroomRefusalV1,type ElasticHeadroomReasonV1} from "../🟦️.ts";

const oracle=fileURLToPath(new URL("./🐍️oracle/🐍️.py",import.meta.url)),rule=policy.elastic.graph,answer=(rows:unknown[])=>{const result=spawnSync("python3",["-I",oracle],{input:JSON.stringify(rows),encoding:"utf8",maxBuffer:1<<24});expect(result.status,result.stderr).toBe(0);return JSON.parse(result.stdout) as Record<string,unknown>[];};
const plain=(value:object)=>JSON.parse(JSON.stringify(value)) as Record<string,unknown>;

test("every fixture case is decided as written and as the independent model decides",()=>{
 const model=answer(fixture.cases.map(row=>({rule:fixture.rule,facts:row.facts})));
 fixture.cases.forEach((row,index)=>{
  const actual=plain(elasticHeadroomPlanV1(fixture.rule,row.facts as never));
  expect(actual,row.id).toEqual(plain(row.expected));
  const{hostFreeBytes:_,...expected}=actual;expect(model[index],row.id).toEqual(expected);
 });
});

test("the live refusal of the graph image grows instead of refusing while the host has 87 GiB free",()=>{
 const live=fixture.cases.find(row=>row.id==="liveGraph")!,plan=elasticHeadroomPlanV1(rule,live.facts as never);
 expect(plan.kind).toBe("grow");
 if(plan.kind==="grow"){expect(plan.targetBytes+1048576).toBeLessThanOrEqual(rule.maximumBytes);expect(plan.addedBytes).toBeGreaterThanOrEqual(plan.needBytes);}
});

test("a request is never refused while the host can give the missing bytes and the image may grow",()=>{
 const cases: {rule:typeof rule;facts:{availableBytes:number;requiredBytes:number;imageBytes:number;hostFreeBytes:number;allocatedBytes:number}}[]=[];
 for(const hostGiB of[30,40,64,128,512])for(const required of[1,2,2.5])for(const available of[0,0.5,0.96,1.9])cases.push({rule,facts:{availableBytes:available*2**30,requiredBytes:required*2**30,imageBytes:3*2**30-1048576,hostFreeBytes:hostGiB*2**30,allocatedBytes:2*2**30}});
 const model=answer(cases);
 cases.forEach(({facts},index)=>{
  const plan=elasticHeadroomPlanV1(rule,facts);
  expect(model[index]!.kind,JSON.stringify(facts)).toBe(plan.kind);
  if(plan.kind==="refuse")expect(plan.reason).not.toBe("host-unknown");
  if(plan.kind==="grow")expect(facts.hostFreeBytes+facts.allocatedBytes-(plan.targetBytes+1048576)).toBeGreaterThanOrEqual(rule.growHostFreeFloorBytes);
 });
});

test("every refusal names the free bytes of the host and the image maximum in English and German",()=>{
 const values={partition:"graph",availableBytes:1027203072,requiredBytes:1073741824,hostFreeBytes:20*2**30,imageMaximumBytes:rule.maximumBytes};
 expect(Object.keys(schema.definitions.Messages.const).sort()).toEqual([...schema.definitions.Reason.enum].sort());
 for(const reason of Object.keys(schema.definitions.Messages.const) as ElasticHeadroomReasonV1[]){
  const error=new ElasticHeadroomRefusedErrorV1(reason,values),text=renderElasticHeadroomRefusalV1(reason,values);
  for(const language of["en","de"]as const){expect(text[language]).toContain(String(values.hostFreeBytes));expect(text[language]).toContain(String(values.imageMaximumBytes));expect(text[language]).not.toContain("{");expect(error.message).toContain(text[language]);}
  expect(text.en).not.toBe(text.de);expect(error.code).toBe("elastic-headroom-refused");
 }
 expect(new ElasticHeadroomRefusedErrorV1("host-unknown",{...values,hostFreeBytes:undefined}).en).toContain("unknown");
});

test("every localized message matches the independent formatter for the shared inputs",()=>{
 const reasons=Object.keys(schema.definitions.Messages.const) as ElasticHeadroomReasonV1[];
 const input=fixture.localization.flatMap(values=>reasons.map(reason=>({messages:schema.definitions.Messages.const[reason],values})));
 const result=spawnSync("python3",["-I","-X","utf8","-c","import json,sys; rows=json.load(sys.stdin); print(json.dumps([{lang:text.format(**{k:(\"unknown\" if v is None else v) for k,v in row[\"values\"].items()}) for lang,text in row[\"messages\"].items()} for row in rows]))"],{input:JSON.stringify(input),encoding:"utf8"});
 expect(result.status,result.stderr).toBe(0);
 const expected=JSON.parse(result.stdout) as {en:string;de:string}[];
 input.forEach((row,index)=>{const reason=reasons[index%reasons.length]!;expect(renderElasticHeadroomRefusalV1(reason,{...row.values,hostFreeBytes:row.values.hostFreeBytes??undefined})).toEqual(expected[index]);});
});

test("the shortfall signal carries what the gate saw",()=>{
 const error=new ElasticHeadroomShortfallErrorV1("graph",1073741824,1027203072);
 expect([error.code,error.partition,error.requiredBytes,error.availableBytes]).toEqual(["elastic-headroom-shortfall","graph",1073741824,1027203072]);
});

test("the partition wrapper plans from the receipt and the live host, and refuses an image without a receipt",()=>{
 const workspace=mkdtempSync(join(tmpdir(),"headroom-")),directory=join(workspace,".cache/b/g");
 try{
  mkdirSync(directory,{recursive:true});
  const missing=repositoryPartitionHeadroomPlanV1(workspace,"graph",1027203072,1073741824);
  expect(missing.kind==="refuse"&&missing.reason).toBe("image-unknown");
  writeFileSync(join(directory,"image.json"),JSON.stringify({maximumPhysicalBytes:3221225472,filesystemBytes:3220176896}));writeFileSync(join(directory,"fixed.dmg"),"");
  const host=statfsSync(join(workspace,".cache/b")),plan=repositoryPartitionHeadroomPlanV1(workspace,"graph",1027203072,1073741824),expected=elasticHeadroomPlanV1(rule,{availableBytes:1027203072,requiredBytes:1073741824,imageBytes:3220176896,hostFreeBytes:host.bavail*host.bsize,allocatedBytes:statSync(join(directory,"fixed.dmg")).blocks*512});
  expect(plan.kind).toBe(expected.kind);expect(plan.kind==="grow"?plan.targetBytes:0).toBe(expected.kind==="grow"?expected.targetBytes:0);
  expect(repositoryPartitionHeadroomPlanV1(workspace,"graph",1073741824,1073741824).kind).toBe("admit");
 }finally{rmSync(workspace,{recursive:true,force:true});}
});
