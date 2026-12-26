/** ✅️ The acceptance of a build: every check in its own fresh browser profile with a one-line verdict; the exit code is nonzero when any verdict is bad.
 * usage: accept.mjs <url>   ONLY/SKIP=hang,failing,limit,band,smoke,preview,keyboard,picture,restart,from-v15,from-v18c,from-v19u,search,json,buttons,edit500,copy500,copy1000 */
 * A case named in EXPECTED_BAD is a known fault: its BAD does not fail the run, and its OK asks for the name to be taken off. */
import { execFile, execFileSync, spawn } from "node:child_process";
import { mkdirSync, rmSync, symlinkSync } from "node:fs";
import { tmpdir } from "node:os";
import { fileURLToPath } from "node:url";
import { close, session, shape, sleep, text } from "./checks-lib.mjs";
import { readFileSync, writeFileSync } from "node:fs";

const url = process.argv[2], server = new URL(url).host, port = new URL(url).port;
const here = name => fileURLToPath(new URL(name, import.meta.url));
const SITES = `${process.env.HOME}/.sbc`, FAILING = `${SITES}/saved-sessions/edits500-fails`;
const run = (script, args, env = {}, minutes = 15) => new Promise(done => execFile(process.execPath, [here(script), ...args], { env: { ...Object.fromEntries(Object.entries(process.env).filter(([key]) => key !== "ONLY" && key !== "SKIP")), ...env }, timeout: minutes * 60000, maxBuffer: 1 << 26 }, (error, out, err) => done({ out, failed: error ? (err || error.message).split("\n").find(Boolean) : null })));
const count = s => s.count().catch(() => -1);
const boxes = n => {
  const lines = [];
  for (let i = 0; i < n; i++) {
    const x = (i % 25) * 2, y = -8 - Math.floor(i / 25) * 2;
    lines.push(`o b${i}`);
    for (const [a, b, c] of [[0, 0, 0], [1, 0, 0], [1, 1, 0], [0, 1, 0], [0, 0, 1], [1, 0, 1], [1, 1, 1], [0, 1, 1]]) lines.push(`v ${x + a} ${y + b} ${c}`);
    for (const face of [[1, 4, 3, 2], [5, 6, 7, 8], [1, 2, 6, 5], [2, 3, 7, 6], [3, 4, 8, 7], [4, 1, 5, 8]]) lines.push(`f ${face.map(v => v + i * 8).join(" ")}`);
  }
  return Buffer.from(lines.join("\n") + "\n");
};
const choose = async (s, name, buffer) => {
  const search = s.page.locator("#cad-play-shape").getByPlaceholder("Search entries");
  if (!await search.isVisible().catch(() => false)) await s.page.locator("#cad-play-shape").getByText("Actions", { exact: true }).first().click();
  await search.fill("port"); await sleep(600);
  const [chooser] = await Promise.all([s.page.waitForEvent("filechooser", { timeout: 30000 }), s.page.getByRole("button", { name: "Import CAD File" }).click()]);
  await chooser.setFiles({ name, mimeType: "model/obj", buffer });
};
/** A case in a page of its own profile; a stopped editor is a bad verdict whatever the case found. */
const inPage = body => async () => {
  const s = await session(url);
  try {
    await s.open();
    const verdict = await body(s), stopped = await s.stopped();
    return stopped ? [false, `the editor stopped: ${stopped}${verdict[0] ? "" : `; ${verdict[1]}`}`] : verdict;
  } finally { await s.close(); await close(); }
};

