import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join,resolve } from "node:path";

const pin="d7aad7a3f815762d8358099a01032a41717e3952381b5330caa2cba0206c2b40";
const target=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📐️Canvas2dHost/🌳️outline/🟦️.tsx");
const contents=await readFile(join(import.meta.dirname,"🗑️generated","sheet-objects",pin),"utf8");
assert.equal(Bun.SHA256.hash(contents,"hex"),pin,"Expected the exact mixed-outline postimage");

Reflect.set(globalThis,Symbol.for("semio.canvasOutline.reviewExpected"),pin);
Bun.plugin({
  name:"test-reviewed-canvas-outline",
  setup(builder){
    builder.onLoad({filter:/🌳️outline[/\\]🟦️\.tsx$/u},args=>{
      if(resolve(args.path)===target){
        Reflect.set(globalThis,Symbol.for("semio.canvasOutline.reviewLoaded"),pin);
        return {contents,loader:"tsx"};
      }
    });
  },
});
console.log("Testing reviewed Canvas outline "+pin);
