/** 🧱️ basics: every basic function of a drawing program, each with one real input and one proof read from the document or the export. Rows start from a fresh drawing and none depends on another. */
import assert from "node:assert/strict";
import { isDeepStrictEqual } from "node:util";

/** 🔎️ The paths whose values differ between two documents. */
export const changed = (now, was, at = "") => {
  if (isDeepStrictEqual(now, was)) return [];
  if (!now || !was || typeof now !== "object" || typeof was !== "object") return [at];
  return [...new Set([...Object.keys(now), ...Object.keys(was)])].flatMap(key => changed(now[key], was[key], at ? `${at}.${key}` : key));
};
const ABSENT = /offers no|is not labelled|no longer declares|Unknown|no such|waiting for (locator|getBy)|locator\.[a-zA-Z]+: Timeout|Visible button required/i;
const first = error => String(error.message ?? error).split("\n")[0];

/** 🧱️ Registers one journey per basic function. */
export function registerBasics(journey, kit) {
  const { a, b, three: wide, fixture, all, ids, byId, box, colour, near, penPath, writeText, stroke, delay, mod, manifest, at } = kit;
  const rows = [], three = wide.map(([from, to]) => [[from[0] * 0.85, from[1]], [to[0] * 0.85, to[1]]]);
  const touched = pattern => (d, w) => changed(d, w).some(path => pattern.test(path));
  const layers = d => d.layers.length;
  const same = values => values.every(value => near(value, values[0]));
  const moved = (dx, dy) => (d, w) => w.layers.every(was => { const n = box(byId(d, was.id)), o = box(was); return Math.sign(Math.round((n.x - o.x) * 1000)) === dx && Math.sign(Math.round((n.y - o.y) * 1000)) === dy; });
  /** 🗣️ Every sentence the page announces from now on, also one that is gone again when the proof is read, and every refusal it only logs. */
  const listen = async s => {
    await s.page.evaluate(() => {
      const read = () => [...document.querySelectorAll('[role="status"],[role="alert"]')].map(e => e.textContent.replace(/\s+/g, " ").trim()).filter(Boolean);
      const before = new Set(read()), said = window.__basics = new Set();
      new MutationObserver(() => { for (const text of read()) if (!before.has(text)) said.add(text); }).observe(document.body, { childList: true, subtree: true, characterData: true });
    }).catch(() => undefined);
    const mark = s.warnings.length;
    return async () => {
      const shown = await s.page.evaluate(() => [...(window.__basics ?? [])]).catch(() => []);
      const refused = s.warnings.slice(mark).filter(line => /refused|fault/i.test(line)).map(line => line.replace(/^.*?(refused: )/, "$1"));
      return { shown: shown.join(" / ").slice(0, 200), refused: [...new Set(refused)].join(" / ").slice(0, 200) };
    };
  };
  const quiet = (heard, paths = "nothing changed") => heard.shown ? ["does nothing", `said "${heard.shown}"`] : ["silent", heard.refused ? `only the log says: ${heard.refused}` : `${paths} and nothing was said`];
  const fault = (verdict, detail) => Object.assign(Error(`${verdict}: ${detail}`), { verdict });
  const failed = error => fault(ABSENT.test(error.message) ? "missing" : "wrong", `the input failed: ${first(error)}`);
  const selectAll = async s => { await s.key(`${mod}+a`); await delay(500); };
  const create = async s => { await s.page.getByRole("dialog").getByRole("button", { name: { en: "Create", de: "Erstellen" }[s.locale], exact: true }).click(); await delay(4000); };

  const setups = {
    empty: async () => {},
    one: async s => { const id = await s.shape(a); await s.pick(id); },
    two: async s => { await s.shape(a); await s.shape(b); await selectAll(s); },
    three: async s => { for (const shape of three) await s.shape(shape); await selectAll(s); },
    first: async s => { const made = []; for (const shape of three) made.push(await s.shape(shape)); await s.pick(made[0]); },
    last: async s => { const made = []; for (const shape of three) made.push(await s.shape(shape)); await s.pick(made[2]); },
    overlap: async s => { for (const shape of fixture.overlap) await s.shape(shape); await selectAll(s); },
    group: async s => { await setups.two(s); await s.key(`${mod}+g`); const d = await s.expect("a group", d => d.layers.length === 1); await s.pick(d.layers[0].id); },
    path: async s => { const id = await penPath(s); await s.tool("selectDirect", "v"); await s.pick(id); },
    paths: async s => { await s.tool("pen", "p"); await s.click([0.3, 0.3]); await s.click([0.45, 0.3]); await s.key("Enter"); await s.click([0.55, 0.5]); await s.click([0.7, 0.5]); await s.key("Enter"); await s.expect("two open paths", d => d.layers.length === 2); await s.tool("selectDirect", "v"); await selectAll(s); },
    text: async s => { const id = await writeText(s); await s.tool("selectDirect", "v"); await s.pick(id); },
    image: async s => {
      const png = Buffer.from(await s.page.evaluate(() => { const c = document.createElement("canvas"); c.width = 40; c.height = 30; const g = c.getContext("2d"); g.fillStyle = "#e0401f"; g.fillRect(0, 0, 40, 30); return c.toDataURL("image/png").split(",")[1]; }), "base64");
      const form = await s.form("addLayer", "document");
      await form.arg("kind").click();
      await s.page.getByRole("option", { name: s.term("kind_image"), exact: true }).click();
      const [chooser] = await Promise.all([s.page.waitForEvent("filechooser"), form.execute.click()]);
      await chooser.setFiles({ name: "basics.png", mimeType: "image/png", buffer: png });
      const d = await s.expect("an image", d => d.layers.length === 1);
      await s.pick(d.layers[0].id);
    },
  };
  const prepared = async (s, setup) => {
    try { await (typeof setup === "string" ? setups[setup] : setup)(s); }
    catch (error) { throw fault("setup failed", first(error)); }
  };

  /** 📝️ A row whose proof is a change of the exported document. */
  const edit = (area, name, setup, act, proof, wait = 8000) => rows.push({ area, name, run: async s => {
    await prepared(s, setup);
    const before = await s.doc(), heard = await listen(s);
    try { await act(s, before); }
    catch (error) { throw failed(error); }
    const deadline = Date.now() + wait;
    let after, why = "";
    for (;;) {
      await delay(500);
      after = await s.doc();
      try { if (proof(after, before) !== false) return s.fact("works"); why = ""; } catch (error) { why = first(error); }
      if (Date.now() > deadline) break;
    }
    const told = await heard(), paths = changed(after, before);
    if (!paths.length) throw fault(...quiet(told));
    throw fault("wrong", `changed ${paths.slice(0, 6).join(", ")}${why ? ` (${why})` : ""}${told.shown ? `; said "${told.shown}"` : ""}${told.refused ? `; log: ${told.refused}` : ""}`);
  } });
  /** 🔭️ A view change shows in the document only through what the same screen drag then draws. */
  const probe = async s => { const kept = layers(await s.doc()), id = await s.shape(a); const found = box(byId(await s.doc(), id)); await s.key(`${mod}+z`); await s.expect("the drawing as before", d => layers(d) === kept); return found; };
  const view = (area, name, prepare, act, holds) => rows.push({ area, name, run: async s => {
    await prepared(s, prepare);
    const was = await probe(s), heard = await listen(s);
    try { await act(s); }
    catch (error) { throw failed(error); }
    await delay(1500);
    const now = await probe(s);
    if (holds(now, was)) return s.fact("works");
    const told = await heard();
    if (isDeepStrictEqual(now, was)) throw fault(...quiet(told, "the same drag draws the same"));
    throw fault("wrong", `the same drag drew ${JSON.stringify(was)} before and ${JSON.stringify(now)} after ${told.shown}`);
  } });
  const none = async () => {}, out = async s => { await s.key(`${mod}+-`); await s.key(`${mod}+-`); };
  const smaller = (now, was) => now.w < was.w * 0.95, larger = (now, was) => now.w > was.w * 1.05, refit = (now, was) => !isDeepStrictEqual(now, was), panned = (now, was) => !near(now.x, was.x, 2) && near(now.w, was.w, 1);
  const views = { zoomIn: [none, smaller], zoomOut: [none, larger], zoomActual: [out, (now, was) => !near(now.w, was.w, 1)], fitArtboard: [out, refit], fitDrawing: [out, refit], fitSelection: [async s => { await setups.one(s); await out(s); }, refit] };

  //#region 🎛️Selection operations
  const order = expected => (d, w) => ids(d).join() === expected.map(index => ids(w)[index]).join();
  const aligned = edge => d => same(d.layers.map(box).map(edge));
  const spread = (from, size) => d => { const l = d.layers.map(box).sort((x, y) => x[from] - y[from]); return near(l[1][from] - l[0][from] - l[0][size], l[2][from] - l[1][from] - l[1][size], 1); };
  const turned = d => { const r = Math.abs(Number(d.layers[0].transform.rotation)); return near(r, 90, 0.01) || near(r, 270, 0.01) || near(r, Math.PI / 2, 0.001) || near(r, 3 * Math.PI / 2, 0.001); };
  const cx = v => v.x + v.w / 2, cy = v => v.y + v.h / 2;
  const edges = { Left: v => v.x, Center: cx, Right: v => v.x + v.w, Top: v => v.y, Middle: cy, Bottom: v => v.y + v.h };
  const geometry = touched(/transform|rect|ellipse|segments/);
  const after = (setup, chord, what, predicate) => async s => { await setups[setup](s); await s.key(chord); await s.expect(what, predicate); };
  const textOnPath = async s => { await setups.path(s); await writeText(s); await s.tool("selectDirect", "v"); await selectAll(s); };
  const bold = async s => { await setups.text(s); await s.choose("fontFamily.input", s.term("font_libertinus_serif")); await delay(1500); };
  const operations = {
    group: ["two", d => layers(d) === 1 && d.layers[0].kind === "group"],
    ungroup: ["group", d => layers(d) === 2],
    duplicate: ["one", d => layers(d) === 2],
    duplicateAgain: [after("one", `${mod}+d`, "a copy", d => d.layers.length === 2), d => layers(d) === 3],
    delete: ["one", d => layers(d) === 0],
    makeClippingMask: ["overlap", touched(/clip|mask|kind|children/i)],
    releaseClippingMask: [async s => { await setups.overlap(s); await s.key(`${mod}+Alt+g`); await delay(2000); }, touched(/clip|mask|kind|children/i)],
    bringForward: ["first", order([1, 0, 2])], sendBackward: ["last", order([0, 2, 1])], bringToFront: ["first", order([1, 2, 0])], sendToBack: ["last", order([2, 0, 1])],
    moveIntoGroup: [async s => { await setups.group(s); const id = await s.shape(three[2]); await s.pick(id, (await s.doc()).layers[0].id); }, d => layers(d) === 1],
    moveOutOfGroup: [async s => { await setups.group(s); await s.pick((await s.doc()).layers[0].children[0].id); }, d => layers(d) === 2],
    ...Object.fromEntries(Object.entries(edges).flatMap(([name, edge]) => [[`align${name}`, ["three", aligned(edge)]], [`align${name}ToArtboard`, ["one", geometry]], [`align${name}ToKey`, ["three", (d, w) => aligned(edge)(d) && near(edge(box(d.layers[0])), edge(box(w.layers[0])))]]])),
    distributeHorizontal: ["three", spread("x", "w")], distributeVertical: ["three", spread("y", "h")],
    distributeHorizontalToArtboard: ["three", geometry], distributeVerticalToArtboard: ["three", geometry], spaceHorizontal: ["three", geometry], spaceVertical: ["three", geometry],
    toPath: ["one", d => d.layers[0].kind === "path"],
    flipHorizontal: ["one", geometry], flipVertical: ["one", geometry], rotateLeft90: ["one", turned], rotateRight90: ["one", turned],
    lock: ["one", d => d.layers[0].locked === true], unlockAll: [after("one", `${mod}+Shift+l`, "a locked layer", d => d.layers[0].locked), d => !d.layers[0].locked],
    hide: ["one", d => d.layers[0].visible === false], showAll: [after("one", `${mod}+Shift+h`, "a hidden layer", d => d.layers[0].visible === false), d => d.layers[0].visible !== false],
    joinPaths: ["paths", d => layers(d) === 1], combinePaths: ["two", d => layers(d) === 1], releaseCompound: [after("two", `${mod}+k`, "a compound path", d => d.layers.length === 1), d => layers(d) === 2],
    attachTextToPath: [textOnPath, touched(/path/i)],
    detachTextFromPath: [async s => { await textOnPath(s); await (await s.inspector("attachTextToPath")).click(); await delay(3000); }, touched(/path/i)],
    toggleBold: [bold, d => d.layers[0].typography?.weight === 700], toggleItalic: [bold, d => d.layers[0].typography?.italic === true],
    cutPath: [async s => { await setups.path(s); await s.tool("editNodes", "a"); await s.click(fixture.pen.anchors[1]); }, touched(/segments|layers/)],
    setX: ["one", d => near(box(d.layers[0]).x, 100)], setY: ["one", d => near(box(d.layers[0]).y, 100)], setWidth: ["one", d => near(box(d.layers[0]).w, 100)], setHeight: ["one", d => near(box(d.layers[0]).h, 100)],
    setRotation: ["one", touched(/rotation/)], setSkew: ["one", touched(/skew|transform/i)],
  };
  /** 🎯️ A selection leaves no trace in the document: it is read from what Delete then removes. */
  const picked = {
    selectAll: [async s => { await setups.two(s); await s.key(`${mod}+Shift+a`); await delay(500); }, d => layers(d) === 0],
    clearSelection: ["two", (d, w) => layers(d) === layers(w)],
    invertSelection: ["first", (d, w) => ids(d).join() === ids(w)[0]],
    gestureNext: ["first", (d, w) => layers(d) === 2 && ids(d).includes(ids(w)[0])], gesturePrevious: ["first", (d, w) => layers(d) === 2 && ids(d).includes(ids(w)[0])],
  };
  const selection = (area, name, id, act) => { const [setup, proof] = picked[id]; edit(area, name, setup, async s => { await act(s); await delay(1500); await s.key("Delete"); }, proof, 3000); };
  /** 🏷️ The label of one operation in the arrange command's own list. */
  const optionLabel = (id, locale) => { const match = manifest.match(new RegExp(`ActionArgOption::new\\("${id}", LocalizedLabel::native\\("([^"]*)", "([^"]*)"`)); assert(match, `Manifest no longer declares operation ${id}`); return match[at(locale)]; };
  const arrange = id => async s => {
    const button = (await s.panel("inspection")).locator(`[id$="drawing-inspector.${id}"]`).first();
    if (!/^(set|space)/.test(id) && await button.isVisible()) return button.click();
    const form = await s.form("editSelection", "document");
    await form.arg("operation").click();
    await s.page.getByRole("option", { name: optionLabel(id, s.locale), exact: true }).first().click();
    if (/^(set|space)/.test(id)) await form.arg("value").fill("100");
    await form.execute.click();
    await s.shut();
  };
  for (const [id, [setup, proof]] of Object.entries(operations)) edit("operation", id, setup, arrange(id), proof);
  selection("operation", "invertSelection", "invertSelection", arrange("invertSelection"));
  //#endregion 🎛️Selection operations

  //#region 🧾️Shared by keys and commands
  const nudges = { Left: [-1, 0], Right: [1, 0], Up: [0, -1], Down: [0, 1] };
  const copied = after("one", `${mod}+d`, "a copy", d => d.layers.length === 2);
  const undone = async s => { await copied(s); await s.key(`${mod}+z`); await s.expect("undone", d => d.layers.length === 1); };
  const booleanLayer = async s => { await setups.overlap(s); await s.press("boolean.union"); await s.press("boolean.apply"); const d = await s.expect("a boolean", d => all(d).some(l => l.kind === "boolean")); await s.pick(all(d).find(l => l.kind === "boolean").id); };
  const styled = async s => { await s.shape(a); await s.shape(b); const first = (await s.doc()).layers[0].id; await s.pick(first); await s.inspects(first); await s.field("fillColor.input", fixture.colour); await s.expect("a colour", d => colour(d.layers[0].attributes.fill?.color, fixture.colour)); };
  const restyled = d => colour(d.layers[1].attributes.fill?.color, fixture.colour);
  const stroked = async s => { await setups.one(s); if (!(await s.doc()).layers[0].attributes.stroke) await (await s.inspector("strokeEnabled.input")).click(); await delay(1500); };
  const onGrid = d => [box(d.layers[0]).x, box(d.layers[0]).y].every(v => near(v / 10, Math.round(v / 10), 0.001));
  const aligns = d => near(box(d.layers[1]).x, box(d.layers[0]).x, 0.001);
  const nearly = async s => { await s.tool("shapeRect", "r"); await s.drag([a[0][0] + 0.004, 0.55], [a[0][0] + 0.12, 0.7]); };
  const draft = async s => { await s.tool("pen", "p"); await s.click([0.3, 0.3]); await s.click([0.5, 0.3]); };
  const newDrawing = async (s, how) => { await how(s); await create(s); };
  //#endregion 🧾️Shared by keys and commands

  //#region ⌨️Keys
  const chords = [...manifest.matchAll(/\.keybinding(?:_with_args)?\("([^"]+)", "([a-zA-Z]+)"(?:, drawing_operation_args\("([a-zA-Z]+)"\))?/g)].map(([, chord, action, operation]) => [chord, operation ?? action]);
  chords.push(["mod+a", "selectAll"], ["mod+x", "cut"], ["mod+c", "copy"], ["mod+v", "paste"], ["mod+y", "redo"]);
  const named = { mod, shift: "Shift", alt: "Alt", escape: "Escape", enter: "Enter", delete: "Delete", backspace: "Backspace", tab: "Tab", arrowleft: "ArrowLeft", arrowright: "ArrowRight", arrowup: "ArrowUp", arrowdown: "ArrowDown" };
  const press = chord => chord.split("+").map(part => named[part] ?? part).join("+");
  const actions = {
    undo: [copied, d => layers(d) === 1], redo: [undone, d => layers(d) === 2],
    deleteSelection: ["one", d => layers(d) === 0], canvasDraftBackspace: ["one", d => layers(d) === 0], cut: ["one", d => layers(d) === 0],
    copy: ["one", d => layers(d) === 2, async s => { await s.key(`${mod}+c`); await s.key(`${mod}+v`); }],
    paste: [async s => { await setups.one(s); await s.key(`${mod}+c`); }, d => layers(d) === 2],
    newDrawing: ["one", d => layers(d) === 0, s => newDrawing(s, s => s.key(`${mod}+Alt+n`))],
    canvasEscape: [draft, d => layers(d) === 0, async s => { await s.key("Escape"); await delay(1500); await s.key("Enter"); }],
    canvasCommitDraft: [draft, d => layers(d) === 1],
    setSnapGrid: ["empty", onGrid, async s => { await s.key(`${mod}+Shift+u`); await delay(1000); await s.tool("shapeRect", "r"); await s.drag(...a); }],
    setSnapObjects: [async s => { await s.shape(a); }, d => !aligns(d), async s => { await s.key(`${mod}+u`); await delay(1000); await nearly(s); }],
    copyStyle: [styled, restyled, async s => { await s.key(`${mod}+Alt+c`); await s.pick((await s.doc()).layers[1].id); await s.key(`${mod}+Alt+v`); }],
    outlineStroke: [stroked, touched(/segments|layers|kind/)],
    flattenBoolean: [booleanLayer, d => !all(d).some(l => l.kind === "boolean")],
    ...Object.fromEntries(Object.entries(nudges).flatMap(([side, [dx, dy]]) => [[`nudgeSelection${side}`, ["one", moved(dx, dy)]], [`nudgeSelection${side}Fast`, ["one", moved(dx, dy)]]])),
  };
  actions.pasteStyle = actions.copyStyle;
  const asks = (chord, event, wanted) => rows.push({ area: "key", name: `${chord} (host)`, run: async s => {
    await setups.one(s);
    const heard = await listen(s);
    const waiting = s.page.waitForEvent(event, { timeout: 8000 }).catch(() => null);
    await s.key(press(chord));
    const got = await waiting;
    if (!got) throw fault(...quiet(await heard(), wanted));
    s.fact("works");
  } });
  asks("mod+s", "download", "no file arrived");
  asks("mod+o", "filechooser", "no file picker opened");
  view("key", "mod+plus on a German layout (host)", views.zoomIn[0], async s => {
    await s.surface.focus();
    const cdp = await s.page.context().newCDPSession(s.page), stroke = { key: "+", code: "BracketRight", windowsVirtualKeyCode: 187, modifiers: mod === "Meta" ? 4 : 2 };
    await cdp.send("Input.dispatchKeyEvent", { type: "rawKeyDown", ...stroke });
    await cdp.send("Input.dispatchKeyEvent", { type: "keyUp", ...stroke });
  }, views.zoomIn[1]);
  for (const [chord, id] of chords) {
    const name = `${chord} ${id}`, key = s => s.key(press(chord)), known = actions[id] ?? operations[id];
    if (views[id]) view("key", name, views[id][0], id === "fitSelection" ? async s => { await selectAll(s); await key(s); } : key, views[id][1]);
    else if (picked[id]) selection("key", name, id, key);
    else if (known) edit("key", name, known[0], known[2] ?? key, known[1]);
    else rows.push({ area: "key", name, run: async () => { throw fault("not judged", `no proof written for ${id}`); } });
  }
  //#endregion ⌨️Keys

  //#region 🛠️Tools
  const button = id => async s => { await (await s.button(id)).click(); await delay(500); };
  const drawn = test => d => layers(d) === 1 && test(d.layers[0]);
  const tool = (id, setup, act, proof) => edit("tool", id, setup, async s => { await button(id)(s); await act(s); }, proof);
  const drag = s => s.drag(...a);
  for (const id of ["shapeRect", "shapeRoundedRect", "shapeEllipse", "shapeLine", "shapeRegularPolygon", "shapeStar", "shapeArc", "shapeSpiral"]) tool(id, "empty", drag, drawn(l => !!l.id));
  tool("shapePolygon", "empty", async s => { for (const point of fixture.pen.anchors) await s.click(point); await s.key("Enter"); }, drawn(l => !!l.id));
  tool("pen", "empty", async s => { await s.click([0.3, 0.3]); await s.click([0.5, 0.3]); await s.key("Enter"); }, drawn(l => l.kind === "path"));
  tool("pencil", "empty", stroke, drawn(l => l.kind === "path" && l.segments.length >= 2));
  tool("brush", "empty", stroke, drawn(l => l.kind === "path"));
  tool("eraser", async s => { await s.tool("brush", "k"); await stroke(s); await s.expect("a stroke", d => d.layers.length === 1); }, s => s.drag([0.68, 0.55], [0.68, 0.85]), touched(/segments|layers/));
  tool("text", "empty", async s => { await s.click([0.4, 0.4]); await s.typeText(fixture.typed); await s.page.keyboard.press("Escape"); }, drawn(l => l.content === fixture.typed));
  const shapes = async s => { await s.shape(a); await s.shape(b); await s.key(`${mod}+Shift+a`); };
  tool("selectDirect", shapes, async s => { await s.click([0.37, 0.4]); await s.key("Delete"); }, d => layers(d) === 1);
  tool("selectLasso", shapes, async s => {
    const way = await Promise.all([[0.2, 0.2], [0.74, 0.2], [0.74, 0.62], [0.2, 0.62], [0.2, 0.22]].map(s.at));
    await s.clear(...way);
    await s.page.mouse.move(...way[0]); await s.page.mouse.down();
    for (const point of way.slice(1)) await s.page.mouse.move(...point, { steps: 8 });
    await s.page.mouse.up(); await delay(1000); await s.key("Delete");
  }, d => layers(d) === 0);
  tool("editNodes", "path", s => s.drag(fixture.pen.anchors[2], [fixture.pen.anchors[2][0] + 0.06, fixture.pen.anchors[2][1] + 0.06]), touched(/segments/));
  tool("eyedropper", async s => { await styled(s); await s.pick((await s.doc()).layers[1].id); }, s => s.click([0.37, 0.4]), restyled);
  tool("trace", "image", s => s.click([0.5, 0.5]), d => all(d).some(l => l.kind === "trace"));
  view("tool", "transformMove", none, async s => { await button("transformMove")(s); await s.drag([0.5, 0.5], [0.6, 0.6]); }, panned);
  //#endregion 🛠️Tools

  //#region 🧾️Commands
  const form = (id, values) => async s => {
    const open = await s.form(id, "document");
    for (const [arg, value] of Object.entries(values)) {
      if (typeof value === "number") await open.arg(arg).fill(String(value));
      else { await open.arg(arg).click(); await s.page.getByRole("option", { name: value[s.locale], exact: true }).first().click(); }
    }
    await open.execute.click();
    await s.shut();
  };
  const command = (id, category = "document") => async s => (await s.command(id, category)).click();
  for (const [operation, en, de] of [["union", "Union", "Vereinigen"], ["subtract", "Subtract", "Subtrahieren"], ["intersect", "Intersect", "Schnittmenge"], ["xor", "Exclude", "Ausschließen"]]) edit("command", `combineBoolean ${operation}`, "overlap", form("combineBoolean", { operation: { en, de } }), d => all(d).some(l => l.kind === "boolean"));
  for (const id of ["flattenBoolean", "outlineStroke"]) edit("command", id, actions[id][0], command(id), actions[id][1]);
  edit("command", "offsetPath", "one", form("offsetPath", { distance: 10 }), touched(/segments|layers|kind/));
  edit("command", "simplifyPaths", "path", command("simplifyPaths"), touched(/segments/));
  rows.push({ area: "command", name: "previewPathOperation", run: async s => { await setups.one(s); const was = await s.doc(), before = await s.settled(); try { await command("previewPathOperation")(s); } catch (error) { throw failed(error); } await delay(2000); if (!isDeepStrictEqual(await s.doc(), was)) throw fault("wrong", "the preview changed the drawing"); if ((await s.settled()).equals(before)) throw fault("silent", "no preview appeared"); s.fact("works (screen only: a preview writes nothing)"); } });
  edit("command", "copyStyle + pasteStyle", styled, async s => { await command("copyStyle")(s); await s.pick((await s.doc()).layers[1].id); await command("pasteStyle")(s); }, restyled);
  for (const id of Object.keys(views)) view("command", id, views[id][0], command(id, "view"), views[id][1]);
  for (const id of ["setGridVisible", "setRulersVisible"]) rows.push({ area: "command", name: id, run: async s => { await setups.one(s); const was = await s.doc(), before = await s.settled(); try { await command(id, "view")(s); } catch (error) { throw failed(error); } await delay(1500); if (!isDeepStrictEqual(await s.doc(), was)) throw fault("wrong", "the drawing changed"); if ((await s.settled()).equals(before)) throw fault("silent", "nothing changed on screen"); s.fact("works (screen only: the document records nothing)"); } });
  edit("command", "setSnapGrid", "empty", async s => { await command("setSnapGrid", "view")(s); await s.tool("shapeRect", "r"); await s.drag(...a); }, onGrid);
  edit("command", "setSnapObjects", actions.setSnapObjects[0], async s => { await command("setSnapObjects", "view")(s); await nearly(s); }, actions.setSnapObjects[1]);
  edit("command", "fitArtboardToDrawing", "one", command("fitArtboardToDrawing"), (d, w) => near(Number(d.artboard.width), box(w.layers[0]).w, 1));
  edit("command", "newDrawing", "one", s => newDrawing(s, command("newDrawing")), d => layers(d) === 0);
  for (const [value, en, de] of [["shape:rect", "Rectangle", "Rechteck"], ["shape:ellipse", "Ellipse", "Ellipse"], ["shape:line", "Line", "Linie"], ["shape:polygon", "Polygon", "Polygon"], ["path", "Path", "Pfad"], ["text", "Text", "Text"], ["group", "Group", "Gruppe"]]) edit("command", `addLayer ${value}`, "empty", form("addLayer", { kind: { en, de } }), d => layers(d) === 1);
  edit("command", "setActiveExample", "one", command("setActiveExample"), touched(/layers/));
  //#endregion 🧾️Commands

  //#region 🔍️Inspector fields
  const set = (id, value) => async s => { const input = await s.inspector(id); await input.fill(String(value)); await input.blur(); };
  const click = id => async s => (await s.inspector(id)).click();
  const choose = (id, term) => async s => { await (await s.inspector(id)).click(); await s.page.getByRole("option", { name: s.term(term), exact: true }).first().click(); };
  const gradient = async s => { await setups.one(s); await choose("fill.type", "fill_linear")(s); await delay(1500); };
  const shadowed = async s => { await setups.one(s); await click("shadowEnabled.input")(s); await delay(1500); };
  const field = (id, setup, act, proof) => edit("field", id, setup, act, proof instanceof RegExp ? touched(proof) : proof);
  for (const id of ["setX", "setY", "setWidth", "setHeight", "setRotation", "setSkew"]) field(id, "one", set(`${id}.input`, id === "setRotation" ? 30 : id === "setSkew" ? 20 : 100), operations[id][1]);
  field("name", "one", set("name.input", "Fenster"), d => d.layers[0].name === "Fenster");
  field("visible", "one", click("visible.input"), operations.hide[1]);
  field("locked", "one", click("locked.input"), operations.lock[1]);
  field("opacity", "one", set("opacity.input", 0.5), d => near(Number(d.layers[0].opacity), 0.5, 0.001));
  field("blend mode", "one", choose("blendMode.input", "blend_multiply"), d => d.layers[0].blendMode === "multiply");
  field("fill type", "one", choose("fill.type", "fill_none"), d => !d.layers[0].attributes.fill);
  field("fill colour", "one", set("fillColor.input", fixture.colour), d => colour(d.layers[0].attributes.fill?.color, fixture.colour));
  field("fill alpha", "one", set("fill.alpha", 0.5), /fill/);
  field("fill rule", "path", choose("fillRule.input", "fill_rule_evenodd"), /fillRule/i);
  field("gradient stop colour", gradient, set("fill.stop.0.color", fixture.colour), /stops/);
  field("gradient add stop", gradient, click("fill.add"), d => d.layers[0].attributes.fill?.stops?.length === 3);
  field("stroke on", "one", click("strokeEnabled.input"), /stroke/);
  field("stroke colour", stroked, set("strokeColor.input", fixture.colour), d => colour(d.layers[0].attributes.stroke?.color, fixture.colour));
  field("stroke width", stroked, set("strokeWidth.input", 6), d => Number(d.layers[0].attributes.stroke?.width) === 6);
  field("stroke dash", stroked, set("strokeDash.input", "8 4"), /dash/i);
  field("stroke dash offset", stroked, set("strokeDashOffset.input", 3), /dashOffset/i);
  field("stroke miter", stroked, set("strokeMiterLimit.input", 7), /miter/i);
  for (const [id, term, pattern] of [["strokeCap", "cap_round", /cap/i], ["strokeJoin", "join_round", /join/i], ["strokeAlign", "stroke_inside", /align/i], ["strokeStartArrow", "arrow_triangle", /arrow/i], ["strokeEndArrow", "arrow_triangle", /arrow/i]]) field(id, stroked, choose(`${id}.input`, term), pattern);
  field("layer blur", "one", set("layerBlur.input", 4), /blur/i);
  field("shadow on", "one", click("shadowEnabled.input"), /shadow/i);
  for (const [id, value] of [["shadowColor", fixture.colour], ["shadowOpacity", 0.3], ["shadowBlur", 7], ["shadowOffsetX", 9], ["shadowOffsetY", 9]]) field(id, shadowed, set(`${id}.input`, value), /shadow/i);
  field("isolation", "group", choose("isolation.input", "isolation_isolate"), /isolat/i);
  field("mask mode", async s => { await setups.overlap(s); await s.key(`${mod}+Alt+g`); await delay(2000); await selectAll(s); }, choose("maskMode.input", "mask_luminance"), /mask/i);
  field("text content", "text", set("textContent.input", "edited"), d => d.layers[0].content === "edited");
  field("text size", "text", set("textSize.input", 48), d => Number(d.layers[0].size) === 48);
  field("font family", "text", choose("fontFamily.input", "font_libertinus_serif"), d => d.layers[0].fontFamily === "libertinusSerif");
  field("text weight", bold, choose("textWeight.input", "text_weight_bold"), operations.toggleBold[1]);
  field("italic", bold, click("textItalic.input"), operations.toggleItalic[1]);
  field("text align", "text", choose("textAlign.input", "contour_centre"), d => d.layers[0].typography?.align === "center");
  for (const [id, value] of [["textLineHeight", 2], ["textLetterSpacing", 5], ["textBoxWidth", 80]]) field(id, "text", set(`${id}.input`, value), /typography|box|line|spacing/i);
  for (const [id, value] of [["imageCropX", 5], ["imageCropY", 5], ["imageCropWidth", 20], ["imageCropHeight", 20], ["imageWidth", 80], ["imageHeight", 80]]) field(id, "image", set(`${id}.input`, value), /crop|width|height|transform|rect|image/i);
  field("boolean operation", booleanLayer, choose("booleanOperation.input", "boolean_intersect"), /operation/);
  for (const [id, value] of [["traceThreshold", 0.8], ["traceSimplify", 3]]) field(id, async s => { await setups.image(s); await button("trace")(s); await s.click([0.5, 0.5]); await delay(3000); }, set(`${id}.input`, value), /trace|threshold|simplify|segments/i);
  for (const dimension of ["width", "height"]) field(`artboard ${dimension}`, "empty", set(`artboard.${dimension}`, 640), d => Number(d.artboard?.[dimension]) === 640);
  field("offset distance + apply", "one", async s => { await set("offset.distance", 10)(s); await click("offset.apply")(s); }, /segments|layers|kind/);
  field("simplify tolerance + apply", "path", async s => { await set("path.simplify", 20)(s); await click("path.simplify.apply")(s); }, /segments/);
  field("node x", "path", set("node.0.anchor.x", 12), d => near(Number(d.layers[0].segments[0].to[0]), 12));
  field("node type smooth", "path", click("node.1.mode.smooth"), /segments|nodes/i);
  const guides = d => Object.values(d.guides ?? {});
  const addGuide = async s => { await click("guides")(s); await click("guides.add.x")(s); };
  const guided = async s => { await addGuide(s); await s.expect("a guide", d => guides(d).length === 1); };
  const guideId = d => Object.keys(d.guides)[0];
  field("guides add", "empty", addGuide, d => guides(d).length === 1);
  field("guides move", guided, (s, d) => set(`guides.${guideId(d)}.position`, 120)(s), d => Number(guides(d)[0].position) === 120);
  field("guides lock", guided, (s, d) => click(`guides.${guideId(d)}.lock`)(s), d => guides(d)[0].locked === true);
  field("guides remove", guided, (s, d) => click(`guides.${guideId(d)}.delete`)(s), d => guides(d).length === 0);
  field("guides clear", guided, click("guides.clear"), d => guides(d).length === 0);
  //#endregion 🔍️Inspector fields

  //#region 🗂️Layer panel and context menu
  const row = async (s, index) => s.row((await s.doc()).layers[index].id);
  const flag = key => async s => (await row(s, 0)).locator(`button[aria-label^="${s.term(key)}: "]`).first().click();
  const rename = open => async s => { const target = await row(s, 0); await target.click(); await open(s, target); await s.page.keyboard.press(`${mod}+a`); await s.page.keyboard.type("Fenster"); await s.page.keyboard.press("Enter"); };
  const fenster = d => d.layers[0].name === "Fenster";
  edit("layers", "select row", shapes, async s => { await (await row(s, 0)).click(); await delay(1000); await s.key("Delete"); }, d => layers(d) === 1);
  edit("layers", "eye button", "one", flag("layer_hidden"), operations.hide[1]);
  edit("layers", "lock button", "one", flag("layer_locked"), operations.lock[1]);
  edit("layers", "drag to reorder", "three", async s => (await row(s, 0)).dragTo(await row(s, 2)), (d, w) => layers(d) === 3 && ids(d).join() !== ids(w).join());
  edit("layers", "rename with F2", "one", rename(s => s.page.keyboard.press("F2")), fenster);
  edit("layers", "rename by double click", "one", rename((s, target) => target.dblclick()), fenster);
  edit("layers", "Delete on the row", "one", async s => { await (await row(s, 0)).click(); await s.page.keyboard.press("Delete"); }, d => layers(d) === 0);
  const menu = (en, de) => async s => { await s.click([0.37, 0.4], { button: "right" }); await s.page.getByRole("menuitem", { name: { en, de }[s.locale] }).first().click({ timeout: 5000 }); };
  const clipped = async s => { await setups.one(s); await s.key(`${mod}+c`); };
  edit("context", "delete", "one", menu(/^Delete/, /^Löschen/), d => layers(d) === 0);
  edit("context", "cut", "one", menu(/^Cut/, /^Ausschneiden/), d => layers(d) === 0);
  edit("context", "copy then paste", "one", async s => { await menu(/^Copy(?! as| Style)/, /^Kopieren/)(s); await s.key(`${mod}+v`); }, d => layers(d) === 2);
  edit("context", "paste", clipped, menu(/^Paste(?! in| Behind| Style)/, /^Einfügen/), d => layers(d) === 2);
  edit("context", "paste in place", clipped, menu(/^Paste in Place/, /^An Originalposition/), d => layers(d) === 2 && near(box(d.layers[0]).x, box(d.layers[1]).x));
  edit("context", "paste in front", clipped, menu(/^Paste in Front/, /(Davor|Vorne|Vordergrund)/), d => layers(d) === 2);
  edit("context", "paste behind", clipped, menu(/^Paste Behind/, /(Dahinter|Hinten|Hintergrund)/), d => layers(d) === 2);
  for (const [name, key, wanted] of [["copy as SVG", "copy_as_svg", "<svg"], ["copy as PNG", "copy_as_png", "image/png"]]) rows.push({ area: "context", name, run: async s => {
    await setups.one(s);
    try { await menu(new RegExp(s.term(key)), new RegExp(s.term(key)))(s); } catch (error) { throw failed(error); }
    await s.page.waitForFunction(async wanted => wanted === "<svg" ? (await navigator.clipboard.readText()).includes(wanted) : (await navigator.clipboard.read()).some(item => item.types.includes(wanted)), wanted, { timeout: 8000 }).catch(() => { throw fault("silent", "the clipboard did not receive it"); });
    s.fact("works");
  } });
  //#endregion 🗂️Layer panel and context menu

  rows.push({ area: "context", name: "combine union", run: async s => {
    await setups.overlap(s);
    const heard = await listen(s);
    try {
      await s.click([0.45, 0.45], { button: "right" });
      await s.page.getByRole("menuitem", { name: { en: /^Combine/, de: /^Kombinieren/ }[s.locale] }).first().hover({ timeout: 5000 });
      await s.page.getByRole("menuitem", { name: { en: /^Union/, de: /^Vereinigen/ }[s.locale] }).first().click({ timeout: 5000 });
    } catch (error) { throw failed(error); }
    await s.expect("a union", d => d.layers.length === 1 && d.layers[0].kind === "boolean").catch(async () => { throw fault(...quiet(await heard(), "no union arrived")); });
    s.fact("works");
  } });
  //#region 📁️Files
  const text = test => bytes => test.test(bytes.toString("utf8"));
  const formats = { SVG: text(/<svg[\s\S]*<(path|rect)/), PNG: bytes => bytes.subarray(1, 4).toString() === "PNG", PDF: bytes => bytes.subarray(0, 4).toString() === "%PDF", JSON: text(/"layers"/), DXF: text(/SECTION[\s\S]*ENTITIES/), DWG: bytes => bytes.subarray(0, 4).toString() === "AC10", TXT: bytes => bytes.length > 0 };
  for (const [format, holds] of Object.entries(formats)) rows.push({ area: "file", name: `export ${format}`, run: async s => {
    await setups.one(s);
    const heard = await listen(s);
    let bytes;
    try { bytes = await s.download(format, `basics.${format.toLowerCase()}`); }
    catch (error) { throw fault(ABSENT.test(error.message) ? "missing" : "does nothing", `${first(error)} ${(await heard()).shown}`); }
    if (!holds(bytes)) throw fault("wrong", `${bytes.length} bytes: ${bytes.subarray(0, 60).toString("utf8")}`);
    s.fact(`works (${bytes.length} bytes)`);
  } });
  for (const [format, id, mimeType] of [["SVG", "importDocument", "image/svg+xml"], ["PDF", "importDocument", "application/pdf"], ["JSON", "importDocument", "application/json"], ["DXF", "importDocument", "application/octet-stream"], ["DWG", "importDocument", "application/octet-stream"], ["TXT", "importDocument", "text/plain"], ["PNG", "importImage", "image/png"]]) rows.push({ area: "file", name: `import ${format}`, run: async s => {
    await setups.one(s);
    let bytes;
    try { bytes = format === "SVG" ? Buffer.from(fixture.svg) : await s.download(format, `own.${format.toLowerCase()}`); }
    catch (error) { throw fault("setup failed", `no ${format} to import: ${first(error)}`); }
    await s.key("Delete");
    await s.expect("an empty drawing", d => d.layers.length === 0);
    const heard = await listen(s);
    const file = { name: `basics.${format.toLowerCase()}`, mimeType, buffer: bytes };
    try {
      if (format !== "PNG") await s.importFile(id, file);
      else {
        const form = await s.form("addLayer", "document");
        await form.arg("kind").click();
        await s.page.getByRole("option", { name: s.term("kind_image"), exact: true }).click();
        const [chooser] = await Promise.all([s.page.waitForEvent("filechooser"), form.execute.click()]);
        await chooser.setFiles(file);
      }
    }
    catch (error) { throw failed(error); }
    await delay(12000);
    const during = await heard();
    await s.expect("an imported layer", d => d.layers.length > 0).catch(async () => { throw fault(...quiet(await heard(), "no layer arrived")); });
    s.fact(during.shown ? `works; said "${during.shown}"` : "works");
  } });
  rows.push({ area: "file", name: "reload keeps the drawing", run: async s => { await setups.two(s); const saved = await s.doc(); await delay(3000); await s.page.reload({ waitUntil: "domcontentloaded" }); await s.ready(); const now = await s.doc(); if (!isDeepStrictEqual(now.layers, saved.layers)) throw fault("wrong", `${saved.layers.length} layers before, ${now.layers.length} after`); s.fact("works"); } });
  const fileMenu = async (s, name) => { await kit.openFileMenu(s); await s.page.getByRole("menuitem", { name: name[s.locale] }).first().click({ timeout: 5000 }); };
  const save = async s => {
    await setups.one(s);
    const heard = await listen(s);
    const waiting = s.page.waitForEvent("download", { timeout: 20000 }).catch(() => null);
    try { await fileMenu(s, { en: /(Save|Download|Export Document)/, de: /(Speichern|Herunterladen|Dokument exportieren)/ }); } catch (error) { throw fault("missing", first(error)); }
    const file = await waiting;
    if (!file) throw fault(...quiet(await heard(), "no file arrived"));
    const path = `${s.folder}/${file.suggestedFilename()}`;
    await file.saveAs(path);
    return path;
  };
  rows.push({ area: "file", name: "save a file", run: async s => s.fact(`works (${(await save(s)).split("/").at(-1)})`) });
  rows.push({ area: "file", name: "open a saved file", run: async s => {
    const path = await save(s).catch(error => { throw fault("setup failed", first(error)); });
    await s.key("Delete");
    await s.expect("an empty drawing", d => d.layers.length === 0);
    await s.page.evaluate(() => { window.showOpenFilePicker = undefined; });
    try { const [chooser] = await Promise.all([s.page.waitForEvent("filechooser", { timeout: 10000 }), fileMenu(s, { en: /Open file/, de: /Datei öffnen/ }).then(() => s.page.getByRole("button", { name: s.locale === "de" ? "Datei öffnen" : "Open file", exact: true }).click({ timeout: 8000 }))]); await chooser.setFiles(path); }
    catch (error) { throw fault("missing", first(error)); }
    await delay(4000);
    await s.expect("the saved rectangle", d => d.layers.length === 1).catch(() => { throw fault("wrong", "the opened file does not show the saved rectangle"); });
    s.fact("works");
  } });
  //#endregion 📁️Files

  //#region 🖱️Pointer and live
  const select = async s => { await setups.one(s); await s.tool("selectDirect", "v"); };
  const pointer = (name, setup, act, proof) => edit("pointer", name, setup, act, proof);
  pointer("move by drag", select, s => s.drag([0.37, 0.4], [0.47, 0.5]), moved(1, 1));
  pointer("scale by corner handle", select, s => s.drag(a[1], [a[1][0] + 0.08, a[1][1] + 0.1]), (d, w) => box(d.layers[0]).w > box(w.layers[0]).w * 1.1 && box(d.layers[0]).h > box(w.layers[0]).h * 1.1);
  pointer("rotate by handle", select, async s => { const top = await s.at([(a[0][0] + a[1][0]) / 2, a[0][1]]), side = await s.at([a[1][0] + 0.05, (a[0][1] + a[1][1]) / 2]); await s.clear(...s.way([top[0], top[1] - 28], side)); await s.page.mouse.move(top[0], top[1] - 28); await s.page.mouse.down(); await s.page.mouse.move(...side, { steps: 12 }); await s.page.mouse.up(); }, d => Math.abs(Number(d.layers[0].transform.rotation)) > 0.2);
  pointer("alt-drag copies", select, s => s.drag([0.37, 0.4], [0.57, 0.65], { modifiers: ["Alt"] }), d => layers(d) === 2);
  const both = async s => { await shapes(s); await s.tool("selectDirect", "v"); };
  pointer("shift-click adds", both, async s => { await s.click([0.37, 0.4]); await s.click([0.62, 0.4], { modifiers: ["Shift"] }); await delay(1000); await s.key("Delete"); }, d => layers(d) === 0);
  pointer("marquee", both, async s => { await s.drag([0.2, 0.2], [0.8, 0.62]); await delay(1000); await s.key("Delete"); }, d => layers(d) === 0);
  const stepped = least => (d, w) => moved(1, 0)(d, w) && box(d.layers[0]).x - box(w.layers[0]).x > least;
  pointer("arrow", select, s => s.key("ArrowRight"), stepped(0));
  pointer("shift+arrow", select, s => s.key("Shift+ArrowRight"), stepped(1));
  pointer("held arrow", select, async s => { await s.surface.focus(); for (let turn = 0; turn < 10; turn++) { await s.page.keyboard.down("ArrowRight"); await delay(60); } await s.page.keyboard.up("ArrowRight"); }, stepped(2));
  pointer("ungroup right after group", "two", async s => { await s.key(`${mod}+g`); await s.expect("a group", d => d.layers.length === 1); await s.key(`${mod}+Shift+g`); }, d => layers(d) === 2);
  pointer("text edit by double click", "text", async s => { await s.clear(await s.at([0.41, 0.4])); await s.page.mouse.dblclick(...await s.at([0.41, 0.4])); await s.editorOpen(); await s.page.keyboard.press(`${mod}+a`); await s.page.keyboard.type("edited"); await s.page.keyboard.press("Escape"); }, d => d.layers[0].content === "edited");
  pointer("colour picker", "one", async s => { await (await s.inspector("fillColor.input")).click(); await s.page.locator('input[type="color"]').first().fill(fixture.colour, { timeout: 4000 }); }, d => colour(d.layers[0].attributes.fill?.color, fixture.colour));
  const wheel = (modifier, x, y) => async s => { await s.page.mouse.move(...await s.at([0.5, 0.5])); if (modifier) await s.page.keyboard.down(modifier); await s.page.mouse.wheel(x, y); if (modifier) await s.page.keyboard.up(modifier); };
  view("pointer", "zoom by wheel", none, wheel("Control", 0, -240), smaller);
  view("pointer", "pan by wheel", none, wheel(null, 120, 120), panned);
  view("pointer", "pan by space drag", none, async s => { await s.surface.focus(); await s.page.keyboard.down("Space"); await s.drag([0.5, 0.5], [0.6, 0.6]); await s.page.keyboard.up("Space"); }, panned);
  view("pointer", "pan by middle drag", none, s => s.drag([0.5, 0.5], [0.6, 0.6], { button: "middle" }), panned);
  for (const [name, id, setup, pattern] of [["opacity", "opacity", "one", /opacity/], ["stroke width", "strokeWidth", stroked, /width/], ["blur", "layerBlur", "one", /blur/i]]) rows.push({ area: "pointer", name: `live while dragging ${name}`, run: async s => {
    await prepared(s, setup);
    const slider = (await s.inspector(`${id}.input`)).locator('xpath=ancestor-or-self::*[.//*[@role="slider"]][1]//*[@role="slider"]').first();
    const knob = await slider.boundingBox({ timeout: 4000 }).catch(() => null);
    if (!knob) throw fault("missing", `no slider for ${name}`);
    const before = await s.settled(), was = await s.doc();
    await s.page.mouse.move(knob.x + knob.width / 2, knob.y + knob.height / 2);
    await s.page.mouse.down();
    await s.page.mouse.move(knob.x + (name === "opacity" ? -60 : 60), knob.y + knob.height / 2, { steps: 10 });
    await delay(1500);
    const live = !(await s.settled()).equals(before);
    await s.page.mouse.up();
    await delay(2000);
    if (!changed(await s.doc(), was).some(path => pattern.test(path))) throw fault("silent", `release wrote nothing (canvas ${live ? "did" : "did not"} change while dragging)`);
    if (!live) throw fault("wrong", "the value lands on release, the canvas shows nothing while dragging");
    s.fact("works (live on screen, value in the document)");
  } });
  //#endregion 🖱️Pointer and live

  /** 🥇️ What a person reaches for first is walked first. */
  const rank = entry => ["pointer", "tool", "file", "key", "context", "layers", "field", "operation", "command"].indexOf(entry.area);
  for (const entry of rows.sort((x, y) => rank(x) - rank(y))) journey("basics", `basics ${entry.area} ${entry.name}`, entry.run, { onDemand: true, budget: 180000 });
}
