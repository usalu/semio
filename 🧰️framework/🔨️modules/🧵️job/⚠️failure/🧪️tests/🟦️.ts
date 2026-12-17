import {test} from "bun:test";
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import Ajv from "ajv";
import {applyPatch} from "fast-json-patch";
import {Database} from "bun:sqlite";
import type {IntrinsicValue} from "@semio-tech/value-ts/schema/intrinsic";
import type {ValueRefusalKind,ValueErrorRetainedProgress} from "../../../🌱️value/📦️packages/🟦️typescript/⚠️refusal/🟦️.ts";

/** 📦️ Neutral admission rows preserve the whole domain source using an independent patch oracle. */
test("original domain failure admits only its whole physical frame",()=>{
 const base=resolve(import.meta.dirname,".."),corpus=JSON.parse(readFileSync(resolve(import.meta.dirname,"🧫️fixtures/📦️domain.json"),"utf8")),schema=JSON.parse(readFileSync(resolve(base,"🧬️schema/📦️domain.json"),"utf8")),validate=new Ajv({strict:true}).compile(schema);assert.equal(validate(corpus),true,JSON.stringify(validate.errors));
 for(const row of corpus.cases){const prepared=row.items===1&&row.capacity>0&&row.depth>0,initial={source:corpus.domain,reservation:null};const observed=applyPatch(initial,prepared?[{op:"replace",path:"/reservation",value:{original:null}}]:[],true,false).newDocument;assert.equal(prepared,row.prepare);assert.deepEqual(observed.source,corpus.domain);assert.equal(observed.reservation!==null,row.prepare);assert.equal(BigInt(corpus.domain.operand),9007199254740993n);}
});

/** 🧬️ The actual canonical transport borrows exact domain integers and octets with independent SQLite evidence. */
test("original domain fault transport preserves intrinsic source and separate receipts",async()=>{
 const {faultFromOriginalTurnFailure}=await import("../🟦️.ts"),{ValueError}=await import("../../../🌱️value/📦️packages/🟦️typescript/⚠️refusal/🟦️.ts"),corpus=JSON.parse(readFileSync(resolve(import.meta.dirname,"🧫️fixtures/📦️domain.json"),"utf8")),bytes=Uint8Array.of(0,255,3,128),operand=BigInt(corpus.domain.operand);
 const original:Extract<IntrinsicValue,{kind:"object"}>={kind:"object",members:[{name:"operand",value:{kind:"unsigned",value:operand}},{name:"bytes",value:{kind:"bytes",value:bytes}}]},primary={code:corpus.domain.code as string,message:corpus.domain.message as string,retainedProgress:corpus.domain.retainedProgress as ValueErrorRetainedProgress,original};
 const secondary=new ValueError("workLimit","Original receipt 源").withRetainedProgress({copiedItems:2,copiedBytes:5,retainedCapacityBytes:13,releasedBytes:17}),observed=faultFromOriginalTurnFailure({effects:primary.retainedProgress,primary:{kind:"domain",domain:primary},receiptRefusal:secondary});
 assert.equal(observed.domain,original);assert.equal(observed.retainedProgress,primary.retainedProgress);assert.equal(observed.code,primary.code);assert.equal(observed.message,primary.message);assert.equal(observed.causes?.[0]?.retainedProgress,secondary.retainedProgress);assert.equal(observed.domain?.members[1]?.value,original.members[1]?.value);
 const db=new Database(":memory:",{safeIntegers:true});try{const row=db.query("SELECT ? AS operand, ? AS bytes").get(operand,bytes) as {operand:bigint;bytes:Uint8Array};assert.equal(row.operand,9007199254740993n);assert.deepEqual([...row.bytes],[...bytes]);}finally{db.close()}
});

