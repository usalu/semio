import {test,expect} from "bun:test";
import {withRetainedHubClosedBrowserActorV1} from "../🟦️.ts";

test("retained actor rejects a forged Host before starting a child",async()=>{
 let called=false;
 await expect(withRetainedHubClosedBrowserActorV1({} as never,{} as never,Uint8Array.of(0,97,115,109,13,0,1,0),async()=>{called=true;})).rejects.toThrow();
 expect(called).toBe(false);
});

test("forged retained actor verifier evidence is refused",async()=>{const {requireRetainedHubBrowserActorVerificationV1}=await import("../🟦️.ts");expect(()=>requireRetainedHubBrowserActorVerificationV1({} as never,{} as never,{} as never)).toThrow();});

test("retained actor verifier rejects a forged Host before consumption",async()=>{const {withRetainedHubBrowserActorVerificationV1}=await import("../🟦️.ts");let called=false;await expect(withRetainedHubBrowserActorVerificationV1({} as never,{} as never,{inputs:[]} as never,async()=>{called=true;})).rejects.toThrow();expect(called).toBe(false);});
