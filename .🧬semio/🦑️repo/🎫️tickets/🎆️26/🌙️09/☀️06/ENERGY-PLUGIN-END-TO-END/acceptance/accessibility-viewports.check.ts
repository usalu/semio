/** 🧪️ Validates the viewport contract and clipping checks without starting a browser. */
import {strict as assert} from "node:assert";
import {readFileSync} from "node:fs";
import Ajv from "ajv";
import {JSDOM} from "jsdom";
import cases from "./accessibility-viewports.json";
import schema from "./accessibility-viewports.schema.json";
import {actionVisibility} from "./accessibility-geometry.ts";

const validate = new Ajv({strict:true}).compile(schema);
assert(validate(cases), JSON.stringify(validate.errors));
assert.deepEqual(cases.languages.map(value => value.language).sort(), ["de", "en"]);
const owner = readFileSync("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🍔️MenuBar/🟦️.tsx", "utf8");
const breakpoint = /COMPACT_MENU_QUERY = "\(max-width: (\d+)px\)"/u.exec(owner);
assert.ok(breakpoint);
assert(cases.phone.width <= Number(breakpoint[1]) && cases.desktop.width > Number(breakpoint[1]));
for (const test of cases.geometry) {
  const dom = new JSDOM("<div id=clip><button>Open</button></div>");
  const {window} = dom;
  Object.defineProperties(window, {innerWidth:{value:cases.phone.width}, innerHeight:{value:cases.phone.height}});
  const clip = window.document.querySelector<HTMLElement>("#clip")!, action = window.document.querySelector("button")!;
  clip.style.overflow = "auto";
  const rect = (value: {left:number;top:number;width:number;height:number}) => ({...value,right:value.left+value.width,bottom:value.top+value.height,x:value.left,y:value.top,toJSON:()=>({})});
  clip.getBoundingClientRect = () => rect(test.clip);
  action.getBoundingClientRect = () => rect(test.action);
  if ("contentWidth" in test) {
    action.style.overflow = "hidden";
    Object.defineProperties(action, {clientWidth:{value:test.action.width},scrollWidth:{value:test.contentWidth},clientHeight:{value:test.action.height},scrollHeight:{value:test.action.height}});
  }
  Object.defineProperties(clip, {clientWidth:{value:test.clip.width},clientHeight:{value:test.clip.height},clientLeft:{value:0},clientTop:{value:0}});
  assert.equal(actionVisibility(action).ok, test.visible, test.name);
  dom.window.close();
}
console.log("Ajv validated bilingual desktop/phone cases; JSDOM checked visible and clipped actions");
