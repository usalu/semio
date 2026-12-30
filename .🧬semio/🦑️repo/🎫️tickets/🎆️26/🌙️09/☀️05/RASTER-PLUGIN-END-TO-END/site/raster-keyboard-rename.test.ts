import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv2020 from "ajv/dist/2020";
import {verifyRasterKeyboardRenameV1} from "./raster-keyboard-rename-gate.ts";
import fixture from "./raster-keyboard-rename.fixture.json";
import schema from "./raster-keyboard-rename.schema.json";
import {renamePixelsV1} from "./raster-keyboard-rename-oracle.ts";

test("keyboard rename fixture agrees with SQLite history and Sharp pixels", async () => {
 expect(new Ajv2020().compile(schema)(fixture)).toBe(true);
 using db = new Database(":memory:");
 db.exec("CREATE TABLE layer(id TEXT PRIMARY KEY, name TEXT); INSERT INTO layer VALUES('stable-id', 'Imported Image')");
 const update=db.query("UPDATE layer SET name=? WHERE id='stable-id'");
 const read=db.query("SELECT id,name FROM layer WHERE id='stable-id'");
 for (const step of fixture.steps) {
  if(step.action==="commit"||step.action==="redo")update.run(fixture.renamed);
  else if(step.action==="undo")update.run("Imported Image");
  expect(read.get()).toEqual({id:"stable-id",name:step.name});
 }
 const pixels=await renamePixelsV1();const [w,h]=fixture.canvas;const [iw,ih]=fixture.image;
 expect(pixels.length).toBe(w!*h!*4);
 const at=(x:number,y:number)=>[...pixels.subarray((y*w!+x)*4,(y*w!+x)*4+4)];
 expect(at(0,0)).toEqual([0,0,0,0]);
 expect(at(w!/2,h!/2)).toEqual(fixture.rgba);
 expect(at((w!-iw!)/2-1,(h!-ih!)/2)).toEqual([0,0,0,0]);
});

test("packed rename gate exports the editor workflow", () => {
  expect(typeof verifyRasterKeyboardRenameV1).toBe("function");
});
