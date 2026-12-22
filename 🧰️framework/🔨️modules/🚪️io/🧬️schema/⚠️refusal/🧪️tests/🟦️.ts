import {test,expect} from "bun:test";


import {IoError as ExposedIoError} from "../../🟦️.ts";
import {IoError,encodeIoErrorControlled,decodeIoErrorControlled} from "../🟦️.ts";
import {ValueError,type ValueRefusalKind} from "../../../../🌱️value/📦️packages/🟦️typescript/⚠️refusal/🟦️.ts";
import {NativeDecodeControl} from "@semio-tech/value-ts/decode";
import {TextError} from "@semio-tech/framework-diagnostic-ts/text-error";
import {encodeDiagnosticControlled,decodeDiagnosticControlled} from "@semio-tech/framework-diagnostic-ts/controlled";
import type {IntrinsicValue} from "@semio-tech/value-ts/schema/intrinsic";
import {binary64,binary64Value} from "../../../../🌱️value/📦️packages/🟦️typescript/🔢️ieee754/🟦️.ts";


import { refusalStressFixture as copyCases } from "@semio-tech/framework/io/testing/fixtures/refusal/stress";


import { ioRefusalFixture as cases } from "@semio-tech/framework/io/testing/fixtures/refusal";
import { refusalWireFixture as wireCases } from "@semio-tech/framework/io/testing/fixtures/refusal/wire";



