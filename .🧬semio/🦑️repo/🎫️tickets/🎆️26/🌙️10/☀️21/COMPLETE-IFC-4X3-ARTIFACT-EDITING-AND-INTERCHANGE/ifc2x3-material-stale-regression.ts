/** 🧾 Keeps current owner eligibility and unapplied material-adjacent property drafts under test. */
import assert from "node:assert/strict";

/** 🛠️ Adds the verified stale-ownership expectations to the guarded registered material case. */
export function withStalePropertyRegression(source:string):string {
  const first=source.indexOf('test("material commit preserves an unrelated unapplied earlier property draft"');
  const last=source.indexOf('\ntest("an unrelated property commit',first);
  assert.ok(first>0&&last>first);
  let current=source.slice(first,last);
  const once=(from:string,to:string)=>{
    assert.equal(current.split(from).length,2,from);
    current=current.replace(from,()=>to);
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
    const bytes=await readFile(fixture,"utf8");
    const changed=bytes.replace("#52=IFCMATERIAL('concrete_reinforced_in-situ');","#52=IFCMATERIAL('Edited concrete');");
    expect(changed).not.toBe(bytes);
    const [download]=await Promise.all([page.waitForEvent("download"),page.locator("#export").click()]);
    expect(await readFile(await download.path(),"utf8")).toBe(changed);
    await page.locator("#inspect-properties").click();
    await page.locator("#diagnostic-navigation-discard").click();
    await page.locator("#property-selector").selectOption("o:50:49:47");
    expect(await page.locator("#property-value").inputValue()).not.toBe("Pending fire rating");
    await page.locator("#earlier-property-check").click();
    await page.locator("#property-value:not([readonly])").waitFor();
  `);
  return source.slice(0,first)+current+source.slice(last);
}
