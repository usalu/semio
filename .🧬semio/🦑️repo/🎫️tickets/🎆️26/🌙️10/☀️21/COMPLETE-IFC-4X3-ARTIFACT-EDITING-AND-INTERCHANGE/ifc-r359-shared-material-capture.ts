/** 📦 Captures the actual pinned shared-material reassignment browser download. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
const dir=import.meta.dirname,path=resolve(dir,"ifc2x3-direct-material-browser.test.ts");
const source=readFileSync(resolve(dir,"🗑️generated/ifc2x3-direct-material-r359.test.ts"),"utf8");
assert.equal(createHash("sha256").update(source).digest("hex"),"2f9a2f5a45a863f80563a6a132773ff4d6784fc6005c2e05d2cd7842e1f6a03f");
const marker='  expect(await readFile(await file.path(),"utf8")).toBe(expected);';
assert.equal(source.split(marker).length,2);
const contents=source.replace(marker,marker+'\n  await Bun.write(resolve(import.meta.dirname,"🗑️generated/r359-shared-material-native.ifc"),await readFile(await file.path()));');
Bun.plugin({name:"capture-shared-material-r359",setup(builder){
  builder.onLoad({filter:/ifc2x3-direct-material-browser\.test\.ts$/u},args=>{
    if(args.path===path)return {contents,loader:"ts",resolveDir:dir};
  });
}});
