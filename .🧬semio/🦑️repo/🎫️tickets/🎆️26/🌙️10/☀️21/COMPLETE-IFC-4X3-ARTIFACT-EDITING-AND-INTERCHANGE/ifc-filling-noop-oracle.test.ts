import {test,expect} from "bun:test";
import {createRequire} from "node:module";
import {Box3,Vector3} from "three";
import cases from "./ifc-filling-noop-cases.json";
import schema from "./ifc-filling-noop-cases.schema.json";
test("equivalent filling thickness has identical Three geometry",()=>{const Ajv=createRequire(import.meta.url)("ajv/dist/2020").default;expect(new Ajv().validate(schema,cases)).toBe(true);const box=(n:number)=>new Box3(new Vector3(0,0,0),new Vector3(1,n,2));const expected=box(cases.committed);for(const value of cases.equivalent)expect(box(Number(value)).equals(expected)).toBe(true);for(const value of cases.changed)expect(box(Number(value)).equals(expected)).toBe(false)});
