import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import Ajv from "ajv";
import expected from "./ports.json";

test("IDML and Semio BREP retain unique playground ports",()=>{
 const files=["✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📚️idml/🧩️composition/🔣️.json","✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🧩️composition/🔣️.json"];
 const rows=files.flatMap(path=>JSON.parse(readFileSync(path,"utf8")).playgrounds).filter(row=>Object.hasOwn(expected,row.variant));
 const actual=Object.fromEntries(rows.map(row=>[row.variant,row.ports]));
 expect(actual).toEqual(expected);
 expect(new Ajv().validate({const:expected},actual)).toBe(true);
 expect(new Set(rows.flatMap(row=>Object.values(row.ports))).size).toBe(4);
});

test("office Cargo playground projection follows IDML contribution",()=>{
 const path="🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/💼️office/🧩️component/📦️packages/🦀️rust/Cargo.toml";
 const manifest=Bun.TOML.parse(readFileSync(path,"utf8")) as any;
 const row=manifest.package.metadata.semio.playground.find((row:any)=>row.variant==="stdio-idml");
 expect(row.ports).toEqual(expected["stdio-idml"]);
});