/** 🧯️ Independent original failure accounting preserves semantic and receipt causes without cloning. */
test("original turn failure retains primary and receipt refusal",()=>{
 const base=resolve(import.meta.dirname,".."),repo=resolve(base,"../../../.."),read=(path:string|URL)=>JSON.parse(readFileSync(path,"utf8")),ajv=new Ajv({strict:true,allErrors:true});
 ajv.addSchema(read(valueOrderedRetirementSchemaUrl));
 ajv.addSchema(read(resolve(import.meta.dirname,"../../../🌱️value/🎟️control/🧬️contract/🛂️allocation/🧬️schema/🔣️.json")));
 ajv.addSchema(read(cloneWireProgressSchemaUrl),"flow.original-retained-progress");
 const corpus=read(resolve(base,"🧪️tests/🧫️fixtures/🔣️.json")),validate=ajv.compile(read(resolve(base,"🧬️schema/🔣️.json")));assert.equal(validate(corpus),true,JSON.stringify(validate.errors));const mixed=structuredClone(corpus);mixed.receivingComposite.allocationFailure.progress.priorAdmittedBytes=1;assert.equal(validate(mixed),false);let checks=2;
 for(const key of Object.keys(corpus)){const malformed={...corpus};delete malformed[key];assert.equal(validate(malformed),false);checks++;}assert.equal(validate({...corpus,alternateFailure:true}),false);checks++;
 for(const row of corpus.cases){const progress=row.primary.retainedProgress,excess=progress.copiedItems>row.grant.maximumItems||progress.copiedBytes>row.grant.maximumCopyBytes||progress.retainedCapacityBytes>row.grant.maximumCapacityBytes||progress.releasedBytes>row.grant.maximumReleaseBytes;const observed=applyPatch({primary:row.primary,receiptRefusal:null,recorded:{copiedItems:0,copiedBytes:0,retainedCapacityBytes:0,releasedBytes:0}},[{op:"replace",path:"/recorded",value:progress},{op:"replace",path:"/receiptRefusal",value:excess?"invariantViolated":null}],true,false).newDocument;assert.deepEqual(observed.primary,row.primary);assert.deepEqual(observed.recorded,progress);assert.equal(observed.receiptRefusal,row.expectedReceiptKind);assert.deepEqual([...Buffer.from(row.primary.message)],[...new TextEncoder().encode(row.primary.message)]);checks+=4;}
});

/** 📬️ Canonical fault transport preserves both complete causes and distinct actual receipts. */
test("original turn failure projects both distinct receipts on normal fault wire",async()=>{
 const diagnostic=await import("../🟦️.ts"),{ValueError}=await import("../../../🌱️value/📦️packages/🟦️typescript/⚠️refusal/🟦️.ts");
 const original=JSON.parse(readFileSync(resolve(import.meta.dirname,"🧫️fixtures/🔣️.json"),"utf8")).wire,primary=new ValueError(original.primary.kind,original.primary.message).withRetainedProgress(original.primary.retainedProgress),secondary=new ValueError(original.receiptRefusal.kind,original.receiptRefusal.message).withRetainedProgress(original.receiptRefusal.retainedProgress);
 const pair={effects:primary.retainedProgress,primary:{kind:"value" as const,value:primary},receiptRefusal:secondary},fault=diagnostic.faultFromOriginalTurnFailure(pair),wire=JSON.parse(JSON.stringify(fault));assert.equal(fault.retainedProgress,primary.retainedProgress);assert.equal(fault.causes?.[0]?.retainedProgress,secondary.retainedProgress);assert.deepEqual(wire.causes,[{message:secondary.message,code:secondary.kind,retainedProgress:secondary.retainedProgress}]);assert.equal(wire.message,primary.message);assert.equal(wire.code,primary.kind);
 const schema=JSON.parse(readFileSync(diagnosticControlledSchemaUrl,"utf8")),valueSchema=JSON.parse(readFileSync(valueRefusalSchemaUrl,"utf8"));const validate=new Ajv({strict:true}).addSchema(valueSchema).compile(schema);assert.equal(validate(wire),true,JSON.stringify(validate.errors));
});

/** 🧳️ A complete application diagnostic and its own causes survive the normal fault projection. */
test("original diagnostic primary preserves every canonical field and receipt cause",async()=>{
 const {faultFromOriginalTurnFailure}=await import("../🟦️.ts"),{ValueError}=await import("../../../🌱️value/📦️packages/🟦️typescript/⚠️refusal/🟦️.ts");
 const original=JSON.parse(readFileSync(resolve(import.meta.dirname,"🧫️fixtures/🔣️.json"),"utf8")).faultWire,primary=original.primary,secondary=new ValueError(original.receiptRefusal.kind,original.receiptRefusal.message).withRetainedProgress(original.receiptRefusal.retainedProgress);
 assert.equal(faultFromOriginalTurnFailure({effects:primary.retainedProgress,primary:{kind:"fault",fault:primary}}),primary);
 const observed=faultFromOriginalTurnFailure({effects:primary.retainedProgress,primary:{kind:"fault",fault:primary},receiptRefusal:secondary});
 const expected=applyPatch(primary,[{op:"add",path:"/causes/-",value:{message:secondary.message,code:secondary.kind,retainedProgress:secondary.retainedProgress}}],true,false).newDocument;
 assert.deepEqual(observed,expected);assert.equal(observed.scope,primary.scope);assert.equal(observed.span,primary.span);assert.equal(observed.source,primary.source);assert.equal(observed.params,primary.params);assert.equal(observed.causes?.[0],primary.causes[0]);assert.equal(observed.retainedProgress,primary.retainedProgress);assert.equal(observed.causes?.[1]?.retainedProgress,secondary.retainedProgress);
 const schema=JSON.parse(readFileSync(diagnosticControlledSchemaUrl,"utf8"));const validate=new Ajv({strict:true}).compile(schema);assert.equal(validate(observed),true,JSON.stringify(validate.errors));
});

