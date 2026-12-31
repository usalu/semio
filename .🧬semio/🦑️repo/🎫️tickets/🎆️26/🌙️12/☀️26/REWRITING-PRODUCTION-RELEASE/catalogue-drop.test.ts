import { test, expect } from "bun:test";
import Ajv from "ajv";
const { parseBoardCatalogueDragPayload } = await import(process.cwd() + "/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖥️Board2dHost/🔬️board-parsing/🟦️.ts");
test("board accepts the Rewriting catalogue node wire", () => {
  const payload = {kindId:"junction",catalogSlice:"nodes"};
  const valid = new Ajv().compile({type:"object",required:["kindId","catalogSlice"],properties:{kindId:{type:"string",minLength:1},catalogSlice:{const:"nodes"}}});
  expect(valid(payload)).toBe(true);
  expect(parseBoardCatalogueDragPayload(JSON.stringify(payload))).toMatchObject(payload);
});
