import { test, expect } from "bun:test";
import Ajv2020 from "ajv/dist/2020";
import fixture from "./🔣️.json";
import schema from "./🔣️.schema.json";

test("rectangle packs match the independent JSON shape", () => {
  expect(new Ajv2020().compile(schema)(fixture)).toBe(true);
  for (const row of fixture) {
    const [x, y, width, height] = row.rect;
    expect(JSON.parse(row.pack)).toEqual({kind:"rect", node:{kind:"rect",x,y,width,height},transform:[1,0,0,1,0,0],fill:null,stroke:null,clip:null,opacity:1});
  }
});