/** 🪢️ The separate context refusal joins both complete original causes on the canonical wire. */
test("original failure wire retains independent context and receipt refusals",async()=>{
 const {faultFromOriginalTurnFailure}=await import("../🟦️.ts"),{ValueError}=await import("../../../🌱️value/📦️packages/🟦️typescript/⚠️refusal/🟦️.ts");
 const original=JSON.parse(readFileSync(resolve(import.meta.dirname,"🧫️fixtures/🔣️.json"),"utf8")).contextWire,make=(row:{kind:ValueRefusalKind;message:string;retainedProgress:ValueErrorRetainedProgress})=>new ValueError(row.kind,row.message).withRetainedProgress(row.retainedProgress),receipt=make(original.receiptRefusal),context=make(original.contextRefusal),primary=original.primary;
 const observed=faultFromOriginalTurnFailure({effects:primary.retainedProgress,primary:{kind:"fault",fault:primary},receiptRefusal:receipt,contextRefusal:context});
 const expected=applyPatch(primary,[receipt,context].map(cause=>({op:"add" as const,path:"/causes/-",value:{message:cause.message,code:cause.kind,retainedProgress:cause.retainedProgress}})),true,false).newDocument;
 assert.deepEqual(observed,expected);assert.equal(observed.scope,primary.scope);assert.equal(observed.source,primary.source);assert.equal(observed.causes?.[1]?.retainedProgress,receipt.retainedProgress);assert.equal(observed.causes?.[2]?.retainedProgress,context.retainedProgress);
 const only=faultFromOriginalTurnFailure({effects:primary.retainedProgress,primary:{kind:"fault",fault:primary},contextRefusal:context});assert.equal(only.causes?.at(-1)?.message,context.message);
});

import "../📦️domain/🤝️closure/🧪️tests/🟦️.ts";
import { diagnosticControlledSchemaUrl } from "@semio-tech/framework-diagnostic-ts/testing/fixtures";
import { valueRefusalSchemaUrl } from "@semio-tech/value-ts/testing/fixtures";
import { valueOrderedRetirementSchemaUrl, cloneWireProgressSchemaUrl } from "@semio-tech/value-ts/testing/fixtures";

