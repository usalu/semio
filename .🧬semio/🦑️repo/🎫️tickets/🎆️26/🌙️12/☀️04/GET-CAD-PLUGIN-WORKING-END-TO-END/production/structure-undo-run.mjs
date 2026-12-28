/** 🗂️ Steps in the document structure mixed with drawing: a layer, a construction plane, an annotation. Each is added and a box drawn (a: structure
 * first, b: box first), then undo, undo, redo, redo: the last one done must go first. The same again with a reload after the two steps.
 * The panel draws only the rows in view, so it is read in a tall window.
 * usage: structure-undo-run.mjs <url>   ONLY/SKIP=layer-a,layer-b,plane-a,…, and …-reload; SHOT=<prefix> */
import { check, close, sleep } from "./checks-lib.mjs";

const url = process.argv[2];
const tab = async (s, name) => { await s.page.locator("[data-slot=panel-tab-button]").filter({ hasText: name }).click(); await sleep(1200); };
/** What the artifact panel lists of each kind, and how many objects are drawn. */
const state = async s => {
  await s.page.setViewportSize({ width: 1400, height: 4000 });
  await tab(s, "Artifact");
  const listed = await s.page.evaluate(() => [...document.querySelectorAll("[data-slot=panel-content]")].map(e => e.innerText.replace(/\n+/g, "|")).join("|"));
  await tab(s, "Artifact");
  await s.page.setViewportSize({ width: 1400, height: 900 });
  await sleep(1000);
  const section = (from, to) => { const at = listed.indexOf(from); if (at < 0) return ""; const rest = listed.slice(at + from.length); const end = Math.min(...to.map(t => rest.indexOf(t)).filter(i => i >= 0), rest.length); return rest.slice(0, end); };
  const times = (text, word) => text.split(word).length - 1;
  return { box: await s.count(), layer: times(section("LAYERS|", ["ANNOTATIONS|", "CONSTRUCTION PLANES|"]), "Move selection here"), note: times(section("ANNOTATIONS|", ["CONSTRUCTION PLANES|"]), "|Delete"), plane: times(listed, "Draw on this plane") };
};
const panelButton = async (s, name) => {
  await s.page.locator("#cad-play-shape").getByText("Actions", { exact: true }).first().click(); await sleep(700);
  await s.page.locator("#cad-play-shape").getByPlaceholder("Search entries").fill(name); await sleep(600);
  await s.page.locator("#cad-play-shape button").filter({ hasText: name }).first().click(); await sleep(1200);
};
const add = {
  layer: async s => { await s.settle(); await s.click(20, 250); await tab(s, "Inspection"); await s.page.getByText("Add layer", { exact: true }).first().click(); await sleep(2000); await tab(s, "Inspection"); },
  plane: async s => { await panelButton(s, "Plane from Three Points"); for (const at of [[150, 340], [260, 380], [240, 290]]) await s.click(...at); await sleep(2000); await s.settle(); },
  note: async s => { await s.interaction("note"); await s.click(150, 340); await s.click(230, 300); await s.page.keyboard.type("Hello", { delay: 60 }); await s.page.keyboard.press("Enter"); await sleep(2000); await s.settle(); },
};
const box = async s => { await s.settle(); await s.box(95, 320); await s.settle(); };
const changed = (from, to) => Object.keys(from).filter(k => from[k] !== to[k]).map(k => `${k} ${to[k] > from[k] ? "came" : "went"}`).join(" and ") || "nothing";
for (const kind of ["layer", "plane", "note"]) for (const order of ["a", "b"]) for (const reload of [false, true]) await check(url, `${kind}-${order}${reload ? "-reload" : ""}`, async s => {
  await s.open();
  const [first, second] = order === "a" ? [kind, "box"] : ["box", kind];
  const start = await state(s);
  for (const step of [first, second]) {
    const before = await state(s);
    await (step === "box" ? box(s) : add[step](s));
    const after = await state(s);
    if (after[step] !== before[step] + 1) return `NOT POSSIBLE: adding the ${step}: ${changed(before, after)}; ${await s.said()}`;
  }
  if (reload) await s.reload();
  const wanted = [["Meta+z", `${second} went`], ["Meta+z", `${first} went`], ["Meta+Shift+z", `${first} came`], ["Meta+Shift+z", `${second} came`]];
  const seen = [];
  let before = await state(s), ok = true;
  for (const [key, want] of wanted) {
    await s.page.locator("#cad-play-shape .semio-world-3d-host").focus().catch(() => {});
    await s.said();
    await s.page.keyboard.press(key); await sleep(3000);
    const after = await state(s), got = changed(before, after);
    ok &&= got === want;
    seen.push(got === "nothing" ? `nothing (${(await s.said()).slice(0, 60) || "silent"})` : got);
    before = after;
  }
  const words = `add ${first}, add ${second}: undo → ${seen[0]}; undo → ${seen[1]}; redo → ${seen[2]}; redo → ${seen[3]}`;
  return ok ? `ok — ${words}` : `WRONG — ${words}`;
});
await close();
