import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { PNG } from "pngjs";
import _ from "lodash";
import fixture from "../../../../../../../✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📤️export/🧪️tests/🧫️fixtures/🔣️.json";

test("third-party PNG decoder agrees with the budgeted Raster export", () => {
  const path = process.env.RASTER_EXPORT_ORACLE_OUTPUT;
  if (!path) throw new Error("RASTER_EXPORT_ORACLE_OUTPUT is required");
  const image = PNG.sync.read(readFileSync(path));
  expect([image.width,image.height]).toEqual([fixture.image.width,fixture.image.height]);
  expect([...image.data]).toEqual(fixture.image.pixels);
  for (const row of fixture.base64Cases) expect(Buffer.from(row.bytes).toString("base64")).toBe(row.expected);
});


test("third-party PNG decoder agrees with the full base64 page", () => {
  const path = process.env.RASTER_EXPORT_MULTIPAGE_ORACLE_OUTPUT;
  if (!path) throw new Error("RASTER_EXPORT_MULTIPAGE_ORACLE_OUTPUT is required");
  const decoded = PNG.sync.read(readFileSync(path));
  const {width,height,multiplier,divisor} = fixture.multiPageImage;
  expect([decoded.width,decoded.height]).toEqual([width,height]);
  expect([...decoded.data]).toEqual(Array.from({length:width*height*4},(_,i)=>i%4===3?255:(i*multiplier+Math.floor(i/divisor))%256));
});


test("independent source-authority decision agrees with neutral cases", () => {
  const decide=_.cond([[_.matches({matches:true}),_.constant("continue")],[_.matches({publication:"fault"}),_.constant("continue")],[_.matches({publication:"none"}),_.constant("stage-fault")],[_.stubTrue,_.constant("refuse")]]);
  for(const row of fixture.sourceAuthorityCases) expect(decide(row)).toBe(row.expected);
});