/** ♻️ The canonical transport preserves nested retirement roles and all independent outer refusals. */
test("original retirement transport retains every nested role and enclosing refusal",async()=>{
 const {faultFromOriginalTurnFailure}=await import("../🟦️.ts"),{ValueError}=await import("../../../🌱️value/📦️packages/🟦️typescript/⚠️refusal/🟦️.ts");
 const law=JSON.parse(readFileSync(resolve(import.meta.dirname,"🧫️fixtures/retirement.json"),"utf8")),schema=JSON.parse(readFileSync(resolve(import.meta.dirname,"🧫️fixtures/retirement.schema.json"),"utf8"));assert.equal(new Ajv({strict:true}).compile(schema)(law),true);
 const value=(row:typeof law.outer.receiptRefusal)=>new ValueError(row.kind,row.message).withRetainedProgress(row.retainedProgress);
 const source=(row:typeof law.retirement):import("../🟦️.ts").OriginalRetirementFailure=>({primary:row.primary&&value(row.primary),workRefusal:row.workRefusal&&value(row.workRefusal),receiptRefusal:row.receiptRefusal&&value(row.receiptRefusal),allocationRefusal:row.allocationRefusal&&value(row.allocationRefusal),child:row.child&&source(row.child),progressOverride:row.progressOverride,retainedProgress:row.retainedProgress});
 const original=source(law.retirement),receipt=value(law.outer.receiptRefusal),context=value(law.outer.contextRefusal),work=value(law.outer.workRefusal),fault=faultFromOriginalTurnFailure({effects:law.effects,primary:{kind:"retirement",retirement:original},receiptRefusal:receipt,contextRefusal:context,workRefusal:work});
 assert.equal(fault.code,"original.retirement");assert.equal(fault.message,original.primary!.message);assert.equal(fault.retainedProgress,law.effects);assert.deepEqual(fault.causes?.map(cause=>cause.message),[receipt.message,context.message,work.message]);assert.equal(original.primary!.retainedProgress,law.retirement.primary.retainedProgress);assert.equal(original.child!.retainedProgress,law.retirement.child.retainedProgress);
 const members=(fault.domain as Extract<IntrinsicValue,{kind:"object"}>).members;assert.deepEqual(members.map(member=>member.name),[...law.roles,"child","progressOverride","retainedProgress"]);
 for(const [index,name]of law.roles.entries()){const cause=original[name as "primary"|"workRefusal"|"receiptRefusal"|"allocationRefusal"]!,node=members[index]!.value as Extract<IntrinsicValue,{kind:"object"}>;assert.deepEqual(node.members.slice(0,2).map(member=>member.value),[{kind:"text",value:cause.kind},{kind:"text",value:cause.message}]);}
 const child=members[4]!.value as Extract<IntrinsicValue,{kind:"object"}>;assert.deepEqual(child.members.map(member=>member.name),[...law.roles,"progressOverride","retainedProgress"]);assert.deepEqual((child.members[0]!.value as Extract<IntrinsicValue,{kind:"object"}>).members[1]!.value,{kind:"text",value:original.child!.primary!.message});assert.deepEqual(child.members[4]!.value,{kind:"null"});
 const combined=faultFromOriginalTurnFailure({effects:law.effects,primary:{kind:"retirementReceiving",retirementReceiving:{retirement:original,receivingPrimary:receipt,receivingEffects:law.outer.receiptRefusal.retainedProgress,receivingReceiptRefusal:receipt,receivingContextRefusal:context,receivingWorkRefusal:work}}});assert.equal(combined.code,"original.retirementReceiving");assert.deepEqual((combined.domain as Extract<IntrinsicValue,{kind:"object"}>).members.map(member=>member.name),["retirement","receivingPrimary","receivingEffects","receivingReceiptRefusal","receivingContextRefusal","receivingWorkRefusal"]);assert.equal(combined.retainedProgress,law.effects);
 const db=new Database(":memory:");try{const row=db.query("SELECT json_extract(?, '$.retirement.primary.message') AS primaryCause, json_extract(?, '$.retirement.child.receiptRefusal.message') AS childReceipt, json_extract(?, '$.outer.workRefusal.message') AS outerWork").get(...Array(3).fill(JSON.stringify(law)));assert.deepEqual(row,{primaryCause:original.primary!.message,childReceipt:original.child!.receiptRefusal!.message,outerWork:work.message});}finally{db.close();}
});

