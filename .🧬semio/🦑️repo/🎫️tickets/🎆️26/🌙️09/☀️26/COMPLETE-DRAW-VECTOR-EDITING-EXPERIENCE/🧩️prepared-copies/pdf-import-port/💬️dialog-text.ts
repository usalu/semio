/** 🧪️ Seed values in a dialog's text over the shared cases. */
import {describe,expect,test} from "bun:test";
import law from "../../🧫️fixtures/🔤️dialog-text/🔣️.json";
import {dialogTextV1} from "../../../🧩️action-argument-resolution/🟦️.ts";

describe("dialog text",()=>{
  test("placeholders are filled from the seed",()=>{
    for(const row of law.filled)expect(dialogTextV1(row.text,row.seed)).toBe(row.shown);
  });
});
