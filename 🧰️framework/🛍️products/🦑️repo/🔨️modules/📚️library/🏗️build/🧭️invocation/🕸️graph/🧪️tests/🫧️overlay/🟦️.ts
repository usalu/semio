import{expect,test}from"bun:test";
import Ajv from"ajv";
import{createScriptProcessEnvelope,withScriptProcessEnvelope,createIssuedResourceControlV1}from"../../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import{loadSelectedOverlayInvocationV1}from"../../🟦️.ts";
import{loadBuildGraphV1}from"../../../../🕸️graph/📥️load/🟦️.ts";
import selectionSchema from"../../../../🧬️schema/🚪️selection.json" with{type:"json"};
import fixture from"./🔣️.json" with{type:"json"};

test("issued selected overlay invocation carries exact selection and refuses cancellation or a whole read",async()=>{
 expect(new Ajv({strict:false}).validate(selectionSchema,fixture.selection)).toBe(true);
 await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"fixture:selected-overlay",maximumElapsedMilliseconds:0},{},Date.now()),async original=>{
  const abort=new AbortController(),control=createIssuedResourceControlV1(original,"fixture:selected-overlay",0,abort.signal),received:unknown[]=[],graph={version:1 as const,projects:{},dependencies:[]};
  const reader=async(root:string,invocation:unknown,phase:unknown,options:unknown)=>{expect(root).toBe("/fixture");expect(invocation).toBe(original);expect(phase).toBe(control);received.push(options);return graph;};
  expect(await loadSelectedOverlayInvocationV1("/fixture",fixture.arguments,original,control,fixture.inputs,reader)).toBe(graph);
  expect(received).toEqual([{selection:fixture.selection,reuse:false,graph:{policy:"fresh",externalInputs:fixture.inputs,overlayOnly:true}}]);
  await expect(loadSelectedOverlayInvocationV1("/fixture",["graph"],original,control,fixture.inputs,reader)).rejects.toThrow();expect(received).toHaveLength(1);
  await expect(loadSelectedOverlayInvocationV1("/fixture",fixture.arguments.slice(0,2),original,control,fixture.inputs,reader)).rejects.toThrow("Selected overlay task invocation required");expect(received).toHaveLength(1);
  const during=new AbortController(),duringControl=createIssuedResourceControlV1(original,"fixture:selected-overlay-during",0,during.signal),duringReason=Error("overlay cancelled during read");
  await expect(loadSelectedOverlayInvocationV1("/fixture",fixture.arguments,original,duringControl,fixture.inputs,async()=>{during.abort(duringReason);return graph;})).rejects.toBe(duringReason);
  const reason=Error("overlay cancelled");abort.abort(reason);await expect(loadSelectedOverlayInvocationV1("/fixture",fixture.arguments,original,control,fixture.inputs,reader)).rejects.toBe(reason);expect(received).toHaveLength(1);
 });
});

test("the real graph loader refuses reuse and nonfresh or whole overlay requests",async()=>{
 await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"fixture:selected-overlay-refusal",maximumElapsedMilliseconds:0},{},Date.now()),async original=>{
  const control=createIssuedResourceControlV1(original,"fixture:selected-overlay-refusal",0),selection=fixture.selection as never;
  for(const options of [{selection,reuse:true,graph:{policy:"fresh",overlayOnly:true}},{selection,graph:{policy:"current",overlayOnly:true}},{selection:{kind:"all"},graph:{policy:"fresh",overlayOnly:true}},{selection,graph:{policy:"fresh",overlayOnly:true,sealedOnly:true}}])await expect(loadBuildGraphV1("/fixture",original,control,options as never)).rejects.toThrow();
 });
});

test("the real graph loader refuses a held source before touching live generation storage",async()=>{
 await withScriptProcessEnvelope(createScriptProcessEnvelope({version:1,owner:"fixture:selected-overlay-held",maximumElapsedMilliseconds:0},{},Date.now()),async original=>{
  const control=createIssuedResourceControlV1(original,"fixture:selected-overlay-held",0),held=fixture.heldSource;
  await expect(loadBuildGraphV1("/fixture",original,control,{selection:fixture.selection as never,sourceRoot:held.root,graph:{policy:"fresh",overlayOnly:true}})).rejects.toThrow(held.refusal);
 });
});