/** 🛬️ Every original receiving role survives transport alongside both enclosing refusals. */
test("original receiving keeps all five simultaneous causes and actual effects",async()=>{
 const {faultFromOriginalTurnFailure}=await import("../🟦️.ts"),{ValueError}=await import("../../../🌱️value/📦️packages/🟦️typescript/⚠️refusal/🟦️.ts");
 const wire=JSON.parse(readFileSync(resolve(import.meta.dirname,"🧫️fixtures/🔣️.json"),"utf8")).receivingWire;
  const make=(row:{kind:ValueRefusalKind;message:string;retainedProgress:ValueErrorRetainedProgress})=>new ValueError(row.kind,row.message).withRetainedProgress(row.retainedProgress),original=wire.primary.original,primary=make(original.primary),quoteRefusal=make(original.quoteRefusal),allocationRefusal=make(original.allocationRefusal),workRefusal=make(original.workRefusal),receipt=make(wire.receiptRefusal),context=make(wire.contextRefusal);
  const retirementFailure={workRefusal:make(original.retirementFailure.workRefusal),progressOverride:original.retirementFailure.progressOverride,retainedProgress:original.retirementFailure.retainedProgress};
  const fault=faultFromOriginalTurnFailure({effects:original.retainedProgress,primary:{kind:"receiving",receiving:{primary,quoteRefusal,allocationRefusal,workRefusal,retirementFailure,retainedProgress:original.retainedProgress}},receiptRefusal:receipt,contextRefusal:context});
  assert.equal(fault.retainedProgress,original.retainedProgress);assert.equal(fault.message,primary.message);assert.deepEqual(fault.domain?.members.map(member=>member.name),["primary","quoteRefusal","allocationRefusal","workRefusal","retirementFailure","retainedProgress"]);
  for(const [index,cause]of [primary,quoteRefusal,allocationRefusal,workRefusal].entries()){const member:IntrinsicValue|undefined=fault.domain?.members[index]?.value;assert(member?.kind==="object");assert.deepEqual(member.members.slice(0,2).map(field=>field.value),[{kind:"text",value:cause.kind},{kind:"text",value:cause.message}]);}
 assert.deepEqual(fault.causes?.map(cause=>cause.message),[receipt.message,context.message]);assert.equal(fault.causes?.[0]?.retainedProgress,receipt.retainedProgress);assert.equal(fault.causes?.[1]?.retainedProgress,context.retainedProgress);
  const nested=fault.domain?.members[4]?.value;assert(nested?.kind==="object");assert.equal(nested.members[0]?.name,"workRefusal");assert.deepEqual((nested.members[0]?.value as Extract<IntrinsicValue,{kind:"object"}>).members[1]?.value,{kind:"text",value:retirementFailure.workRefusal.message});
  const db=new Database(":memory:");try{const row=db.query("SELECT json_extract(?, '$.primary.original.primary.message') AS semantic, json_extract(?, '$.primary.original.quoteRefusal.message') AS quote, json_extract(?, '$.primary.original.allocationRefusal.message') AS allocation, json_extract(?, '$.primary.original.workRefusal.message') AS work, json_extract(?, '$.primary.original.retirementFailure.workRefusal.message') AS retirement").get(...Array(5).fill(JSON.stringify(wire))) as {semantic:string;quote:string;allocation:string;work:string;retirement:string};assert.deepEqual([row.semantic,row.quote,row.allocation,row.work,row.retirement],[primary.message,quoteRefusal.message,allocationRefusal.message,workRefusal.message,retirementFailure.workRefusal.message]);}finally{db.close()}
});

/** 🧾️ A complete turn span stays independent of its last primary and both enclosing refusal owners. */
test("original turn effect span preserves last semantic receipt and cumulative accounting",async()=>{
 const {faultFromOriginalTurnFailure}=await import("../🟦️.ts"),{ValueError}=await import("../../../🌱️value/📦️packages/🟦️typescript/⚠️refusal/🟦️.ts"),law=JSON.parse(readFileSync(resolve(import.meta.dirname,"🧫️fixtures/🔣️.json"),"utf8")).effectSpan;
 const primary=new ValueError("invalidValue",law.primary).withRetainedProgress(law.last),receipt=new ValueError("invariantViolated",law.receipt),context=new ValueError("workLimit",law.context),failure={effects:law.whole,primary:{kind:"value" as const,value:primary},receiptRefusal:receipt,contextRefusal:context};
 const db=new Database(":memory:");try{for(const key of Object.keys(law.whole)){const row=db.query("SELECT ? + ? AS whole, ? - ? AS unposted").get(law.prior[key],law.last[key],law.whole[key],law.whole[key])as{whole:number;unposted:number};assert.equal(row.whole,law.whole[key]);assert.equal(row.unposted,0)}}finally{db.close()}
 const fault=faultFromOriginalTurnFailure(failure);assert.equal(fault.retainedProgress,law.whole);assert.equal(primary.retainedProgress,law.last);assert.equal(failure.primary.value,primary);assert.deepEqual(fault.causes?.map(cause=>cause.message),[law.receipt,law.context]);
 const wire=JSON.parse(JSON.stringify(fault));assert.deepEqual(wire.retainedProgress,law.whole);assert.deepEqual(primary.retainedProgress,law.last);assert.notDeepEqual(wire.retainedProgress,primary.retainedProgress);
});

test("receiving projection retains independent nested allocation and receipt",()=>{const fixture=JSON.parse(readFileSync(resolve(import.meta.dirname,"🧫️fixtures/🔣️.json"),"utf8")),row=fixture.receivingComposite,db=new Database(":memory:");try{const oracle=db.query("select json_extract(?, '$.forwardedPost.message') allocation, json_extract(?, '$.message') receipt, json_extract(?, '$.actualCapacityBytes') actual").get(JSON.stringify(row.allocationFailure),JSON.stringify(row.receiptRefusal),JSON.stringify(row.allocationFailure.progress));assert.deepEqual(oracle,{allocation:row.allocationFailure.forwardedPost.message,receipt:row.receiptRefusal.message,actual:null})}finally{db.close()}});

