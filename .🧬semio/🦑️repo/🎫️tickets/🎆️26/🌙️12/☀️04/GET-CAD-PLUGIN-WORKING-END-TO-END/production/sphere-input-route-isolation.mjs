import { close, session, sleep } from "./checks-lib.mjs";

const url = process.argv[2];
async function observe(s) {
  return {
    step: await s.step(),
    input: await s.page.locator("#cad-play-shape input[placeholder]").evaluate(node => ({ value: node.value, focused: document.activeElement === node, placeholder: node.placeholder })),
    status: await s.page.locator("#cad-play-shape [data-slot='engagement-status-item']").allTextContents(),
    choices: await s.page.locator("#cad-play-shape button").allTextContents(),
    valueRows: await s.page.locator("#cad-play-shape button[data-slot='window-tool-value']").evaluateAll(nodes => nodes.map(node => ({ text: node.innerText.trim(), pressed: node.getAttribute("aria-pressed"), state: node.getAttribute("data-state"), html: node.outerHTML.slice(0, 500) }))),
    preview: await s.page.locator("#cad-play-shape .semio-world-3d-host").getAttribute("data-engagement-preview-json"),
    objects: await s.snap().then(rows => rows.map(({ id, geometry }) => ({ id, geometry }))),
  };
}

async function run(route) {
  const s = await session(url);
  try {
    await s.page.addInitScript(() => {
      window.__cadInputEvents = [];
      window.addEventListener("keydown", event => {
        const record = { phase: "window-capture", key: event.key, target: event.target?.tagName, slot: event.target?.getAttribute?.("data-slot"), value: event.target?.value, defaultPrevented: event.defaultPrevented };
        window.__cadInputEvents.push(record);
        setTimeout(() => window.__cadInputEvents.push({ ...record, phase: "after-keydown", defaultPrevented: event.defaultPrevented, cancelBubble: event.cancelBubble }), 0);
      }, true);
      document.addEventListener("keydown", event => window.__cadInputEvents.push({ phase: "document-capture", key: event.key, target: event.target?.tagName, slot: event.target?.getAttribute?.("data-slot"), value: event.target?.value, defaultPrevented: event.defaultPrevented }), true);
    });
    await s.open();
    await s.newDocument();
    await s.interaction("sphere");
    const before = await s.snap();
    await s.click(90, 330);
    await sleep(400);
    const afterFirst = await observe(s);
    const pickerEvidence = await s.page.evaluate(() => {
      const button = [...document.querySelectorAll("#cad-play-shape button")].find(node => /^Diameter:/.test(node.innerText.trim()));
      const rect = button?.getBoundingClientRect();
      const chain = [];
      for (let node = button; node && chain.length < 6; node = node.parentElement) chain.push({ tag: node.tagName, slot: node.getAttribute("data-slot"), cls: node.className?.toString().slice(0, 140), html: node.outerHTML.slice(0, 600) });
      const x = rect ? rect.left + rect.width / 2 : 0;
      const y = rect ? rect.top + rect.height / 2 : 0;
      return { rect: rect && { x: rect.x, y: rect.y, width: rect.width, height: rect.height, center: { x, y } }, hit: document.elementsFromPoint(x, y).slice(0, 6).map(node => ({ tag: node.tagName, slot: node.getAttribute("data-slot"), cls: node.className?.toString().slice(0, 140), text: node.innerText?.trim().slice(0, 80) })), chain };
    });
    let pickerPointerError = null;
    if (route === "picker-pointer") {
      try { await s.page.getByRole("button", { name: /^Diameter:/ }).click({ timeout: 2500 }); } catch (error) { pickerPointerError = error.message.split("\n")[0]; }
    }
    if (route === "picker-keyboard") {
      const diameter = s.page.getByRole("button", { name: /^Diameter:/ });
      await diameter.focus();
      await diameter.press("Enter");
    }
    if (route === "physical") await s.page.keyboard.press("d");
    const afterArm = await observe(s);
    if (route === "inline") await s.page.locator("#cad-play-shape input[placeholder]").fill("d 2.75");
    else await s.page.keyboard.type("2.75");
    const afterType = await observe(s);
    await s.page.keyboard.press("Enter");
    await sleep(800);
    const afterEnter = await observe(s);
    const inputEvents = await s.page.evaluate(() => window.__cadInputEvents);
    return { route, pickerPointerError, pickerEvidence, afterFirst: { step: afterFirst.step, input: afterFirst.input }, afterArm: { step: afterArm.step, input: afterArm.input, choices: afterArm.choices }, afterType: { step: afterType.step, input: afterType.input }, afterEnter: { step: afterEnter.step, input: afterEnter.input }, newObjects: afterEnter.objects.filter(object => !before.some(old => old.id === object.id)).map(object => ({ id: object.id, geometry: object.geometry })), inputEvents, logs: s.logs };
  } finally {
    await s.close();
  }
}

try {
  for (const route of (process.argv[3]?.split(",") ?? ["picker-pointer", "picker-keyboard", "inline", "physical"])) {
    try { console.log(JSON.stringify(await run(route))); } catch (error) { console.log(JSON.stringify({ route, error: error.message.split("\n")[0] })); }
  }
} finally {
  await close();
}
