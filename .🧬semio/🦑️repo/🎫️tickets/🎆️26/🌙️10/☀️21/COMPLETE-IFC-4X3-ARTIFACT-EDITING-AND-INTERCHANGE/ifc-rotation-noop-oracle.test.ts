import {test,expect} from "bun:test";
import {createRequire} from "node:module";
import {Matrix4,Vector3} from "three";
import cases from "./ifc-rotation-noop-cases.json";
import schema from "./ifc-rotation-noop-cases.schema.json";
test("rotation no-op vectors agree with independent Three transformation",()=>{const Ajv=createRequire(import.meta.url)("ajv/dist/2020").default;expect(new Ajv().validate(schema,cases)).toBe(true);const point=new Vector3(3,4,2);for(const degree of cases.identity)expect(point.clone().applyMatrix4(new Matrix4().makeRotationZ(degree*Math.PI/180)).distanceTo(point)).toBeLessThan(1e-12);for(const degree of cases.nonidentity)expect(point.clone().applyMatrix4(new Matrix4().makeRotationZ(degree*Math.PI/180)).distanceTo(point)).toBeGreaterThan(1e-6)});
