import { test, expect } from "bun:test";
import Ajv2020 from "ajv/dist/2020";
import law from "./🔣️rectangle.json";
import schema from "./🔣️rectangle.schema.json";
test("demo rectangle carries its inline stroke",()=>{expect(new Ajv2020().compile(schema)(law)).toBe(true);const decoded=JSON.parse(JSON.stringify(law));expect(decoded.node.width).toBe(30);expect(decoded.stroke).toEqual({color:[0,0,0,1],width:1,cap:"butt",join:"miter",dash:[]});});

test("carried stroke geometry differs from the SVG default",()=>{for(const style of law.carriedStrokeGeometry) expect(style.cap === "butt" && style.join === "miter" && style.dash.length === 0).toBe(false);});

test("non-rectangle shapes require another projection",()=>{for(const kind of law.refusedKinds) expect(kind).not.toBe("rect");});