const CASES = {
  hang: inPage(async s => {
    const lines = [];
    s.page.on("console", m => { if (/command-stalled|job session slots|stood at|command stalled/.test(m.text())) lines.push(m.text().replace(/\s+/g, " ").slice(0, 900)); });
    for (let i = 0; i < 25; i++) { const n = await count(s); await s.box(60 + (i * 37) % 170, 310 + (i % 3) * 12); await s.until(x => x.length === n + 1); }
    await s.click(680, 250);
    let steps = 25;
    const took = async to => { for (const t = Date.now(); Date.now() - t < 4000; await sleep(40)) if (await count(s) === to) return true; return false; };
    while (steps < Number(process.env.STEPS ?? 1000)) {
      const n = await count(s);
      for (const [chord, to] of [["Meta+z", n - 1], ["Meta+Shift+z", n]]) {
        await s.page.keyboard.press(chord);
        if (!await took(to)) {
          /* does the lane free itself, and does the next key work without a reload? */
          const at = `${chord} without effect for 4 s after ${steps} steps (${await count(s)} objects, wanted ${to})`, t0 = Date.now();
          while (Date.now() - t0 < 60000 && await count(s) !== to) await sleep(500);
          const late = await count(s) === to ? `it arrived ${Math.round((Date.now() - t0) / 1000) + 4} s after the key` : "it had not arrived after 64 s";
          const held = await count(s); await s.page.keyboard.press(chord === "Meta+z" ? "Meta+Shift+z" : "Meta+z");
          let free = false; for (const t = Date.now(); Date.now() - t < 20000 && !free; await sleep(200)) free = await count(s) !== held;
          for (const line of lines) console.log(`     console: ${line}`);
          return [false, `${at}; ${late}; the next undo/redo ${free ? "works without a reload" : "DOES NOT work"}; ${lines.length} stall lines`];
        }
        steps++;
      }
    }
    return [true, `${steps} steps in one session, no key without effect`];
  }),
  failing: async () => {
    const copy = `${tmpdir()}/accept-failing-${port}`;
    rmSync(copy, { recursive: true, force: true });
    execFileSync("cp", ["-cR", FAILING, copy]);
    for (const gone of ["Default/Cache", "Default/Code Cache", "SingletonLock", "SingletonCookie", "SingletonSocket"]) rmSync(`${copy}/${gone}`, { recursive: true, force: true });
    const { out, failed } = await run("failing-document-run.mjs", ["http://127.0.0.1:8793/", copy, "500"], { SERVER: server });
    rmSync(copy, { recursive: true, force: true });
    const good = /first opening: whole/.test(out) && /undo of an old step: true/.test(out) && /redo: true/.test(out) && /a new box: true/.test(out) && /after a reload: whole/.test(out);
    return [good, failed ?? out.trim().split("\n").join("; ").slice(0, 300)];
  },
  limit: async () => {
    const { out, failed } = await run("import-limit-run.mjs", [url], { CASES: "99|101" });
    const good = /99 boxes into \d+ objects: .*\(99 added\)/.test(out) && /101 boxes into \d+ objects: .*\(0 added\), document unchanged: true \| said: «.*at most 100/.test(out);
    return [good, failed ?? out.replace(/said: «[^»]{120}[^»]*»/g, m => m.slice(0, 120) + "…»").trim().split("\n").join("; ").slice(0, 400)];
  },
  band: inPage(async s => {
    const band = s.page.locator("[data-semio-import-running]");
    const shown = async () => await band.count() ? band.first().isVisible() : false;
    const drop = (name, buffer) => s.page.evaluate(({ sel, name, bytes }) => {
      const box = document.querySelector(sel).getBoundingClientRect(), data = new DataTransfer(); data.items.add(new File([Uint8Array.from(bytes)], name));
      const at = { bubbles: true, cancelable: true, dataTransfer: data, clientX: box.left + 520, clientY: box.top + 300 }, inner = document.elementFromPoint(at.clientX, at.clientY);
      for (const type of ["dragenter", "dragover", "drop"]) inner.dispatchEvent(new DragEvent(type, at));
    }, { sel: shape, name, bytes: [...buffer] });
    /** One accepted import: the band within a second, there until every object is, then gone. */
    const accepted = async (bring, objects) => {
      const n = await count(s), t0 = Date.now();
      await bring();
      const seen = await band.first().waitFor({ state: "visible", timeout: 1000 }).then(() => Date.now() - t0, () => null);
      let gone = null;
      while (await count(s) < n + objects && Date.now() - t0 < 180000) { if (seen !== null && gone === null && !await shown() && await count(s) < n + objects) gone = await count(s) - n; await sleep(500); }
      const arrived = await count(s) === n + objects, last = Date.now(), took = Math.round((last - t0) / 1000);
      while (await shown() && Date.now() - last < 20000) await sleep(250);
      const after = await shown(), lingered = ((Date.now() - last) / 1000).toFixed(1);
      return [seen !== null && gone === null && arrived && !after && lingered <= 6, `band ${seen === null ? "NOT within 1 s" : "at once"}, ${gone === null ? `until all were there (${took} s)` : `GONE when ${gone} of ${objects} were there`}, ${arrived ? "all arrived" : "NOT all arrived"}, ${after ? "STILL there 20 s later" : `gone ${lingered} s after the last`}`];
    };
    const picked = await accepted(() => choose(s, "boxes-99.obj", boxes(99)), 99);
    await choose(s, "boxes-101.obj", boxes(101)); await sleep(20000);
    const stuck = await shown();
    const dropped = await accepted(() => drop("boxes-50.obj", boxes(50)), 50);
    return [picked[0] && dropped[0] && !stuck, `picker 99: ${picked[1]}; refused: ${stuck ? "STILL there" : "gone"}; drop 50: ${dropped[1]}`];
  }),
  smoke: inPage(async s => {
    const n = await count(s);
    await s.box(95, 320);
    const drawn = !!await s.until(x => x.length === n + 1);
    await s.page.keyboard.press("Meta+z");
    const undone = !!await s.until(x => x.length === n);
    await sleep(3000); await s.page.reload(); await s.load();
    const back = await count(s);
    return [drawn && undone && back === n, `opened with ${n}, a box ${drawn}, undo ${undone}, after a reload ${back}`];
  }),
  preview: async () => {
    const { out, failed } = await run("preview-commit-run.mjs", [url]);
    return [!failed && out.includes("preserved exact object identities"), failed ?? out.trim().replaceAll("\n", "; ")];
  },
  keyboard: async () => {
    const { out, failed } = await run("keyboard-access-run.mjs", [url]);
    if (failed) return [false, failed];
    const checks = JSON.parse(out);
    return [checks.length === 5 && checks.every(row => row.passed), checks.map(row => row.name).join("; ")];
  },
  picture: async () => {
    const pictures = process.env.SHOT ? [process.env.SHOT] : [];
    const { out, failed } = await run("last-picture-handover-run.mjs", [url, ...pictures], { ONLY: "plain,closed" });
    const good = !failed && /^plain: picture .*same window places \| objects/m.test(out) && /^closed: no picture/m.test(out);
    return [good, failed ?? out.trim().split("\n").join("; ").slice(0, 300)];
  },
  restart: inPage(async s => {
    await s.box(95, 320); await sleep(4000); await s.settle(); await s.click(680, 250);
    const before = text(await s.snap());
    await Promise.all(s.page.workers().filter(w => w.url().includes("shard-worker")).map(w => w.evaluate(() => { setTimeout(() => { const end = Date.now() + 90000; while (Date.now() < end); }, 0); }).catch(() => {})));
    await sleep(300); await s.page.keyboard.press("Meta+z");
    const shown = () => s.page.evaluate(() => document.body.innerText);
    await sleep(11000); const early = await shown();
    await sleep(14000);
    const button = s.page.locator("[data-semio-command-restart]").getByRole("button", { name: /^Restart$/ });
    if (!/Cancel command/.test(early) || !await button.count()) return [false, `band: "Cancel command" ${/Cancel command/.test(early)}, "Restart" ${!!await button.count()}`];
    await button.click(); await sleep(3000); await s.load(); await sleep(3000);
    const whole = text(await s.snap()) === before;
    return [whole, `"Cancel command" after 11 s, "Restart" after 25 s, pressed: document ${whole ? "complete" : "DIFFERS"}`];
  }),
  edit500: async () => {
    const { out, failed } = await run("large-edit-run.mjs", [url], { ONLY: "duplicate,move,colour,delete" }, 25);
    const lines = out.split("\n").filter(line => /^(duplicate|move|colour|delete): /.test(line));
    const good = lines.length === 4 && lines.every(line => /(whole \(\d+\)|all 500 moved|all recoloured|all gone) after [\d.]+ s, one undo restores it/.test(line));
    return [good, failed ?? lines.map(line => line.split(" | notice")[0]).join("; ").slice(0, 500)];
  },
  copy500: () => copied(500),
  copy1000: () => copied(1000),
  buttons: async () => {
    const { out, failed } = await run("failure-buttons-run.mjs", [url]);
    const lines = out.split("\n").filter(line => /^(OK|BAD) /.test(line));
    return [!failed && lines.length >= 2 && lines.every(line => line.startsWith("OK")), lines.join("; ").slice(0, 500) || failed];
  },
  "from-v15": () => update("site-v15"),
  "from-v18c": () => update("site-v18c"),
  "from-v19u": () => update("site-v19u"),
  search: async () => {
    const english = await run("v17-checks-run.mjs", [url], { ONLY: 'search "group",search "gruppieren",search verb "delete",search verb "löschen",search tool "box",search tool "sphere"' });
    const german = await run("german-search-run.mjs", [url]);
    const lines = `${english.out}\n${german.out}`.split("\n").filter(line => /^(search|de) /.test(line)), bad = lines.filter(line => !/: ok/.test(line));
    return [!english.failed && !german.failed && lines.length >= 12 && bad.length === 0, english.failed ?? german.failed ?? `${lines.length - bad.length}/${lines.length} searches ok${bad.length ? `; ${bad.join("; ").slice(0, 300)}` : ""}`];
  },
  json: async () => {
    const { out, failed } = await run("json-import-run.mjs", [url], { ONLY: "house,small" });
    const lines = out.split("\n").filter(line => /^(house|small): /.test(line));
    return [!failed && lines.length === 2 && lines.every(line => /: ok/.test(line)), failed ?? lines.join("; ").slice(0, 300)];
  },
};

