import {test, expect} from "bun:test";
import Ajv from "ajv";
import {Box2, Vector2} from "three";
const cases = await Bun.file(new URL("./door-window-host.fixture.json", import.meta.url)).json();
const validate = new Ajv().compile({type:"array",items:{type:"object",required:["host","doors","allowed"],additionalProperties:false,properties:{host:{type:"integer"},allowed:{type:"boolean"},doors:{type:"array",items:{type:"object",required:["host","ring"],additionalProperties:false,properties:{host:{type:"integer"},ring:{type:"array",items:{type:"array",minItems:2,maxItems:2,items:{type:"number"}}}}}}}}});
test("host census isolates unrelated doors and conservatively rejects authored or implicit same-host doors", () => {
 expect(validate(cases)).toBe(true);
 for (const c of cases) expect(!c.doors.some((d: {host:number}) => d.host===c.host)).toBe(c.allowed);
 const bounds = new Box2().setFromPoints(cases[2].doors[0].ring.map(([x,y]:number[]) => new Vector2(x,y)));
 expect(bounds.intersectsBox(new Box2(new Vector2(0,0),new Vector2(1,1)))).toBe(false);
 expect(cases[2].allowed).toBe(false);
});


test("fenestration inverse derive accepts the live declared guarded restriction", async () => {
 const {ANY}=await import("./acceptance/model.ts");
 const root=ANY+"/🧬️schema/🧬️mutations/";
 const schema=await Bun.file(root+"🪟️fenestration/🚪️delete/🧬️schema/🔣️.json").json();
 const inverse=await Bun.file(root+"✨️derive/✂️delete/🪟️fenestration/🦀️.rs").text();
 const guard=await Bun.file(root+"✨️derive/✂️delete/🦀️.rs").text();
 const kind=schema["x-semio-energy-operation"].restriction.kind;
 expect(kind).toBe("fenestration-host-without-doors");
 expect(inverse).toContain(`r["restriction"]["kind"]!="${kind}"`);
 expect(guard).toContain(`restriction["kind"]=="${kind}"`);
});
