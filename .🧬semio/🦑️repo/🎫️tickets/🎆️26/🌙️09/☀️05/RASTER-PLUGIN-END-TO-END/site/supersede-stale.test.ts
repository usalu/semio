import { expect,test } from "bun:test";
import { SupersedeGateV1 } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🧊️static-site/🚧️supersede/🟦️.ts";
import fixture from "./supersede-stale.json";

test("the real gate can approve a modelled stale archive while its modal is hidden",async()=>{
 const gate=new SupersedeGateV1(),started=Promise.withResolvers<void>(),finish=Promise.withResolvers<void>();
 let current=Uint8Array.from(fixture.snapshot),download:Uint8Array|undefined;
 gate.connect({capture:()=>({name:fixture.name,alive:()=>true,current:()=>true,atRisk:async()=>true,save:async()=>{const snapshot=current.slice();started.resolve();await finish.promise;download=snapshot;return "saved";}})});
 const result=gate.allow();
 while(!gate.current())await Promise.resolve();
 gate.current()!.answer("save");await started.promise;
 expect(gate.current()).toBeNull();
 current=Uint8Array.from(fixture.later);finish.resolve();
 expect(await result).toBe(true);
 expect(download).toEqual(Uint8Array.from(fixture.snapshot));
 expect(download).not.toEqual(current);
});

test("the real gate refuses a changed prompted owner",async()=>{
 const gate=new SupersedeGateV1();let owner="A",saved="";
 gate.connect({capture:()=>{const captured=owner;return {name:captured,alive:()=>owner===captured,current:()=>owner===captured,atRisk:async()=>true,save:async()=>{saved=captured;return "saved";}};}});
 const result=gate.allow();while(!gate.current())await Promise.resolve();
 expect(gate.current()!.name).toBe("A");owner="B";gate.current()!.answer("save");
 expect(await result).toBe(false);expect(saved).toBe("");
});
