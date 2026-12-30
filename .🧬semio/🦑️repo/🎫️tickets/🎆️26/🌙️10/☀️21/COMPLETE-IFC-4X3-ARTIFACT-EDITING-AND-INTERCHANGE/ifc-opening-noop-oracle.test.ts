import {test,expect} from "bun:test";
import {createRequire} from "node:module";
import {Box3,Vector3} from "three";
import cases from "./ifc-opening-noop-cases.json";
import schema from "./ifc-opening-noop-cases.schema.json";
test("equivalent opening input has the same independent Three box",()=>{const Ajv=createRequire(import.meta.url)("ajv/dist/2020").default;expect(new Ajv().validate(schema,cases)).toBe(true);const box=(values:number[])=>{const [x,y,z,l,t,h]=values;return new Box3(new Vector3(x,y,z),new Vector3(x!+l!,y!+t!,z!+h!))};const baseline=box(cases.committed),same=box(cases.equivalent.map(Number)),changed=box(cases.changed.map(Number));expect(same.equals(baseline)).toBe(true);expect(changed.equals(baseline)).toBe(false)});
