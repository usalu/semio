/** 🧰 Checks a material commit against the current stale-property-draft contract. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";

const path=resolve(import.meta.dirname,"ifc2x3-direct-material-browser.test.ts");
const source=readFileSync(path,"utf8");
const first=source.indexOf('test("material commit preserves an unrelated unapplied earlier property draft"');
const last=source.indexOf('\ntest("an unrelated property commit',first);
assert.ok(first>0&&last>first);
let caseSource=source.slice(first,last);
const once=(from:string,to:string)=>{
  assert.equal(caseSource.split(from).length,2,from);
  caseSource=caseSource.replace(from,()=>to);
};
once('const page=await browser.newPage();','const page=await browser.newPage({acceptDownloads:true});');
once('await page.locator("#property-apply").click();await page.waitForFunction(()=>document.querySelector("#property-status")?.textContent?.includes("revision changed"));expect(await page.locator("#property-value").inputValue()).toBe("Pending fire rating")',`
  expect(await page.locator("#property-apply").isDisabled()).toBe(true);
  expect(await page.locator("#property-value").getAttribute("readonly")).not.toBeNull();
  expect(await page.locator("#property-status").textContent()).toBe("Model changed. Your draft is retained. Inspect properties to refresh.");
  await page.locator("#inspect-properties").click();
  await page.locator("#diagnostic-navigation-keep").click();
  expect(await page.locator("#property-value").inputValue()).toBe("Pending fire rating");
  expect(await page.locator("#property-apply").isDisabled()).toBe(true);
  const bytes=await readFile(fixture,"utf8"),changed=bytes.replace("#52=IFCMATERIAL('concrete_reinforced_in-situ');","#52=IFCMATERIAL('Edited concrete');");
  expect(changed).not.toBe(bytes);
  const [file]=await Promise.all([page.waitForEvent("download"),page.locator("#export").click()]);
  expect(await readFile(await file.path(),"utf8")).toBe(changed);
  await page.locator("#inspect-properties").click();
  await page.locator("#diagnostic-navigation-discard").click();
  await page.locator("#property-selector").selectOption("o:50:49:47");
  expect(await page.locator("#property-value").inputValue()).not.toBe("Pending fire rating");
  await page.locator("#earlier-property-check").click();
  await page.locator("#property-value:not([readonly])").waitFor();
`);
const patched=source.slice(0,first)+caseSource+source.slice(last);
const shareStart=patched.indexOf('test("a shared material is clearly refused without an edit form"'),shareEnd=patched.indexOf('\ntest("material commit',shareStart);
assert.ok(shareStart>0&&shareEnd>shareStart);
let shared=patched.slice(shareStart,shareEnd);
const sharedOnce=(from:string,to:string)=>{
  assert.equal(shared.split(from).length,2,from);
  shared=shared.replace(from,()=>to);
};
sharedOnce('a shared material is clearly refused without an edit form','a shared material refuses in-place rename while private reassignment changes one reference');
sharedOnce('page=await browser.newPage();','page=await browser.newPage({acceptDownloads:true});expect(text).not.toBe(raw);');
sharedOnce('await page.waitForFunction(()=>document.querySelector("#material-status")?.textContent?.includes("shared or unavailable"));expect(await page.locator("#create-material-assignment").isHidden()).toBe(true)',`
  await page.waitForFunction(()=>document.querySelector("#material-status")?.textContent?.includes("original material remains unchanged"));
  await page.locator("#material-create-title").click();
  expect(await page.locator("#material-create-name").isHidden()).toBe(true);
  expect(await page.locator("#material-edit-mode").isHidden()).toBe(true);
  const target=page.locator("#material-create-existing");
  expect(await target.isVisible()).toBe(true);
  await target.selectOption("217");
  await page.locator("#material-create-apply:enabled").click();
  await page.locator("#undo:enabled").waitFor();
  const expected=text.replace("(#44),#52);","(#44),#217);");
  expect(expected).not.toBe(text);
  const [file]=await Promise.all([page.waitForEvent("download"),page.locator("#export").click()]);
  expect(await readFile(await file.path(),"utf8")).toBe(expected);
`);
const contents=patched.slice(0,shareStart)+shared+patched.slice(shareEnd);
console.log(JSON.stringify({changed:path,before:createHash("sha256").update(source).digest("hex"),after:createHash("sha256").update(contents).digest("hex")}));
if(process.env.IFC_STALE_MATERIAL_CAPTURE==="1"){
  await Bun.write(resolve(import.meta.dirname,"🗑️generated/ifc2x3-direct-material-r359.test.ts"),contents);
}
Bun.plugin({name:"material-stale-property-regression",setup(builder){
  builder.onLoad({filter:/ifc2x3-direct-material-browser\.test\.ts$/u},args=>{
    if(args.path===path)return {contents,loader:"ts",resolveDir:import.meta.dirname};
  });
}});
