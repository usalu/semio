import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join,resolve } from "node:path";

const pin="be31cdf3bb47aa4b63f650963ef5c4992b42855cb91a5e93bbbc0abec069d91a";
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