import { diagnosticControlledFixture as diagnosticCases } from "@semio-tech/framework-diagnostic-ts/testing/fixtures";
const kinds:ValueRefusalKind[]=["invalidValue","canceled","ownershipLimit","allocationFailed","workLimit","depthLimit","unsupportedOwner","invariantViolated"];
function intrinsic(value:unknown):IntrinsicValue {
 if(value===null)return{kind:"null"};
 if(typeof value==="string")return{kind:"text",value};
 if(typeof value==="boolean")return{kind:"boolean",value};
 if(typeof value==="number")return Number.isInteger(value)?{kind:value<0?"signed":"unsigned",value:BigInt(value)}:{kind:"float",value:binary64(value)};
 if(Array.isArray(value))return{kind:"array",items:value.map(intrinsic)};
 if(typeof value==="object")return{kind:"object",members:Object.entries(value).map(([name,value])=>({name,value:intrinsic(value)}))};
 throw Error("unsupported development fixture");
}
function output(value:IntrinsicValue):unknown{
 switch(value.kind){case"null":return null;case"text":case"boolean":return value.value;case"unsigned":case"signed":return Number(value.value);case"float":return binary64Value(value.value);case"array":return value.items.map(output);case"object":return Object.fromEntries(value.members.map(member=>[member.name,output(member.value)]));default:throw Error("unexpected development wire fixture");}
}
function control(maximum=1048576,accept=true):NativeDecodeControl{return new NativeDecodeControl(maximum,()=>accept);}
async function refused(action:()=>Promise<unknown>,kind:string):Promise<void>{try{await action();throw Error("expected owned refusal");}catch(error){expect(error).toBeInstanceOf(ValueError);expect(String((error as ValueError).kind)).toBe(kind);}}
test("IO snapshot cause retains actual ValueError identity and text source data",async()=>{
 expect(ExposedIoError).toBe(IoError);
 for(const row of cases){const kind=kinds.find(kind=>kind===row.kind);expect(kind).toBeDefined();if(kind===undefined)throw Error(row.id);if(typeof row.expected!=="string")throw Error("fixture requires expected syntax");const c=control(row.operation==="textOwnership"?0:1048576,row.operation!=="textCanceled");
  if(row.operation==="textCanceled"||row.operation==="textOwnership"){if(typeof row.expectedKind!=="string")throw Error("hostile fixture requires refusal kind");await refused(()=>IoError.fromTextErrorControlled(TextError.expected(kind,row.message,row.span,row.expected),c),row.expectedKind);continue;}
  const original=new ValueError(kind,row.message);
  if(row.retainedProgress!==undefined)original.withRetainedProgress(row.retainedProgress);
  const error=row.operation==="text"?await IoError.fromTextErrorControlled(TextError.expected(kind,row.message,row.span,row.expected),c):IoError.fromValueError(original);
  expect(error.cause.kind).toBe(kind);expect(error.cause.message).toBe(row.message);if(row.operation==="value"){expect(error.cause.primaryValue).toBe(original);expect(error.cause.retainedProgress).toEqual(original.retainedProgress);}
  else{expect(error.diagnostics[0]?.span).toEqual(row.span);expect(error.diagnostics[0]?.message).toBe(row.message);expect(error.diagnostics[0]?.expected?.tokens).toEqual([row.expected]);}
  if("expectedWire"in row){expect(output(await encodeIoErrorControlled(error,control()))).toEqual(row.expectedWire);}
 }
 for(const row of copyCases){const message=row.unit.repeat(row.repeat),observed:{completed:number;total:number}[]=[];const c=new NativeDecodeControl(row.maximumBytes,event=>{observed.push(event);return row.cancelAfterCompleted===0||event.total<=1||event.completed<row.cancelAfterCompleted;});const source=TextError.expected("invariantViolated",message,{line:7,column:11,length:4},"required");if(row.expectedKind==="success"){const error=await IoError.fromTextErrorControlled(source,c);expect(error.cause.message).toBe(message);expect(error.cause.kind).toBe("invariantViolated");expect(error.diagnostics[0]?.message).toBe(message);}else await refused(()=>IoError.fromTextErrorControlled(source,c),row.expectedKind);if(row.cancelAfterCompleted!==0)expect(observed.some(event=>event.total>1&&event.completed>=row.cancelAfterCompleted)).toBe(true);expect(source.message).toBe(message);}
});
test("IO controlled wire preserves all kinds and refuses closed members and hostile controls",async()=>{
 for(const row of cases){if(!("expectedWire"in row))continue;const decoded=await decodeIoErrorControlled(intrinsic(row.expectedWire),control());expect(output(await encodeIoErrorControlled(decoded,control()))).toEqual(JSON.parse(JSON.stringify(row.expectedWire)));}
 for(const row of wireCases){const value:IntrinsicValue={kind:"object",members:row.members.map(member=>{if(typeof member[0]!=="string")throw Error("fixture member requires a name");return{name:member[0],value:intrinsic(member[1])};})};const c=control(row.maximumBytes,row.accept);await refused(()=>row.operation==="encode"?encodeIoErrorControlled(IoError.fromValueError(new ValueError("workLimit","canceled spoofed prose")),c):decodeIoErrorControlled(value,c),row.expectedKind);}
});
test("Diagnostic portable codec replays the original closed owner cases",async()=>{
 for(const row of diagnosticCases.cases){if(row.owner!=="Diagnostic")continue;if(!row.accepted){await refused(()=>decodeDiagnosticControlled(intrinsic(row.input),control()),"invalidValue");continue;}const actual=await decodeDiagnosticControlled(intrinsic(row.input),control());expect(output(await encodeDiagnosticControlled(actual,control()))).toEqual("expected"in row?row.expected:row.input);}
 const spanCases=diagnosticCases.cases.filter(row=>row.owner==="TextSpan");
 for(const row of spanCases){const diagnostic=intrinsic({code:"test",severity:"error",span:row.input,message:"message"});if(row.accepted)expect((await decodeDiagnosticControlled(diagnostic,control())).span as unknown).toEqual("expected"in row?row.expected:row.input);else await refused(()=>decodeDiagnosticControlled(diagnostic,control()),"invalidValue");}
});

