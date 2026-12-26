/** 🚫️ Imports that have to fail, by the picker and by a drop, in English and German: what is said, how many notices per fault, and that the document is unchanged.
 * usage: import-refusal-run.mjs <url>   ONLY=old,boxes,step,empty,cancel-choice,cancel-import; WAYS=picker,drop; LANGS=en,de */
import { readFileSync } from "node:fs";
import { close, session, shape, sleep, text } from "./checks-lib.mjs";

const url = process.argv[2];
const boxes = n => {
  const lines = [];
  for (let i = 0; i < n; i++) {
    const x = (i % 25) * 2, y = -8 - Math.floor(i / 25) * 2, b = i * 8;
    lines.push(`o box_${i + 1}`);
    for (const [dx, dy, dz] of [[0, 0, 0], [1, 0, 0], [1, 1, 0], [0, 1, 0], [0, 0, 1], [1, 0, 1], [1, 1, 1], [0, 1, 1]]) lines.push(`v ${x + dx} ${y + dy} ${dz}`);
    for (const face of [[1, 4, 3, 2], [5, 6, 7, 8], [1, 2, 6, 5], [2, 3, 7, 6], [3, 4, 8, 7], [4, 1, 5, 8]]) lines.push(`f ${face.map(v => v + b).join(" ")}`);
  }
  return Buffer.from(lines.join("\n") + "\n");
};
const FAULTS = {
  old: { name: "old.json", buffer: readFileSync(new URL("./import-refusal-v17.json", import.meta.url)) },
  boxes: { name: "boxes-600.obj", buffer: boxes(600) },
  step: { name: "notes.step", buffer: Buffer.from("These are only notes.\n") },
  empty: { name: "empty.obj", buffer: Buffer.alloc(0) },
  "cancel-choice": null,
  "cancel-import": { name: "boxes-600.obj", buffer: boxes(600) },
};
const list = (value, all) => value?.split(",") ?? all;
const german = async s => {
  await s.page.getByText("View", { exact: true }).first().click(); await sleep(700);
  await s.page.locator("[role^=menuitem]").filter({ hasText: "Set Locale" }).first().click(); await sleep(1500);
  await s.page.getByRole("combobox", { name: "Language" }).click(); await sleep(800);
  await s.page.getByRole("option", { name: /Deutsch|German/ }).click(); await sleep(800);
  await s.page.getByText("Execute", { exact: true }).click(); await sleep(5000);
  await s.settle(); await s.click(20, 250); await sleep(800);
};
/** Every notice that appears, once per element that carries it: two boxes with the same words count twice. */
const watch = page => page.evaluate(() => {
  const seen = new WeakMap(); window.__notices = [];
  const look = () => {
    for (const node of document.querySelectorAll("[role=alert],[role=status]")) {
      const said = (node.innerText ?? "").replace(/\s+/g, " ").replace(/…+/g, "").replace(/\b(Close|Schließen)$/, "").trim();
      if (said && seen.get(node) !== said && !/^(local only|nur lokal|Saved in this browser\.|In diesem Browser gespeichert\.|Undo|Redo|Rückgängig|Wiederholen)$/.test(said)) { seen.set(node, said); window.__notices.push(said.slice(0, 260)); }
    }
  };
  new MutationObserver(look).observe(document.body, { subtree: true, childList: true, characterData: true });
});
for (const lang of list(process.env.LANGS, ["en", "de"])) for (const way of list(process.env.WAYS, ["picker", "drop"])) for (const fault of list(process.env.ONLY, Object.keys(FAULTS))) {
  const file = FAULTS[fault];
  if (way === "drop" && fault === "cancel-choice") continue;
  const s = await session(url);
  try {
    await s.open(); if (lang === "de") await german(s);
    const before = await s.snap();
    await watch(s.page); s.logs.length = 0;
    if (way === "picker") {
      const search = s.page.locator("#cad-play-shape").getByPlaceholder(/Search entries|Einträge suchen/);
      if (!await search.isVisible().catch(() => false)) await s.page.locator("#cad-play-shape").getByText(/^(Actions|Aktionen)$/).first().click();
      await search.fill("port"); await sleep(600);
      const [chooser] = await Promise.all([s.page.waitForEvent("filechooser", { timeout: 20000 }), s.page.getByRole("button", { name: /Import CAD File|CAD-Datei importieren/ }).click()]);
      await chooser.setFiles(file ? { name: file.name, mimeType: "application/octet-stream", buffer: file.buffer } : []);
    } else await s.page.evaluate(({ sel, name, bytes }) => {
      const box = document.querySelector(sel).getBoundingClientRect(), data = new DataTransfer(); data.items.add(new File([Uint8Array.from(bytes)], name));
      const at = { bubbles: true, cancelable: true, dataTransfer: data, clientX: box.left + 100, clientY: box.top + 300 }, inner = document.elementFromPoint(at.clientX, at.clientY);
      for (const type of ["dragenter", "dragover", "drop"]) inner.dispatchEvent(new DragEvent(type, at));
    }, { sel: shape, name: file.name, bytes: [...file.buffer] });
    const start = Date.now();
    let cancelled = fault !== "cancel-import";
    const failed = () => s.page.evaluate(() => window.__notices.some(n => /could not|refus|fail|cancel|nicht|abgebrochen|fehlgeschlagen/i.test(n)));
    while (Date.now() - start < (/600/.test(file?.name ?? "") ? 320000 : 25000)) {
      await sleep(1000);
      if (!cancelled && Date.now() - start > 8000) {
        const button = s.page.getByRole("button", { name: /^(Cancel|Abbrechen)/ }).first();
        cancelled = true;
        console.log(`  cancel button ${await button.count() ? "pressed" : "NOT OFFERED"}`); if (await button.count()) await button.click().catch(() => {});
      }
      if (await failed()) break;
    }
    await sleep(6000);
    const notices = await s.page.evaluate(() => window.__notices.filter(n => !/Step: Ready|Schritt: Bereit|Matches:|Treffer:|selected|ausgewählt/.test(n)));
    const after = await s.snap();
    console.log(`${lang} ${way} ${fault}: ${Math.round((Date.now() - start) / 1000)} s | document ${text(after) === text(before) ? "unchanged" : `CHANGED ${before.length} → ${after.length}`} | ${notices.length} notices: ${notices.map(n => `«${n}»`).join(" ")} | stopped: ${await s.stopped()}`);
  } catch (error) {
    console.log(`${lang} ${way} ${fault}: NOT POSSIBLE: ${error.message.split("\n")[0].slice(0, 200)}`);
  }
  await s.close();
}
await close();
