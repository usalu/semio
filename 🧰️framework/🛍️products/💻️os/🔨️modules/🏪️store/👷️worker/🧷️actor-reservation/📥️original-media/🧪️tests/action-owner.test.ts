import { expect, test } from "bun:test";
import Ajv from "ajv";
import fixture from "./action-owner.json" with { type: "json" };
import { PickerActionRegistry } from "../action-owner.ts";

test("issued picker action belongs to the negotiated child and exact sequence", () => {
 const keys=["activationGeneration","sequences","instanceId","documentId","surfaceId","appId","windowKindId","windowId","actionId"];
 const schema={type:"object",additionalProperties:false,required:keys,properties:{activationGeneration:{type:"string",pattern:"^[1-9][0-9]*$"},sequences:{type:"array",minItems:2,maxItems:2,uniqueItems:true,items:{type:"integer",minimum:1}},instanceId:{type:"integer",minimum:0},...Object.fromEntries(keys.slice(3).map(key=>[key,{type:"string",minLength:1}]))}};
 expect(new Ajv().validate(schema,fixture)).toBe(true);
 const child={},foreign={},generation=BigInt(fixture.activationGeneration);let current={child:child as object|null,activationGeneration:generation,closed:false};let permitted=true;
 const registry=new PickerActionRegistry(()=>current,(owner,action)=>permitted&&owner===child&&action.appId===fixture.appId&&action.windowKindId===fixture.windowKindId&&action.actionId===fixture.actionId,2);
 const action=(sequence:number)=>({...fixture,activationGeneration:generation,sequence});
 registry.issue(child,action(fixture.sequences[0]!));registry.issue(child,action(fixture.sequences[1]!));
 expect(registry.lookup(child,generation,BigInt(fixture.sequences[0]!))?.windowId).toBe(fixture.windowId);
 expect(registry.lookup(foreign,generation,BigInt(fixture.sequences[0]!))).toBeNull();
 expect(registry.lookup(child,generation+1n,BigInt(fixture.sequences[0]!))).toBeNull();
 expect(registry.acknowledge(child,generation,BigInt(fixture.sequences[0]!))?.sequence).toBe(fixture.sequences[0]);
 expect(registry.acknowledge(child,generation,BigInt(fixture.sequences[0]!))).toBeNull();
 registry.issue(child,action(9));registry.issue(child,action(10));
 expect(registry.lookup(child,generation,BigInt(fixture.sequences[1]!))).toBeNull();
 expect(registry.lookup(child,generation,9n)?.sequence).toBe(9);
 permitted=false;expect(registry.lookup(child,generation,9n)).toBeNull();
 permitted=true;current={...current,child:foreign};expect(registry.lookup(child,generation,BigInt(fixture.sequences[1]!))).toBeNull();
 registry.retire();current={...current,child};expect(registry.lookup(child,generation,BigInt(fixture.sequences[1]!))).toBeNull();
});
