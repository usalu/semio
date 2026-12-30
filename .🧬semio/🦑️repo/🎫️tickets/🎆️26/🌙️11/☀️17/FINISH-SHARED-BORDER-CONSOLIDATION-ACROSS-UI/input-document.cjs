const assert = require("node:assert/strict");
const cases = require("./../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🎛️editor-controls/document-events.json");
const bundle = require("esbuild").buildSync({entryPoints:["🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/⌨️editor-input/🟦️.ts"], bundle:true, write:false, globalName:"input"}).outputFiles[0].text;
async function run() {
  const browser = await require("playwright").chromium.launch({channel:"chromium",headless:true,args:["--disable-gpu"]});
  try {
    const page = await browser.newPage();
    await page.setContent('<iframe></iframe>');
    await page.addScriptTag({content:bundle});
    const result = await page.evaluate(() => {
      const other = document.querySelector("iframe").contentWindow;
      const pane = other.document.createElement("section");
      pane.dataset.slot = "window";
      pane.dataset.active = "true";
      pane.innerHTML = "<canvas></canvas><input>";
      other.document.body.append(pane);
      const canvas = pane.firstChild;
      const result = [];
      for (const [target, origin] of Object.entries({window:other,document:other.document,otherWindow:window,otherDocument:document,otherBody:document.body})) {
        const event = new KeyboardEvent("keydown",{key:"Escape"});
        origin.dispatchEvent(event);
        result.push({target,owned:input.editorOwnsEscape(canvas,event)});
      }
      let error = null;
      try { input.capturePointerIfDownV1(canvas, 99999); } catch (e) { error = e.name; }
      result.push({target:"expiredPointer",error});
      document.body.append(pane);
      pane.lastChild.focus();
      pane.addEventListener("keydown",event => window.kept = !input.editorOwnsEscape(canvas,event));
      return result;
    });
    await page.keyboard.press("Escape");
    assert.equal(await page.evaluate(()=>window.kept),true);
    assert.deepEqual(result,cases);
    console.log("Chromium passed",cases.length,"document cases and adopted input Escape");
  } finally { await browser.close(); }
}
run().catch(e=>{ console.error(e); process.exitCode=1; });