test("IO full failure wire retains recursive, encode-effect and every receiving allocation cause",async()=>{
 const retirement=(await import("../../../⏱️control/🧾️failure/🧪️tests/🧫️fixtures/♻️recursive-retirement.json")).default;
 const effect=(await import("../../../⏱️control/🧾️failure/🧪️tests/🧫️fixtures/🎟️encode-effect.json")).default;
 const receivingOverrun=(await import("../../../⏱️control/🧾️failure/🧪️tests/🧫️fixtures/🛂️receiving-overrun.json")).default;
 const allocation=(await import("../../../⏱️control/🧾️failure/🧪️tests/🧫️fixtures/🛂️receiving-allocation.json")).default;
 const schema=(await import("../../🔣️.json")).default,diagnostic=(await import("../../../../⚠️diagnostic/🧬️schema/🎛️controlled/🔣️.json")).default;
 const{semioSchemaAjvV1}=await import("@semio-tech/framework/schema/oracles/validator");const oracle=semioSchemaAjvV1({strict:false,allErrors:true});oracle.addSchema(diagnostic);oracle.addSchema(schema);const validate=oracle.getSchema(schema.$id+"#/$defs/NativeSnapshotFailure");if(validate===undefined)throw Error("snapshot failure schema missing");
 const progress=retirement.progress,value=(message:string)=>({kind:"canceled",message,retainedProgress:progress});
 const wires:unknown[]=[retirement,effect,receivingOverrun];
 for(const channel of ["context","markerFailure","workOverrun"]as const){const failures={primary:null,context:null,invariant:null,physicalInvariant:null,capacityInvariant:null,markerFailure:null,work:null,workOverrun:null,local:null,physical:null,physicalReceipt:null,allocation:null,[channel]:value(channel)},wire={cause:null,allocation:null,encodeEffect:failures,receiptRefusal:null,contextRefusal:null,workRefusal:null,settlementRefusal:null,progress};expect(validate(wire),oracle.errorsText(validate.errors)).toBe(true);const owner=await decodeIoErrorControlled(intrinsic({cause:wire,diagnostics:[]}),control());expect(owner.cause.encodeEffect?.[channel]?.message).toBe(channel);expect(owner.cause.primaryValue?.message).toBe(channel);expect(output(await encodeIoErrorControlled(owner,control()))).toEqual({cause:wire,diagnostics:[]});const missing=structuredClone(wire)as unknown as {encodeEffect:Record<string,unknown>};delete missing.encodeEffect[channel];expect(validate(missing)).toBe(false);await refused(()=>decodeIoErrorControlled(intrinsic({cause:missing,diagnostics:[]}),control()),"invalidValue");}
 const receiptFixture=(await import("../../../⏱️control/🧾️failure/🧪️tests/🧫️fixtures/🛂️receiving-completion.json")).default;
 const {type:_type,...physicalReceipt}=receiptFixture.cause;const effectWithReceipt={primary:null,context:null,invariant:null,physicalInvariant:null,capacityInvariant:null,markerFailure:null,work:null,workOverrun:null,local:null,physical:null,physicalReceipt,allocation:null};const receiptWire={cause:null,allocation:null,encodeEffect:effectWithReceipt,receiptRefusal:null,contextRefusal:null,workRefusal:null,settlementRefusal:null,progress};
 expect(validate(receiptWire),oracle.errorsText(validate.errors)).toBe(true);const receiptOwner=await decodeIoErrorControlled(intrinsic({cause:receiptWire,diagnostics:[]}),control());expect(receiptOwner.cause.encodeEffect?.physicalReceipt?.receiptCompletion?.message).toBe("published original physical receipt");expect(receiptOwner.cause.primaryValue?.message).toBe("original work refusal");expect(output(await encodeIoErrorControlled(receiptOwner,control()))).toEqual({cause:receiptWire,diagnostics:[]});const absentReceipt=structuredClone(receiptWire)as unknown as {encodeEffect:Record<string,unknown>};delete absentReceipt.encodeEffect.physicalReceipt;expect(validate(absentReceipt)).toBe(false);await refused(()=>decodeIoErrorControlled(intrinsic({cause:absentReceipt,diagnostics:[]}),control()),"invalidValue");const withPhysical={...receiptWire,encodeEffect:{...effectWithReceipt,physical:value("independent physical")}};const preferred=await decodeIoErrorControlled(intrinsic({cause:withPhysical,diagnostics:[]}),control());expect(preferred.cause.primaryValue?.message).toBe("independent physical");
 for(const actual of allocation.actualCapacityCases){const request={bytes:allocation.requestedBytes,ownedBytes:allocation.priorAdmittedBytes,nextOwnedBytes:allocation.priorAdmittedBytes+allocation.requestedBytes,maximumBytes:allocation.maximumBytes};wires.push({cause:{type:"receiving",receiptCompletion:value("published receipt completion"),primary:value("receiving primary"),quoteRefusal:value("receiving quote"),allocationRefusal:value("receiving allocation"),workRefusal:value("receiving work"),workOverrun:value("receiving work overrun"),allocationFailure:{...Object.fromEntries(allocation.channels.map(channel=>[channel,value(channel)])),progress:{priorAdmittedBytes:allocation.priorAdmittedBytes,requestedBytes:allocation.requestedBytes,maximumBytes:allocation.maximumBytes,admittedBytes:allocation.admittedBytes,actualCapacityBytes:actual}},receiptRefusal:value(allocation.receipt),nativeAllocation:{type:"decode",request,admitted:actual!==null,primary:value("native primary"),quoteRefusal:value("native quote"),extentRefusal:value("native extent"),settlementRefusal:value("native settlement"),actual},retirementFailure:retirement.cause.value,progress},allocation:null,encodeEffect:null,receiptRefusal:value("outer receipt"),contextRefusal:value("outer context"),workRefusal:value("outer work"),settlementRefusal:value("outer settlement"),progress});}
 for(const wire of wires){expect(validate(wire),oracle.errorsText(validate.errors)).toBe(true);const owner=await decodeIoErrorControlled(intrinsic({cause:wire,diagnostics:[]}),control());const primary=owner.cause.primaryValue;expect(primary).toBeInstanceOf(ValueError);expect(output(await encodeIoErrorControlled(owner,control()))).toEqual({cause:wire,diagnostics:[]});expect(owner.cause.primaryValue).toBe(primary);if(owner.cause.cause?.type==="receiving"){const received=owner.cause.cause.value;const errors=received.allocationFailure;if(errors===undefined){expect(received.workRefusal?.message).toBe(receivingOverrun.cause.workRefusal.message);expect(received.workOverrun?.message).toBe(receivingOverrun.cause.workOverrun.message);expect(owner.cause.primaryValue).toBe(received.workRefusal);}else{expect(received.receiptCompletion?.message).toBe("published receipt completion");expect(received.workOverrun?.message).toBe("receiving work overrun");for(const channel of allocation.channels){const original=errors[channel as Exclude<keyof typeof errors,"progress">];expect(original).toBeInstanceOf(ValueError);if(!(original instanceof ValueError))throw Error("missing original refusal");expect(original.message).toBe(channel);}expect(received.retirementFailure?.child?.allocationRefusal?.message).toBe("inner allocation");}}}
 const onlyOverrun={cause:{type:"receiving",receiptCompletion:null,primary:null,quoteRefusal:null,allocationRefusal:null,workRefusal:null,workOverrun:value("sole receiving overrun"),allocationFailure:null,receiptRefusal:null,nativeAllocation:null,retirementFailure:null,progress},allocation:null,encodeEffect:null,receiptRefusal:null,contextRefusal:null,workRefusal:null,settlementRefusal:null,progress};expect(validate(onlyOverrun)).toBe(true);const overrunOwner=await decodeIoErrorControlled(intrinsic({cause:onlyOverrun,diagnostics:[]}),control());expect(overrunOwner.cause.primaryValue?.message).toBe("sole receiving overrun");expect(output(await encodeIoErrorControlled(overrunOwner,control()))).toEqual({cause:onlyOverrun,diagnostics:[]});const missingCompletion=structuredClone(onlyOverrun)as unknown as {cause:Record<string,unknown>};delete missingCompletion.cause.receiptCompletion;expect(validate(missingCompletion)).toBe(false);await refused(()=>decodeIoErrorControlled(intrinsic({cause:missingCompletion,diagnostics:[]}),control()),"invalidValue");const missingOverrun=structuredClone(onlyOverrun)as unknown as {cause:Record<string,unknown>};delete missingOverrun.cause.workOverrun;expect(validate(missingOverrun)).toBe(false);await refused(()=>decodeIoErrorControlled(intrinsic({cause:missingOverrun,diagnostics:[]}),control()),"invalidValue");
 for(let mask=0;mask<8;mask++){const zero={copiedItems:0,copiedBytes:0,retainedCapacityBytes:0,releasedBytes:0},wire={cause:{type:"receiving",receiptCompletion:null,primary:null,quoteRefusal:null,allocationRefusal:null,workRefusal:null,workOverrun:null,allocationFailure:{...Object.fromEntries(allocation.channels.map(channel=>[channel,null])),progress:{priorAdmittedBytes:mask&1?1:null,requestedBytes:mask&2?1:null,maximumBytes:mask&4?2:null,admittedBytes:0,actualCapacityBytes:null}},receiptRefusal:null,nativeAllocation:null,retirementFailure:null,progress:zero},allocation:null,encodeEffect:null,receiptRefusal:null,contextRefusal:null,workRefusal:null,settlementRefusal:null,progress:zero};const accepted=mask===0||mask===7;expect(validate(wire)).toBe(accepted);if(accepted){const owner=await decodeIoErrorControlled(intrinsic({cause:wire,diagnostics:[]}),control());expect(output(await encodeIoErrorControlled(owner,control()))).toEqual({cause:wire,diagnostics:[]});}else await refused(()=>decodeIoErrorControlled(intrinsic({cause:wire,diagnostics:[]}),control()),"invalidValue");}

 const derived=structuredClone(retirement),a={copiedItems:1,copiedBytes:3,retainedCapacityBytes:0,releasedBytes:0},b={copiedItems:2,copiedBytes:7,retainedCapacityBytes:0,releasedBytes:0},enclosing={copiedItems:4,copiedBytes:11,retainedCapacityBytes:0,releasedBytes:0};derived.cause.value.progressOverride=null as unknown as typeof derived.cause.value.progressOverride;derived.cause.value.primary.retainedProgress=b;derived.cause.value.child.progressOverride=a;derived.cause.value.child.primary.retainedProgress=a;derived.progress=enclosing;expect(validate(derived)).toBe(true);const selected=await decodeIoErrorControlled(intrinsic({cause:derived,diagnostics:[]}),control());if(selected.cause.cause?.type!=="retirement")throw Error("missing original retirement owner");expect(selected.cause.cause.value.retainedProgress).toEqual(a);expect(selected.cause.cause.value.primary?.retainedProgress).toEqual(b);expect(selected.cause.cause.value.child?.primary?.retainedProgress).toEqual(a);expect(selected.cause.retainedProgress).toEqual(enclosing);expect(output(await encodeIoErrorControlled(selected,control()))).toEqual({cause:derived,diagnostics:[]});

});

