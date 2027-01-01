/** 🧪 Runs the isolated Chromium pixel probe as one serial browser test. */
import {test} from "bun:test";
test("actual Canvas source-bound positive and stale pixels",async()=>{await import("./ifc-positive-painter-browser.ts");},120000);