/** The full copy of the 500-object document, or one with `objects` shape objects made from it, imported into a new document. */
async function copied(objects) {
  const full = JSON.parse(readFileSync(here("./full-copy-500.json"), "utf8")), held = full.models.find(m => m.id === "spatial.shape").semioModel;
  const rows = held.elements;
  held.elements = Array.from({ length: objects }, (_, i) => (i < rows.length ? rows[i] : { ...rows[i % rows.length], id: `${rows[i % rows.length].id}-${Math.floor(i / rows.length)}` }));
  const file = `${tmpdir()}/accept-copy-${objects}-${port}.json`;
  writeFileSync(file, JSON.stringify(full));
  const { out, failed } = await run("full-copy-edge-run.mjs", [url, file, String(objects), "new"], { VERIFY_RELOAD: "1" });
  rmSync(file, { force: true });
  const line = out.split("\n").find(row => /^\d+ objects/.test(row)) ?? failed ?? out.slice(0, 300);
  const [, from, to] = /: (\d+) → (\d+) after/.exec(line) ?? [];
  return [!failed && to !== undefined && Number(to) - Number(from) === objects && out.includes(`reload preserved ${to} exact objects`), line.slice(0, 300)];
}

/** A document made on an older build, opened by this one at the same address: a server of its own serves a link this check points at one site and then the other. */
async function update(old) {
  const served = execFileSync("sh", ["-c", `ps -o command= -p $(lsof -nP -tiTCP:${port} -sTCP:LISTEN | head -1)`]).toString().trim().split(" -d ")[1];
  const link = `${tmpdir()}/accept-site-${port}`, own = old === "site-v15" ? 8806 : old === "site-v18c" ? 8807 : 8808;
  rmSync(link, { force: true }); symlinkSync(`${SITES}/${old}`, link);
  const host = spawn("python3", ["-I", "-m", "http.server", String(own), "--bind", "127.0.0.1", "-d", link], { stdio: "ignore" });
  try {
    await sleep(1500);
    const { out, failed } = await run("version-change-run.mjs", [`http://127.0.0.1:${own}/`, link, `${SITES}/${old}`, served, "10"], {}, 20);
    const good = /all back: true, same places: true, page changed: true/.test(out) && /drawn on the new site: 6 of 6/.test(out) && /reload on the new site, all back: true/.test(out) && !/^(undo of|redo)\b.*false/m.test(out);
    return [good, failed ?? out.split("\n").filter(line => /^(old|new|drawn|reload|undo|redo)/.test(line)).join("; ").slice(0, 400)];
  } finally { host.kill(); rmSync(link, { force: true }); }
}

const list = value => value?.split(",");
const only = list(process.env.ONLY), skip = list(process.env.SKIP) ?? [];
for (const name of [...(only ?? []), ...skip]) if (!Object.hasOwn(CASES, name)) throw new Error(`Unknown acceptance case ${name}`);
const selected = (only ?? Object.keys(CASES)).filter(name => !skip.includes(name)).map(name => [name, CASES[name]]);
if (!selected.length) throw new Error("No acceptance cases selected");
let bad = 0;
for (const [name, check] of selected) {
  const t0 = Date.now();
  const [good, said] = await check().catch(error => [false, `could not run: ${error.message.split("\n")[0].slice(0, 200)}`]);
  if (!good) bad++;
  console.log(`${good ? "OK  " : "BAD "} ${name} (${Math.round((Date.now() - t0) / 1000)} s): ${said}`);
}
console.log(bad ? `${bad} verdict(s) bad` : "all verdicts good");
process.exit(bad ? 1 : 0);