test("IO receiving effects retain every independently owned cause through the closed wire",async()=>{
 const fixture=(await import("../../../⏱️control/🧾️failure/🧪️tests/🧫️fixtures/receiving-effects.json")).default;
 const receiving=(await import("../../../⏱️control/🧾️failure/🧪️tests/🧫️fixtures/🛂️receiving-overrun.json")).default;
 const retirement=(await import("../../../⏱️control/🧾️failure/🧪️tests/🧫️fixtures/♻️recursive-retirement.json")).default;
 const schema=(await import("../../🔣️.json")).default,diagnostic=(await import("../../../../⚠️diagnostic/🧬️schema/🎛️controlled/🔣️.json")).default;
 const{semioSchemaAjvV1}=await import("@semio-tech/framework/schema/oracles/validator");const oracle=semioSchemaAjvV1({strict:false,allErrors:true});oracle.addSchema(diagnostic);oracle.addSchema(schema);const validate=oracle.getSchema(schema.$id+"#/$defs/NativeSnapshotFailure");if(validate===undefined)throw Error("snapshot failure schema missing");
 const progress=receiving.progress,value=(message:string)=>({kind:"invalidValue",message,retainedProgress:progress}),{type:_type,...base}=receiving.cause;
 for(const row of fixture.cases){for(const hasChild of [false,true]){
  const child=hasChild?(row.type==="valueEffect"?value(fixture.messages[0]!):row.type==="receivingEffect"?{...base,primary:value(fixture.messages[0]!)}:{...retirement.cause.value,primary:value(fixture.messages[0]!)}):null;
  const wire={...receiving,cause:{type:row.type,child,producerRefusal:value(fixture.messages[1]!),workRefusal:value(fixture.messages[2]!),receiving:{...base,primary:value(fixture.messages[3]!)}}};
  expect(validate(wire),oracle.errorsText(validate.errors)).toBe(true);
  const owner=await decodeIoErrorControlled(intrinsic({cause:wire,diagnostics:[]}),control());
  expect(owner.cause.primaryValue?.message).toBe(fixture.messages[hasChild?0:1]);
  expect(output(await encodeIoErrorControlled(owner,control()))).toEqual({cause:wire,diagnostics:[]});
  const missing=structuredClone(wire)as unknown as {cause:Record<string,unknown>};delete missing.cause.child;
  expect(validate(missing)).toBe(false);await refused(()=>decodeIoErrorControlled(intrinsic({cause:missing,diagnostics:[]}),control()),"invalidValue");
  const extra={...wire,cause:{...wire.cause,unexpected:null}};expect(validate(extra)).toBe(false);await refused(()=>decodeIoErrorControlled(intrinsic({cause:extra,diagnostics:[]}),control()),"invalidValue");
 }}
});
