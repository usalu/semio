/** 🧪️ sharp decodes the neutral golden WebP file exactly; run the Rust test with EXPORT_ROWS_ORACLE_OUTPUT first for the banded file. */
import {expect,test} from "bun:test";
import {bandedDirectory,bandedFile,bandedPixels,decodeRgba} from "../../../📤️export/🧪️tests/🟦️";
import fixture from "./🧫️fixtures/🔣️.json";

test("sharp decodes the golden WebP file to the source pixels",async()=>{
  const {width,height,pixels,fileHex}=fixture.golden;
  expect(await decodeRgba(Buffer.from(fileHex,"hex"),width,height)).toEqual(pixels);
});
test.skipIf(!bandedDirectory)("sharp decodes the banded WebP file exactly",async()=>{
  const {width,height}=fixture.banded;
  expect(await decodeRgba(await bandedFile("image.webp"),width,height)).toEqual([...bandedPixels(fixture.banded)]);
});
