import { test, expect } from "bun:test";
import { readFile } from "node:fs/promises";
import Ajv from "ajv";
test("media export fixture and Rust boundary retain the controller and window", async () => {
 const fixture=JSON.parse(await readFile(new URL("./🧫️media-export-binding.json",import.meta.url),"utf8"));
 expect(new Ajv().validate({type:"object",required:["controller","windowId","parentDocumentId","revision","generation","variant"],properties:{controller:{type:"string",minLength:1},windowId:{type:"string",minLength:1},parentDocumentId:{type:"string",minLength:1},revision:{type:"string",pattern:"^[0-9]+$"},generation:{type:"string",pattern:"^[0-9]+$"},variant:{type:"integer",minimum:0,maximum:4294967295}}},fixture)).toBe(true);
 const root="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/";
 const source=await readFile(root+"🪟️window-kits/🎬️media/🦀️.rs","utf8");
 const proof=await readFile(root+"🧪️tests/🔬️app-window-kits/🦀️.rs","utf8");
 expect(source).toContain("ActionId::try_v1(&resource.controller_id");
 expect(source).toContain("(\"windowId\", window)");
 for(const value of [fixture.controller,fixture.windowId,fixture.parentDocumentId,fixture.revision,fixture.generation]) expect(proof).toContain(value);
 expect(fixture.variant).toBe(4294967295);
});