test("receiving fault projection keeps allocation, native outcome and receipt together",async()=>{const {faultFromOriginalTurnFailure}=await import("../🟦️.ts");const fixture=JSON.parse(readFileSync(resolve(import.meta.dirname,"🧫️fixtures/🔣️.json"),"utf8")),row=fixture.receivingComposite;const nativeAllocation={type:"decode" as const,request:null,admitted:true,primary:null,quoteRefusal:row.receiptRefusal,extentRefusal:null,settlementRefusal:null,actual:0};const allocationSchema=JSON.parse(readFileSync(resolve(import.meta.dirname,"../../../🌱️value/🎟️control/🧬️contract/🛂️allocation/🧬️schema/🔣️.json"),"utf8")),jobSchema=JSON.parse(readFileSync(resolve(import.meta.dirname,"../🧬️schema/🔣️.json"),"utf8"));const validate=new Ajv({strict:true}).addSchema(allocationSchema).addSchema(JSON.parse(readFileSync(cloneWireProgressSchemaUrl,"utf8")),"flow.original-retained-progress").addSchema(JSON.parse(readFileSync(valueOrderedRetirementSchemaUrl,"utf8"))).compile({...jobSchema.$defs.ReceivingPrimary,$defs:jobSchema.$defs});assert.equal(validate({...row,nativeAllocation}),true,JSON.stringify(validate.errors));const fault=faultFromOriginalTurnFailure({primary:{kind:"receiving",receiving:{...row,nativeAllocation}},effects:row.retainedProgress});const members=(fault.domain as Extract<IntrinsicValue,{kind:"object"}>).members;assert.deepEqual(members.map(member=>member.name),["allocationFailure","nativeAllocation","receiptRefusal","retainedProgress"]);const allocation=members[0]!.value as Extract<IntrinsicValue,{kind:"object"}>,native=members[1]!.value as Extract<IntrinsicValue,{kind:"object"}>;assert.deepEqual((allocation.members.find(member=>member.name==="forwardedPost")!.value as Extract<IntrinsicValue,{kind:"object"}>).members[1]!.value,{kind:"text",value:row.allocationFailure.forwardedPost.message});assert.deepEqual(native.members.find(member=>member.name==="actual")!.value,{kind:"unsigned",value:0n});assert.deepEqual((members[2]!.value as Extract<IntrinsicValue,{kind:"object"}>).members[1]!.value,{kind:"text",value:row.receiptRefusal.message});});

/** 🛬️ A failed callback, source, observer and settlement retain their separate messages. */
test("original native decoder source keeps every failure role",()=>{
 const base=resolve(import.meta.dirname,".."), read=(path:string|URL)=>JSON.parse(readFileSync(path,"utf8"));
 const schema=read(resolve(base,"🧬️schema/🔣️.json")), law=read(resolve(base,"🧪️fixtures/🛬️native-source/decoder-source.json"));
 const ajv=new Ajv({strict:true});
 ajv.addSchema(read(valueOrderedRetirementSchemaUrl));
 ajv.addSchema(read(resolve(import.meta.dirname,"../../../🌱️value/🎟️control/🧬️contract/🛂️allocation/🧬️schema/🔣️.json")));
 ajv.addSchema(read(cloneWireProgressSchemaUrl),"flow.original-retained-progress");
 ajv.addSchema(schema);
 const validate=ajv.getSchema(schema.$id+"#/$defs/NativeDecoderSource")!;
 assert.equal(validate(law),true,JSON.stringify(validate.errors));
 assert.equal(validate({...law,unidentifiedRefusal:law.sourceRefusal}),false);
 const db=new Database(":memory:",{safeIntegers:true});
 try {
  const values=db.query("SELECT atom AS message FROM json_tree(?) WHERE key = 'message' ORDER BY id").all(JSON.stringify(law)) as {message:string}[];
  const decoder=law.poll.failure;
  assert.deepEqual(values.map(({message})=>message),[
   law.operation.message,law.context.message,law.receiptRefusal.message,law.sourceRefusal.message,
   law.observationRefusal.message,law.settlementRefusal.message,decoder.receiving.primary.message,
   decoder.child.message,decoder.producerRefusal.message,decoder.workRefusal.message,
  ]);
  assert.equal(new Set(values.map(({message})=>message)).size,10);
 } finally { db.close(); }
});
