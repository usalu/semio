import {test,expect} from "bun:test";
import Ajv2020 from "ajv/dist/2020";
import law from "./🔣️.json";
import schema from "./🔣️.schema.json";
test("portable wire has an independently decoded rectangle",()=>{expect(new Ajv2020().compile(schema)(law)).toBe(true);for(const row of law.cases){if(row.wire==="unsupported"){expect(row.rectangle).toBeNull();continue}const [v,stroke,...rest]=row.wire.split("|");const nums=rest.map(Number);expect(v).toBe("v1");expect(stroke).toBe("1");expect(nums.slice(0,4)).toEqual(row.rectangle);expect(nums.slice(4,10)).toEqual(row.transform);expect(nums[10]).toBe(row.opacity);expect(nums.slice(11)).toEqual(row.stroke);}});
