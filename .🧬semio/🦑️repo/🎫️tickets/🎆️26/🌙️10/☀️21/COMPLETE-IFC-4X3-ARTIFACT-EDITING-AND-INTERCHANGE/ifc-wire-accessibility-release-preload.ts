/** ♿ Runs the maintained native wire accessibility journey against the selected release pin. */
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";

const path=resolve(import.meta.dirname,"ifc-wire-accessibility-browser.test.ts"),source=readFileSync(path,"utf8");
const folder='resolve(import.meta.dirname,"🗑️generated/r346-gated")';
const old='"e0816121583db51157a57f6dee590f95b7214c164b86220042791b837973f1ca"';
assert.equal(source.split(folder).length,2);
assert.equal(source.split(old).length,2);
const contents=source.replace(folder,'resolve(process.env.IFC_POC_TEST_DIR!)').replace(old,'process.env.IFC_POC_TEST_MANIFEST!');
Bun.plugin({name:"wire-accessibility-release",setup(builder){
  builder.onLoad({filter:/ifc-wire-accessibility-browser\.test\.ts$/u},args=>{
    if(args.path===path)return {contents,loader:"ts",resolveDir:import.meta.dirname};
  });
}});
