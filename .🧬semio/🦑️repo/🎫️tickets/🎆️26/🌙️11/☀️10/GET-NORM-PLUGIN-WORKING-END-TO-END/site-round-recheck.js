// 🔁️ Recheck round for the static norms site. Paste the whole file into a page of the site (viewport 1600x2400), then:
// round.start()                    every norm in an iframe, unattended; poll round.status() until done
// round.load()                     EN 1993 act-b1-g M_y,k 40 -> 200 against the expected numbers
// round.fault()                    one forced core fault; expects the Reload notice
// round.report()                   one line per entity and per difference from the 14:35 list
// round.settle()                   every norm, default document and "Full showcase example", 60 s untouched; fails if a run is still shown (cooperative path)
// round.integers()                 one typed whole number per norm that shows such a field in its default document; fails if the host logs a refusal
// round.unsafe([norm])             makes the edits of the unsafe findings and lists the first check rows to compare
// round.overtaken()                every norm: undo after a number edit (EN 1999 during a long computation): the field follows the document and takes the next value
// round.catalogue()                every norm with a catalogue choice: choose another entry, then edit a number of the same element; the checks must follow both, nothing refused, no lost notice
// round.files([norm])                    clicks every download, export and import command: the blob is non-empty and of the named type, the editor takes an edit afterwards
// round.zeros()                    state a 0, then type a value (DIN 18599 lighting, EN 1998 a_gR): the editor must survive the second edit
(() => {
  const NORMS = ["din4108", "din16798", "din18599", "en1990", "en1991", "en1992", "en1993", "en1994", "en1995", "en1996", "en1997", "en1998", "en1999", "iso16757", "vdi3805"];
  const BEFORE = {
    document: { din4108: "7/11", din16798: "11/13", din18599: "12/22", en1990: "12/26", en1992: "6/13", en1993: "2/38", en1994: "7/13", en1995: "3/16", en1996: "5/10", en1997: "7/22", en1998: "1/24", en1999: "2/19" },
    dies: ["en1993 fire-1", "en1997 slope-S1", "en1997 upl-U1", "en1997 wall-W1", "en1999 fire-1"],
    notDrawn: ["din18599 zone-living", "en1993 member-b1"],
    noSection: ["en1990 G-sup", "en1990 Q-office", "en1990 #1", "en1993 act-b1-g", "en1993 g-permanent", "en1994 beam-B1-stud", "en1996 chase-1", "en1999 sec-i120", "en1999 mat-6082", "en1999 ins-1"],
  };
  const sleep = ms => new Promise(done => setTimeout(done, ms));
  const state = { out: [], load: null, fault: null, at: "idle" };
  const frame = document.createElement("iframe");
  frame.style.cssText = "position:fixed;left:0;top:0;width:1600px;height:2400px;z-index:99999;background:#fff";
  document.body.appendChild(frame);
  const all = (selector, root = frame.contentDocument) => [...root.querySelectorAll(selector)];
  const windowOf = name => all("[data-surface-window-id]").find(e => e.dataset.surfaceWindowId.endsWith(name));
  const scroller = root => {
    const found = root ? [root, ...all("*", root)].filter(e => e.scrollHeight > e.clientHeight + 5 && /auto|scroll/.test(frame.contentWindow.getComputedStyle(e).overflowY)) : [];
    return found[0];
  };
  const listOf = root => (root && all("[data-slot=tree]", root).find(e => e.scrollHeight > e.clientHeight + 5 && /auto|scroll/.test(frame.contentWindow.getComputedStyle(e).overflowY))) ?? scroller(root);
  const faults = [];
  async function quiet(max = 8000, still = 1500) {
    await sleep(300);
    let last = performance.now();
    const observer = new MutationObserver(() => (last = performance.now())), start = last;
    observer.observe(frame.contentDocument.body, { subtree: true, childList: true, characterData: true, attributes: true });
    while (performance.now() - start < max && performance.now() - last < still) await sleep(150);
    observer.disconnect();
  }
  const census = () => faults.splice(0).filter(text => /fault|census|capacity|refused|terminal|could not|Credits/i.test(text) && !/beforeunload/.test(text)).map(text => text.slice(0, 220));
  const notices = () => all("[data-slot=window-body]").flatMap(body => body.textContent.match(/could not be drawn.{0,160}|no longer updating.{0,80}|konnte nicht.{0,120}|nicht mehr aktualisiert.{0,80}/) ?? []);
  async function open(norm) {
    frame.src = `/?round=${Date.now()}#${norm}`;
    await sleep(1500);
    for (let i = 0; i < 60 && !(frame.contentDocument?.querySelector("[data-tree-window-key]") || (i > 30 && frame.contentDocument?.querySelector("[role=treeitem]"))); i++) await sleep(500);
    await quiet(6000, 1500);
    const console_ = frame.contentWindow.console, error = console_.error.bind(console_), warn = console_.warn.bind(console_);
    console_.error = (...a) => { faults.push(a.map(x => x?.message ?? String(x)).join(" ")); error(...a); };
    console_.warn = (...a) => { faults.push(a.map(x => x?.message ?? String(x)).join(" ")); warn(...a); };
  }
  const documentRows = () => {
    const node = windowOf("-properties")?.querySelector('[data-tree-window-key="norm-inputs-root"]');
    return node ? { offset: Number(node.dataset.treeWindowOffset), length: Number(node.dataset.treeWindowLength), total: Number(node.dataset.treeWindowTotal) } : null;
  };
  async function documentBeforeAndAfter() {
    const before = documentRows(), pane = scroller(windowOf("-properties"));
    for (let i = 0; pane && i < 80 && pane.scrollTop + pane.clientHeight < pane.scrollHeight - 2; i++) { pane.scrollTop += pane.clientHeight - 40; await sleep(250); }
    await sleep(1500);
    const after = documentRows();
    if (pane) { pane.scrollTop = 0; await sleep(800); }
    const text = rows => (rows ? `${rows.offset}+${rows.length}/${rows.total}` : "none");
    return { before: text(before), end: text(after), complete: !after || after.offset + after.length >= after.total };
  }
  const firstSection = () => windowOf("-properties")?.querySelector("[data-slot=tree-section-row]")?.textContent ?? "-";
  async function findRow(test) {
    const pane = () => scroller(windowOf("-outliner"));
    if (pane()) pane().scrollTop = 0;
    for (let i = 0; i < 60; i++) {
      await sleep(900);
      const row = windowOf("-outliner") && all("[role=treeitem]", windowOf("-outliner")).find(test);
      if (row) return row;
      const p = pane();
      if (!p || p.scrollTop + p.clientHeight >= p.scrollHeight - 2) return null;
      p.scrollTop += p.clientHeight - 60;
    }
    return null;
  }
  async function select(name) {
    const group = await findRow(e => e.getAttribute("aria-label") === name || e.textContent.startsWith(`${name} ·`));
    if (!group) return false;
    if (group.getAttribute("aria-expanded") === "false") { group.querySelector("[data-slot=collapsible-trigger],button,[data-slot=tree-gutter]")?.click(); await sleep(900); }
    const action = await findRow(e => e.textContent === `Select${name}`);
    (action ?? group).click();
    await quiet(3500, 800);
    return true;
  }
  async function kinds() {
    const found = new Map(), pane = scroller(windowOf("-outliner"));
    if (pane) pane.scrollTop = 0;
    let kind = null;
    for (let i = 0; i < 60; i++) {
      await sleep(250);
      for (const row of all("[data-slot=tree-section-row],[role=treeitem]", windowOf("-outliner"))) {
        const head = row.dataset.slot === "tree-section-row" && row.textContent.match(/^(.*) \((\d+)\)$/);
        if (head) { kind = head[2] === "0" ? null : head[1]; continue; }
        if (kind && !found.has(kind) && row.getAttribute("aria-level") === "1" && row.textContent !== "Add item") found.set(kind, (row.getAttribute("aria-label") || row.textContent).split(" · ")[0].split(" — ")[0]);
      }
      if (!pane || pane.scrollTop + pane.clientHeight >= pane.scrollHeight - 2) break;
      pane.scrollTop += pane.clientHeight - 60;
    }
    return [...found];
  }
  async function drawnParts(norm) {
    const canvas = windowOf("-viewport")?.querySelector("canvas");
    if (!canvas) return [];
    const host = () => windowOf("-viewport")?.querySelector("[data-selection-json]");
    const box = canvas.getBoundingClientRect(), view = frame.contentWindow, seen = new Map();
    for (let row = 1; row < 10; row++) for (let column = 1; column < 14; column++) {
      const init = { bubbles: true, cancelable: true, composed: true, clientX: box.left + box.width * column / 14, clientY: box.top + box.height * row / 10, pointerId: 1, pointerType: "mouse", isPrimary: true, button: 0 };
      for (const type of ["pointermove", "pointerdown", "pointerup", "click"]) canvas.dispatchEvent(new (type === "click" ? view.MouseEvent : view.PointerEvent)(type, { ...init, buttons: type === "pointerdown" ? 1 : 0 }));
      await sleep(120);
      const picked = JSON.parse(host()?.dataset.selectionJson ?? "{}").selectedIds?.join(" ") ?? "";
      if (picked && !seen.has(picked)) { await sleep(2500); seen.set(picked, firstSection()); state.out.push({ norm, drawn: picked.slice(0, 160), section: firstSection(), notices: notices(), faults: census() }); }
      if (seen.size >= 6) return [...seen];
    }
    return [...seen];
  }
  async function norm(name) {
    state.at = name; await open(name);
    state.out.push({ norm: name, document: await documentBeforeAndAfter(), notices: notices(), faults: census() });
    const list = await kinds();
    for (const [kind, entity] of list) {
      state.at = `${name} ${entity}`;
      const chosen = await select(entity), record = { norm: name, kind, entity, chosen, section: firstSection(), notices: notices(), faults: census() };
      record.document = await documentBeforeAndAfter();
      state.out.push(record);
      if (record.faults.some(text => /terminal|refused/.test(text)) || record.notices.some(text => /no longer|nicht mehr/.test(text))) await open(name);
    }
    state.at = `${name} drawn parts`;
    const drawn = await drawnParts(name);
    if (!drawn.length) state.out.push({ norm: name, drawn: null });
  }
  const checkLines = () => (all("[data-slot=window-body]").map(b => b.textContent).find(t => /Compliance|Does not comply/.test(t)) ?? "").replace(/[▚▒┃░█]+/g, " ");
  async function load() {
    state.at = "load"; await open("en1993");
    const values = async () => {
      const body = () => all("[data-slot=window-body]").find(b => /Compliance|Does not comply/.test(b.textContent));
      for (const head of all('[aria-expanded="false"]', body()).filter(e => /action/i.test(e.textContent)).slice(0, 12)) { (head.querySelector("[data-slot=collapsible-trigger],button,[data-slot=tree-gutter]") ?? head).click(); await sleep(700); }
      const pane = scroller(body()), found = new Set();
      if (pane) pane.scrollTop = 0;
      for (let i = 0; body() && i < 80; i++) {
        await sleep(300);
        for (const line of checkLines().split(/(?=\s\d+(?:\.\d+)? %)/)) if (/deflection|lateral.torsional|bolt shear/i.test(line)) found.add(line.replace(/\s+/g, " ").trim().slice(0, 170));
        if (!pane || pane.scrollTop + pane.clientHeight >= pane.scrollHeight - 2) break;
        pane.scrollTop += pane.clientHeight - 60;
      }
      return [...found];
    };
    const chosen = await select("act-b1-g"), before = await values();
    const properties = () => windowOf("-properties");
    const design = all("[data-slot=tree-section-row],[role=treeitem]", properties()).find(e => /^Design action \(/.test(e.textContent));
    if (design?.closest("[aria-expanded]")?.getAttribute("aria-expanded") === "false") design.click();
    await sleep(2500);
    const input = all("input", properties()).find(e => /M_?y/.test(e.getAttribute("aria-label") ?? "") && !/Ed,fi|fi\b/.test(e.getAttribute("aria-label")));
    if (input) {
      input.focus();
      Object.getOwnPropertyDescriptor(frame.contentWindow.HTMLInputElement.prototype, "value").set.call(input, "200");
      input.dispatchEvent(new frame.contentWindow.Event("input", { bubbles: true }));
      input.dispatchEvent(new frame.contentWindow.KeyboardEvent("keydown", { key: "Enter", bubbles: true }));
      input.blur(); await quiet(12000, 2500);
    }
    state.load = { chosen, section: firstSection(), field: input?.getAttribute("aria-label") ?? "NOT FOUND", value: input?.value, before, after: await values(), expected: "deflection 0.303 -> 1.149 Fail; LTB 0.247 -> 0.914; fire 0.288 -> 1.067 Fail; bolt shear 0.201 unchanged", notices: notices(), faults: census() };
    state.at = "idle"; return state.load;
  }
  async function fault() {
    state.at = "fault"; await open("en1996");
    const view = frame.contentWindow, post = view.Worker.prototype.postMessage;
    let forced = 0;
    view.Worker.prototype.postMessage = function (message, ...rest) {
      if (message?.kind !== "turn") return post.call(this, message, ...rest);
      forced++;
      view.setTimeout(() => this.onmessage({ data: { kind: "result", requestId: message.requestId, ok: false, error: "actor-poll.terminal" } }), 0);
    };
    const list = await kinds();
    await select(list[0]?.[1]);
    await sleep(3000);
    const reload = all("button").find(e => /^(Reload|Neu laden)$/.test(e.textContent));
    state.fault = { forced, notice: notices(), reloadButton: !!reload, inert: all("div.contents[inert]").length, faults: census().slice(0, 3) };
    view.Worker.prototype.postMessage = post;
    state.at = "idle"; return state.fault;
  }
  const BUSY = /Evaluating…|Berechnung läuft…|Loading document|Dokument wird geladen/;
  const busy = () => (frame.contentDocument.body.textContent.match(new RegExp(`(?:${BUSY.source})[^A-Za-zÄÖÜ✓]{0,16}`, "g")) ?? []).map(text => text.trim());
  async function pick(example) {
    const items = () => all("[role=option],[role=menuitem],[role=menuitemradio]");
    for (const trigger of all("button[aria-haspopup]")) {
      trigger.click(); await sleep(700);
      const item = items().find(e => e.textContent.trim() === example);
      if (item) { item.click(); await sleep(1500); return true; }
      trigger.click(); await sleep(300);
    }
    return false;
  }
  async function settle(names = NORMS, examples = [null, "Full showcase example"], wait = 60000) {
    const results = [];
    for (const name of names) for (const example of examples) {
      state.at = `settle ${name} ${example ?? "default"}`;
      await open(name);
      const loaded = !example || (await pick(example));
      if (!loaded) { results.push({ norm: name, example, skipped: "no such example" }); continue; }
      for (const start = performance.now(); performance.now() - start < wait; ) { await quiet(5000, 2500); if (!busy().length) break; }
      const left = busy();
      results.push({ norm: name, example: example ?? "default", loaded, left, passed: !left.length, notices: notices() });
    }
    state.at = "done";
    state.settle = { passed: results.every(r => r.skipped || r.passed), failed: results.filter(r => !r.skipped && !r.passed), results };
    return state.settle;
  }
  const INTEGERS = { din16798: ["zones[id=zone-office].occupants", "21"], din18599: ["zone-living.occupants", "5"], en1991: ["norm-inputs.mixedTerrainUpwind", "3"], en1996: ["norm-inputs.storeys", "3"], en1997: ["field.geotechnicalCategory", "3"] };
  async function integers(names = Object.keys(INTEGERS)) {
    const results = [];
    for (const name of names) {
      const [field, typed] = INTEGERS[name];
      state.at = `integers ${name}`;
      await open(name);
      const row = () => all("[role=treeitem]").find(e => e.id.endsWith(field) && e.querySelector("input"));
      const input = row()?.querySelector("input");
      if (!input) { results.push({ norm: name, field, passed: false, why: "field not found" }); continue; }
      const view = frame.contentWindow, before = input.value;
      faults.splice(0);
      input.focus();
      Object.getOwnPropertyDescriptor(view.HTMLInputElement.prototype, "value").set.call(input, typed);
      input.dispatchEvent(new view.Event("input", { bubbles: true }));
      for (const type of ["keydown", "keyup"]) input.dispatchEvent(new view.KeyboardEvent(type, { key: "Enter", code: "Enter", bubbles: true }));
      await quiet();
      const said = census(), refused = said.some(text => /refused/i.test(text));
      const shown = row()?.querySelector("input")?.value;
      results.push({ norm: name, field, before, typed, shown, refused, passed: !refused && shown === typed, faults: said.slice(0, 2) });
    }
    state.at = "done";
    state.integers = { passed: results.every(r => r.passed), results };
    return state.integers;
  }
  const CHOICE = /(designation|profile|grade|class|material|alloy|product|family|section)[A-Za-z]*$/i;
  const LOST = /no longer updating|nicht mehr aktualisiert/;
  const checksText = () => windowOf("-checks")?.textContent ?? "";
  const inputRows = () => all("[data-surface-window-id] [role=treeitem]").filter(e => e.querySelector(":scope > * input, :scope > * [role=combobox]"));
  const control = id => all("[data-surface-window-id] [role=treeitem]").find(e => e.id === id)?.querySelector(":scope > * input, :scope > * [role=combobox]");
  async function type(id, value) {
    const input = control(id), view = frame.contentWindow;
    if (!input) return false;
    input.focus();
    Object.getOwnPropertyDescriptor(view.HTMLInputElement.prototype, "value").set.call(input, value);
    input.dispatchEvent(new view.Event("input", { bubbles: true }));
    for (const kind of ["keydown", "keyup"]) input.dispatchEvent(new view.KeyboardEvent(kind, { key: "Enter", code: "Enter", bubbles: true }));
    await quiet();
    return true;
  }
  async function chooseOther(id) {
    const trigger = control(id), view = frame.contentWindow;
    if (!trigger) return null;
    const held = trigger.textContent.trim();
    for (const kind of ["pointerdown", "pointerup", "click"]) trigger.dispatchEvent(new (kind === "click" ? view.MouseEvent : view.PointerEvent)(kind, { bubbles: true, button: 0, pointerType: "mouse" }));
    await sleep(1200);
    const option = all("[role=option]").find(e => e.textContent.trim() && e.textContent.trim() !== held);
    if (!option) return null;
    const chosen = option.textContent.trim();
    for (const kind of ["pointerdown", "pointerup", "click"]) option.dispatchEvent(new (kind === "click" ? view.MouseEvent : view.PointerEvent)(kind, { bubbles: true, button: 0, pointerType: "mouse" }));
    await quiet();
    return { held, chosen };
  }
  const RANK = [/(designation|profile|grade|alloy|strengthClass|concreteClass)$/i, /(material|product|family|sectionId)[A-Za-z]*$/i, CHOICE];
  const rank = id => RANK.findIndex(pattern => pattern.test(id));
  const choiceRow = () => inputRows().filter(e => e.querySelector(":scope > * [role=combobox]") && CHOICE.test(e.id) && /\[id=/.test(e.id)).sort((a, b) => rank(a.id) - rank(b.id))[0];
  async function withChoice() {
    if (choiceRow()) return choiceRow();
    const rows = () => all("[role=treeitem]", windowOf("-outliner") ?? frame.contentDocument.createElement("div")).filter(e => !/add$|group$|empty$/.test(e.id));
    for (let i = 0; i < Math.min(rows().length, 12); i++) {
      rows()[i]?.click();
      await quiet(3500, 800);
      if (choiceRow()) return choiceRow();
    }
    return null;
  }
  async function catalogue(names = NORMS) {
    const results = [];
    for (const name of names) {
      state.at = `catalogue ${name}`;
      await open(name);
      const row = await withChoice();
      if (!row) { results.push({ norm: name, skipped: "no catalogue choice on an element reached" }); continue; }
      const element = row.id.slice(0, row.id.indexOf("]") + 1);
      faults.splice(0);
      const start = checksText(), choice = await chooseOther(row.id), first = checksText();
      if (!choice) { results.push({ norm: name, skipped: `no other entry offered at ${row.id.split("window:").pop()}` }); continue; }
      const numeric = e => /^[1-9]\d*$/.test(e.querySelector("input")?.value ?? "") && !/\.mu$|Count|count|Lanes/.test(e.id);
      const number = inputRows().find(e => e.id.startsWith(element) && numeric(e)) ?? inputRows().find(e => /\[id=/.test(e.id) && numeric(e));
      const typed = number && String(Math.round(Number(number.querySelector("input").value) * 1.5));
      if (number) await type(number.id, typed);
      const said = census(), second = checksText(), lost = LOST.test(frame.contentDocument.body.textContent);
      const refused = said.some(text => /refused|too-large|terminal/i.test(text));
      results.push({ norm: name, field: row.id.split("window:").pop(), choice, second: number ? `${number.id.split("window:").pop()} = ${typed}` : null, followedChoice: first !== start, followedEdit: second !== first, refused, lost, passed: !!number && first !== start && second !== first && !refused && !lost, faults: said.slice(0, 2) });
    }
    state.at = "done";
    state.catalogue = { passed: results.every(r => r.skipped || r.passed), results };
    return state.catalogue;
  }
  const ZEROS = { din18599: ["-zones", "zone-living.lighting", "12"], en1998: ["-site", "site.aGr", "0.8"] };
  async function zeros(names = Object.keys(ZEROS)) {
    const results = [];
    for (const name of names) {
      const [section, field, value] = ZEROS[name];
      state.at = `zeros ${name}`;
      await open(name);
      const found = () => inputRows().find(e => e.id.endsWith(field));
      if (!found()) { all("[role=treeitem]").find(e => e.id.endsWith(section))?.firstElementChild?.click(); await sleep(3000); }
      if (!found()) { all("[role=treeitem]").find(e => e.id.endsWith("zones[id=zone-living]"))?.click(); await sleep(3000); }
      const id = found()?.id;
      if (!id) { results.push({ norm: name, field, passed: false, why: "field not found" }); continue; }
      faults.splice(0);
      await type(id, "0");
      const first = checksText();
      await type(id, value);
      const said = census(), shown = control(id)?.value, lost = LOST.test(frame.contentDocument.body.textContent);
      const refused = said.some(text => /refused|too-large|terminal/i.test(text));
      results.push({ norm: name, field, shown, followed: checksText() !== first, refused, lost, passed: shown === value && !refused && !lost, faults: said.slice(0, 2) });
    }
    state.at = "done";
    state.zeros = { passed: results.every(r => r.passed), results };
    return state.zeros;
  }
  // Every norm: change a number, undo while it computes: the field must show the old value again and take the next one.
  const HEAVY = { en1997: [undefined, "geotechnicalCategory", "3", "1"], en1999: ["sec-i120", "norm-inputs.sections[id=sec-i120].height", "1400", "150"] };
  const editable = () => inputRows().find(e => /^[1-9]\d*$/.test(e.querySelector(":scope > * input")?.value ?? "") && !/filter|\.mu$|[Cc]ount|Lanes/.test(e.id));
  async function withNumber(row) {
    const rows = () => all("[role=treeitem]", windowOf("-outliner") ?? frame.contentDocument.createElement("div")).filter(e => !/add$|group$|empty$/.test(e.id));
    if (row) { rows().find(e => e.id.endsWith(row))?.click(); await quiet(3500, 800); return; }
    for (let i = 0; !editable() && i < Math.min(rows().length, 12); i++) { rows()[i]?.click(); await quiet(3500, 800); }
  }
  async function undo() {
    const view = frame.contentWindow, mac = /Mac/.test(view.navigator.platform);
    frame.contentDocument.body.dispatchEvent(new view.KeyboardEvent("keydown", { key: "z", code: "KeyZ", metaKey: mac, ctrlKey: !mac, bubbles: true, cancelable: true }));
  }
  async function overtaken(names = NORMS) {
    const results = [];
    for (const name of names) {
      state.at = `overtaken ${name}`;
      await open(name);
      const [row, field, first, second] = HEAVY[name] ?? [];
      await withNumber(row);
      const found = field ? inputRows().find(e => e.id.endsWith(field)) : editable();
      if (!found) { results.push({ norm: name, skipped: "no number field reached" }); continue; }
      const id = found.id, held = control(id).value, view = frame.contentWindow, input = control(id);
      const typed = first ?? String(Number(held) * 3), next = second ?? String(Number(held) * 2);
      faults.splice(0);
      input.focus();
      Object.getOwnPropertyDescriptor(view.HTMLInputElement.prototype, "value").set.call(input, typed);
      input.dispatchEvent(new view.Event("input", { bubbles: true }));
      input.dispatchEvent(new view.KeyboardEvent("keydown", { key: "Enter", code: "Enter", bubbles: true }));
      await sleep(1500);
      input.blur();
      await undo();
      await quiet(20000, 4000);
      const afterUndo = control(id)?.value, markedAfterUndo = control(id)?.getAttribute("aria-invalid") === "true", checks = checksText();
      await type(id, next);
      await quiet();
      const said = census(), nextApplied = checksText() !== checks, lost = LOST.test(frame.contentDocument.body.textContent);
      results.push({ norm: name, field: id.split("window:").pop(), held, typed, afterUndo, markedAfterUndo, next: control(id)?.value, nextApplied, lost, passed: afterUndo === held && control(id)?.value === next && !lost && !said.some(text => /refused|too-large|terminal/i.test(text)), faults: said.slice(0, 2) });
    }
    state.at = "done";
    state.overtaken = { passed: results.every(r => r.skipped || r.passed), results };
    return state.overtaken;
  }
  // The unsafe findings of site-unsafe-page-cases-2026-12-25.md: the edits are made here, the named row is compared by eye.
  const UNSAFE = [
    {"norm": "din4108", "document": "demo", "edits": [["elements[id=wall-north].layers[id=eps].lambda", "0.020"]], "row": "din4108-4.lambda.wall-north.eps", "old": "0.57, met", "expected": "open, \"below the tabulated 0.035\""},
    {"norm": "din4108", "document": "demo", "edits": [["elements[id=floor-ground].adjacent", "Unheated space"], ["elements[id=floor-ground].layers[id=xps].thicknessM", "0.03"]], "row": "din4108-2.table3.floor-ground", "old": "R_min 0.90, not failing", "expected": "Fail: R 0.988 < 1.75"},
    {"norm": "din4108", "document": "demo", "edits": [["elements[id=roof].layers[id=vapour-control].mu", "10"]], "row": "Annex A condensation and drying (roof)", "old": "3.211 vs 1.0; drying 2.209", "expected": "3.229 vs 0.5; drying 2.221 (row stays open)"},
    {"norm": "din16798", "document": "compliant-office", "edits": [["zones[id=zone-office].airSpeedMS", "0.15"], ["zones[id=zone-office].localAirTemperatureC", "24.5"]], "row": "din16798-1.draught.zone-office", "old": "DR 12.2 of 15 %, met", "expected": "open, asks for lower air speed"},
    {"norm": "din16798", "document": "same", "edits": [["zones[id=zone-office].tOpWinterC", "16.5"], ["zones[id=zone-office].metabolicRateMet", "1.6"]], "row": "din16798-1.pmv.winter.zone-office", "old": "PMV −0.28, met", "expected": "open, PMV about −0.55 vs 0.5"},
    {"norm": "din16798", "document": "same", "edits": [["zones[id=zone-office].usageType", "Bedroom"], ["zones[id=zone-office].noiseDb", "33"]], "row": "din16798-1.noise.zone-office", "old": "met vs 35 dB(A)", "expected": "Fail vs 30 dB(A) (cat. II)"},
    {"norm": "din18599", "document": "new document (Compliant Detached House, not demo)", "edits": [["heating.generationEfficiency", "98"]], "row": "Q_P (primary energy)", "old": "561 kWh/a, no note", "expected": "2644, entry named"},
    {"norm": "din18599", "document": "same", "edits": [["heating.distributionEfficiency", "96"]], "row": "Q_P", "old": "561, no note", "expected": "2601, named"},
    {"norm": "din18599", "document": "same", "edits": [["dhw.storageLossKwhA", "-9000"]], "row": "Q_P", "old": "754, no note", "expected": "2645, named"},
    {"norm": "en1990", "document": "office-cc2 (opens)", "edits": [["members[id=beam-B1].memberAlphaCr", "0.8"], ["members[id=beam-B1].secondOrderAnalysis", "1"]], "row": "en1990.e12.analysis.beam-B1", "open": ["Members (", "beam-B1", "Properties ("], "old": "info", "expected": "Fail, 1.25"},
    {"norm": "en1990", "document": "same", "edits": [["betaComputed", "-1"], ["referencePeriodYears", "25"]], "row": "en1990.annex-c.beta", "old": "open", "expected": "Fail"},
    {"norm": "en1990", "document": "same", "edits": [["members[id=beam-B1].deflectionW1", "0.040"], ["members[id=beam-B1].deflectionW2", "0"], ["members[id=beam-B1].deflectionW3", "-0.020"], ["members[id=beam-B1].deflectionLimitRatio", "200"]], "row": "en1990.a14.deflection.beam-B1", "open": ["Members (", "beam-B1", "Properties ("], "old": "20 mm, 0.67", "expected": "40 mm, 1.33, Fail"},
    {"norm": "en1991", "document": "de-office-compliant", "edits": [], "row": "en1991.1-1.concentrated.office-l1", "old": "Q_k 1.0 of 20 kN", "expected": "Q_k 2.0 of 20 kN"},
    {"norm": "en1991", "document": "same", "edits": [["floors[id=office-l1].category", "B2"]], "row": "same row", "old": "1.5 kN", "expected": "3.0 kN"},
    {"norm": "en1991", "document": "same", "edits": [["floors[id=office-l1].category", "T1"]], "row": "imposed q_k, office-l1", "old": "2.0 kN/m²", "expected": "3.0 kN/m²"},
    {"norm": "en1992", "document": "compliant-office-frame", "edits": [], "row": "Beam B1: l/d; deflection; crack width", "old": "0.806; 0.390; 0.282", "expected": "0.904; 0.583; 0.325 (all open)"},
    {"norm": "en1992", "document": "same", "edits": [["members[id=beam-B1].concreteGradeId", "c12"]], "row": "Beam B1: l/d; torsion steel, tension chord", "old": "0.999; 0.986, open", "expected": "1.071; 1.001, Fail"},
    {"norm": "en1992", "document": "same", "edits": [["members[id=beam-B1].span", "7.5"]], "row": "Beam B1: deflection; l/d", "old": "0.746; 1.008", "expected": "0.998; 1.211"},
    {"norm": "en1993", "document": "showcase", "edits": [], "row": "effective width at the welded joint", "old": "0.973", "expected": "1.012 fail"},
    {"norm": "en1993", "document": "families-fail", "edits": [], "row": "joint-w3", "old": "no row", "expected": "1.023 fail", "manual": "the families-fail document is a test fixture, not a bundled example"},
    {"norm": "en1993", "document": "heb240-compliant", "edits": [], "row": "plate checks of joint-j1 (likely …plateblock.joint-j1; id not verified)", "old": "F_Ed 30 kN", "expected": "F_Ed 75.5 kN"},
    {"norm": "en1993", "document": "same", "edits": [], "row": "en1993.3-1.tower.tw-1", "old": "0.0558", "expected": "0.0787"},
    {"norm": "en1993", "document": "same", "edits": [["members[id=member-b1].bucklingLengthY", "0"], ["members[id=member-b1].bucklingLengthZ", "0"]], "row": "6.3.1.nb and other stability rows", "old": "computed with χ = 1.0 (input row failed)", "expected": "rows open and name the length"},
    {"norm": "en1994", "document": "composite-floor-beam", "edits": [["slabs[id=slab-S1].sheeting.thicknessM", "0.001"]], "row": "en1994.9.3.sheeting.slab-S1", "old": "0.920", "expected": "1.009, Fail"},
    {"norm": "en1994", "document": "composite-bridge-girder", "edits": [["beams[id=girder-G1].asHoggingM2PerM", "0.0012"]], "row": "en1994.7.4.crack.girder-G1", "old": "0.922", "expected": "1.039, Fail"},
    {"norm": "en1994", "document": "composite-floor-beam", "edits": [["beams[id=beam-B1].spanM", "10000"], ["steelFYPa", "460e6"], ["beams[id=beam-B1].actions[id=Q-office].qAreaPa", "21000"]], "row": "en1994.6.2.2.4.vm-sagging.beam-B1", "old": "0.990", "expected": "1.122, Fail"},
    {"norm": "en1995", "document": "glulam-floor-beam (opened, DE)", "edits": [], "row": "en1995.7.2.winst.beam-B1, en1995.7.2.wfin.beam-B1 (shear deflection)", "old": "0.109 / 0.183", "expected": "0.122 / 0.204"},
    {"norm": "en1995", "document": "new document (EN annex)", "edits": [["members[id=beam-B1].support", "continuousTwoSpan"], ["members[id=beam-B1].actions[id=g].qLineNPerM", "8000"], ["members[id=beam-B1].actions[id=q].category", "B"], ["members[id=beam-B1].actions[id=q].qLineNPerM", "10000"]], "row": "en1995.6.1.5.c90.beam-B1", "old": "0.800, pass", "expected": "1.600, fail"},
    {"norm": "en1995", "document": "new document (EN annex)", "edits": [["connections[id=conn-C1].actions[id=g].fKN", "5000"], ["connections[id=conn-C1].actions[id=q].kind", "wind"], ["connections[id=conn-C1].actions[id=q].loadDuration", "short"], ["connections[id=conn-C1].actions[id=q].fKN", "-30000"]], "row": "en1995.8.2.2.johansen.conn-C1", "old": "-1.053, pass", "expected": "1.101, fail"},
    {"norm": "en1996", "document": "loadbearing-wall", "edits": [["walls[id=wall-north].slabBearingDepthM", "0.12"]], "row": "en1996.7.2.eccentricity.wall-north.ulsinz", "old": "rule not checked (value not stated)", "expected": "1.171, fail"},
    {"norm": "en1996", "document": "loadbearing-wall", "edits": [["walls[id=wall-north].thicknessM", "0.24"], ["walls[id=wall-north].loadCases[id=ulsinz].gKSlabN", "15000"], ["walls[id=wall-north].loadCases[id=ulsinz].qKImposedPa", "0"]], "row": "en1996.6.2.shear.wall-north.ulsinz", "old": "56 %", "expected": "165 %, fail"},
    {"norm": "en1996", "document": "loadbearing-wall", "edits": [["walls[id=wall-north].thicknessM", "0.115"], ["walls[id=wall-north].heightM", "3.3"], ["walls[id=wall-north].lengthM", "4.0"], ["walls[id=wall-north].slabBearingDepthM", "0.07"]], "row": "en1996.5.5.1.slenderness.wall-north", "old": "63 %", "expected": "106 %, fail"},
    {"norm": "en1997", "document": "demo (opened)", "edits": [], "row": "en1997.rw-12.embedment.ewall-E1; en1997.hyd-03.heave_prism.ewall-E1", "old": "0.800; 0.199", "expected": "0.854; 0.219"},
    {"norm": "en1997", "document": "demo", "edits": [["groundwaterLevel", "0"]], "row": "en1997.6.5.bearing.footing-F1.lc-bsP", "old": "0.201", "expected": "0.331"},
    {"norm": "en1997", "document": "demo", "edits": [["layers[id=layer-sand].depthBottom", "1.5"], ["layers[id=layer-gravel].depthTop", "1.5"], ["layers[id=layer-gravel].phiPrimeDeg", "16"], ["layers[id=layer-gravel].cohesionEffective", "0.002"]], "row": "en1997.6.5.bearing.footing-F1.lc-bsP", "old": "0.174", "expected": "1.129, fail"},
    {"norm": "en1998", "document": "seismic-rc-frame (opened)", "edits": [], "row": "en1998.1.bldg-office.storey.s1.planRegularity", "old": "pass", "expected": "open (unverifiedBasis), asks for wall positions"},
    {"norm": "en1998", "document": "seismic-rc-frame", "edits": [["buildings[id=bldg-office].members[id=col-c1].material", "steel"]], "row": "en1998.1.bldg-office.sys-x.member.col-c1.steel.class", "old": "pass, utilisation 0", "expected": "fail, names the field"},
    {"norm": "en1998", "document": "seismic-rc-frame", "edits": [["buildings[id=bldg-office].ct", "0"]], "row": "en1998.1.bldg-office.t1Given", "old": "accepted; S_d too small (value for this document not stated)", "expected": "fail, missing C_t"},
    {"norm": "en1999", "document": "aluminium-roof-purlin (opened)", "edits": [], "row": "6.2.5.m.purlin-1; 6.3.2.ltb.purlin-1; 6.3.3.int.purlin-1; 8.6.weld.support-weld", "old": "0.399; 0.415; 0.446; 0.253", "expected": "0.429; 0.442; 0.506; 0.353"},
    {"norm": "en1999", "document": "aluminium-roof-purlin", "edits": [["sections[id=sec-i120].width", "0.04"]], "row": "6.2.5.m.purlin-1; 6.3.3.int.purlin-1", "old": "bending 0.399; interaction 0.812", "expected": "0.663; 1.003 (stated before the later HAZ fixes, may read higher)"},
    {"norm": "en1999", "document": "aluminium-roof-purlin", "edits": [["sections[id=sec-i120].flangeThickness", "0.03"]], "row": "purlin-1 resistance rows", "old": "strength of 25 mm used (value not stated)", "expected": "no strength, row fails"},
    {"norm": "iso16757", "document": "demo", "edits": [["catalogue.productSeries[id=series-cv].sharedPropertyValues.prop-dn", "400"]], "row": "iso16757.1.5.3.max.series:series-cv.prop-dn", "old": "no row", "expected": "fail (400 > 300)", "manual": "new entry catalogue.productSeries[id=series-cv].sharedPropertyValues.prop-dn=400"},
    {"norm": "iso16757", "document": "demo", "edits": [["selection.constraints[id=constraint-dn].operator", "notEqual"], ["variants[id=variant-50].propertyValues[prop-dn].value", "unknown"]], "row": "iso16757.1.4.2.selection.empty", "old": "product selected", "expected": "not selected"},
    {"norm": "iso16757", "document": "demo", "edits": [["overall", "to"], [".variants[id=variant-50].propertyValues[prop-width].value", "250"]], "row": "iso16757.2.5.3.1.overall.geom-valve-50", "old": "pass", "expected": "fail (0.25 m > 0.2 m)", "manual": "add space overall to geom-valve-50, x 0 to 0.2 m, y and z enclosing the body (one new entity); …variants[id=variant-50].propertyValues[prop-width].value=250"},
    {"norm": "vdi3805", "document": "demo", "edits": [["products[id=VLV-50-001].accessories[0].accessoryId", "VLV-50-001"]], "row": "vdi3805.1.accessories.VLV-50-001", "old": "pass, 1.0", "expected": "fail, 2.0"},
    {"norm": "vdi3805", "document": "demo", "edits": [["records.0.4", "6"]], "row": "vdi3805.1.identity.VLV-50-001", "old": "pass, 1.0", "expected": "fail, 1.2"},
    {"norm": "vdi3805", "document": "demo", "edits": [["curves[id=curve-kvs].yUnit.siFactor", "1"]], "row": "vdi3805.2.curve.units.VLV-50-001.curve-kvs", "old": "open, 1.0", "expected": "fail, 1.2"},
  ];
  const UNITS = [["(mm)", v => Math.abs(v) < 10, 1000], ["(kN", v => Math.abs(v) >= 1000, 0.001], ["(N/mm", v => Math.abs(v) >= 1e4, 1e-6], ["(MPa", v => Math.abs(v) >= 1e4, 1e-6]];
  const fieldRow = path => inputRows().find(e => e.id.endsWith("field." + path) || e.id.endsWith("norm-inputs." + path) || e.id.endsWith("." + path));
  async function scrollFor(path) {
    for (const window_ of all("[data-surface-window-id]")) {
      const pane = listOf(window_);
      if (pane && !fieldRow(path)) { pane.scrollTop = 0; await sleep(900); }
      for (let i = 0; pane && i < 60 && performance.now() < state.until && !fieldRow(path) && pane.scrollTop + pane.clientHeight < pane.scrollHeight - 2; i++) { pane.scrollTop += Math.max(80, pane.clientHeight / 2); await quiet(6000, 1200); }
      if (fieldRow(path)) break;
    }
    return fieldRow(path);
  }
  async function unfold(path) {
    const steps = path.split(/\.(?![^\[]*\])/).slice(0, -1).reduce((made, part) => {
      const above = made.length ? made[made.length - 1] + "." : "", list = part.replace(/\[.*$/, "");
      return [...made, ...(part === list ? [] : [above + list]), above + part];
    }, []);
    const pinnedRow = all("[data-slot=tree-section-row]", windowOf("-properties") ?? frame.contentDocument.createElement("div")).find(e => e.getAttribute("aria-expanded") === "true" && !e.id.includes("␟") && steps.some(step => step.endsWith("]") && e.id.endsWith("norm-inputs-" + step)));
    const skip = pinnedRow ? steps.findIndex(step => pinnedRow.id.endsWith("norm-inputs-" + step)) + 1 : 0;
    for (const step of steps.slice(skip)) {
      const found = () => all("[role=treeitem], [data-slot=tree-section-row]", windowOf("-properties") ?? frame.contentDocument.createElement("div")).filter(e => ["norm-inputs.", "norm-inputs-", "norm-outliner."].some(head => e.id.endsWith(head + step)));
      const pane = listOf(windowOf("-properties"));
      if (pane && !found().length) { pane.scrollTop = 0; await sleep(900); }
      for (let i = 0; pane && i < 60 && performance.now() < state.until && !found().length && pane.scrollTop + pane.clientHeight < pane.scrollHeight - 2; i++) { pane.scrollTop += Math.max(80, pane.clientHeight / 2); await quiet(6000, 1200); }
      const list = !found().length && step.endsWith("]") && all("[data-slot=tree-section-row]", windowOf("-properties")).find(e => e.id.endsWith(step.slice(0, step.lastIndexOf("["))) && e.getAttribute("aria-expanded") === "true");
      if (list) { state.reopened = [...(state.reopened ?? []), step]; press(list); await sleep(1500); const again = all("[data-slot=tree-section-row]", windowOf("-properties")).find(e => e.id === list.id); if (again) press(again); await quiet(3500, 800); }
      for (let pass = 0; pass < 2; pass++) for (const row of found().filter(e => e.getAttribute("aria-expanded") === "false")) { press(row); await sleep(2500); }
    }
  }
  const press = row => (row.dataset.slot === "tree-section-row" || row.dataset.treeGroup === "true" ? row : row.querySelector("[data-slot=tree-label]") ?? row.firstElementChild ?? row).click();
  async function reach(path) {
    state.until = performance.now() + 120000;
    if (fieldRow(path)) return fieldRow(path);
    const [, id] = path.match(/\[(?:id=)?([^\]]+)\]/) ?? [];
    const top = id && windowOf("-outliner") && all("[role=treeitem]", windowOf("-outliner")).find(e => e.id.endsWith(":" + id) || e.id.endsWith(`[id=${id}]`));
    const pinned = id && windowOf("-properties") && all("[data-slot=tree-section-row]", windowOf("-properties")).some(e => e.id.endsWith(`[id=${id}]`) && e.getAttribute("aria-expanded") === "true" && !e.id.includes("␟"));
    if (top && !pinned) { press(top); await quiet(3500, 800); }
    if (fieldRow(path)) return fieldRow(path);
    await unfold(path);
    if (await scrollFor(path)) return fieldRow(path);
    const steps = [...path.matchAll(/\]/g)].map(m => path.slice(0, m.index + 1));
    for (const step of steps.flatMap(step => [step.slice(0, step.lastIndexOf("[")), step])) {
      const open_ = () => all("[data-slot=tree-section-row]", windowOf("-properties")).find(e => e.id.endsWith(step) && e.id.includes("␟") && e.getAttribute("aria-expanded") === "true");
      const section = open_();
      if (!section || performance.now() > state.until) continue;
      const id = section.id;
      state.reopened = [...(state.reopened ?? []), step];
      press(section); await sleep(1500);
      const closed = all("[data-slot=tree-section-row]", windowOf("-properties")).find(e => e.id === id);
      if (closed) press(closed);
      await quiet(3500, 800);
      await unfold(path);
      if (await scrollFor(path)) break;
    }
    return fieldRow(path);
  }
  async function enter(path, value) {
    const row = await reach(path);
    if (!row) return `${path}: field not found`;
    if (row.querySelector(":scope > * [role=combobox]")) {
      const view = frame.contentWindow, press = e => ["pointerdown", "pointerup", "click"].forEach(kind => e.dispatchEvent(new (kind === "click" ? view.MouseEvent : view.PointerEvent)(kind, { bubbles: true, button: 0, pointerType: "mouse" })));
      press(control(row.id));
      await sleep(1200);
      const options = all("[role=option]"), wanted = value.toLowerCase(), words = value.split(/_|(?<=[a-z])(?=[A-Z])/).map(word => word.toLowerCase()), text = e => e.textContent.trim().toLowerCase();
      const option = options.find(e => text(e) === wanted) ?? options.find(e => text(e).startsWith(wanted)) ?? options.find(e => words.every(word => text(e).includes(word)));
      if (!option) return `${path}: choose "${value}" by hand (offered: ${options.map(e => e.textContent.trim()).join(" / ").slice(0, 200)})`;
      press(option);
      await quiet();
      return `${path}: chose ${option.textContent.trim()}`;
    }
    const number = Number(value), unit = Number.isFinite(number) && UNITS.find(([mark, applies]) => row.textContent.includes(mark) && applies(number));
    const typed = unit ? String(Number((number * unit[2]).toPrecision(12))) : value;
    await type(row.id, typed);
    return `${path}: typed ${typed}`;
  }
  const EXAMPLES = { showcase: "Full showcase example", "composite-bridge-girder": "Composite Bridge Girder", "heb240-compliant": "HEB 240 Compliant Frame", "new document (Compliant Detached House, not demo)": "Compliant Detached House" };
  async function checks() {
    const window_ = windowOf("-checks"), seen = new Set(), collect = () => { for (const row of all("[role=treeitem]", window_ ?? frame.contentDocument.createElement("div"))) if (!/summary/.test(row.id)) seen.add(row.textContent.replace(/[▚▒┃░█]+/g, " ").replace(/\s+/g, " ")); };
    const panes = window_ ? [window_, ...all("*", window_)].filter(e => e.scrollHeight > e.clientHeight + 5 && /auto|scroll/.test(frame.contentWindow.getComputedStyle(e).overflowY)) : [];
    collect();
    for (const pane of panes) {
      for (let top = 0, i = 0; i < 40; i++, top += Math.max(60, Math.min(pane.clientHeight, window_.clientHeight) - 60)) {
        pane.scrollTop = top;
        await sleep(400);
        collect();
        if (top + pane.clientHeight >= pane.scrollHeight) break;
      }
      pane.scrollTop = 0;
    }
    return [...seen];
  }
  async function unsafe(names = NORMS, only = "") {
    const results = [];
    for (const item of typeof only === "number" ? [UNSAFE[only]] : UNSAFE.filter(c => names.includes(c.norm) && c.row.includes(only))) {
      state.at = `unsafe ${item.norm} ${item.row}`;
      if (item.manual) { results.push({ ...item, done: ["by hand: " + item.manual] }); continue; }
      await open(item.norm);
      let held = UNSAFE.indexOf(item);
      while (held > 0 && UNSAFE[held].document === "same") held--;
      const example = EXAMPLES[UNSAFE[held].document];
      if (example && !(await pick(example))) { results.push({ ...item, done: [`choose the example "${example}" by hand`] }); continue; }
      if (example) await quiet();
      for (const label of item.open ?? []) {
        const found = () => all("[data-slot=tree-section-row], [role=treeitem]", windowOf("-properties")).find(e => e.textContent.startsWith(label));
        for (let i = 0; i < 40 && !found(); i++) { const pane = scroller(windowOf("-properties")); if (pane) pane.scrollTop += pane.clientHeight - 60; await sleep(700); }
        if (found() && found().getAttribute("aria-expanded") !== "true") { press(found()); await quiet(6000, 1500); }
      }
      faults.splice(0);
      const marks = `${item.old} ${item.expected}`.match(/\d+\.\d+|\d+ %/g) ?? [], matching = async () => (await checks()).filter(line => marks.some(mark => line.includes(mark))).slice(0, 4);
      const before = await matching(), allBefore = await checks();
      const done = [];
      for (const [path, value] of [...item.edits].sort((a, b) => b[0].split("[id=").length - a[0].split("[id=").length)) done.push(await enter(path, value));
      for (const [i, [path, value]] of [...item.edits].sort((a, b) => b[0].split("[id=").length - a[0].split("[id=").length).entries()) if (done[i].endsWith("field not found")) done[i] = await enter(path, value);
      const values = item.edits.map(([path]) => { const row = fieldRow(path); return `${path}: ${row ? `${row.textContent.trim().slice(0, 60)} [${row.querySelector("input")?.value ?? row.querySelector("[role=combobox]")?.textContent ?? "-"}]` : "row out of sight"}`; });
      const lines = all("[role=treeitem]", windowOf("-checks") ?? frame.contentDocument.createElement("div")).slice(0, 14).map(e => e.textContent.slice(0, 110));
      const after = await checks(), shown = after.filter(line => marks.some(mark => line.includes(mark))).slice(0, 4), changed = after.filter(line => !allBefore.includes(line)).slice(0, 4);
      results.push({ reopened: state.reopened?.splice(0), norm: item.norm, document: item.document, row: item.row, old: item.old, expected: item.expected, done, before, shown, changed, lines, faults: census().slice(0, 2), ...(typeof only === "number" ? { values, had: allBefore, after } : {}) });
    }
    state.at = "done";
    state.unsafe = { results };
    return state.unsafe;
  }
  const REFUSED = {
    din4108: ["elements[id=floor-ground].layers[id=xps].thicknessM", "-1", "0.06"],
    din16798: ["zones[id=zone-office].metabolicRateMet", "-1", "1.4"],
    din18599: ["heating.generationEfficiency", "-1", "0.9"],
    en1990: ["referencePeriodYears", "-1", "25"],
    en1991: ["floors[id=office-l1].area", "-1", "120"],
    en1992: ["members[id=beam-B1].span", "-1", "6.5"],
    en1993: ["members[id=member-b1].bucklingLengthY", "-1", "3"],
    en1994: ["slabs[id=slab-S1].sheeting.thicknessM", "-0.001", "0.0012"],
    en1995: ["members[id=beam-B1].actions[id=g].qLineNPerM", "-1", "7000"],
    en1996: ["walls[id=wall-north].thicknessM", "-1", "0.3"],
    en1997: ["geotechnicalCategory", "6", "3"],
    en1998: ["buildings[id=bldg-office].ct", "-1", "0.075"],
    en1999: ["sections[id=sec-i120].width", "-1", "0.08"],
    iso16757: ["variants[id=variant-50].propertyValues[prop-width].value", "-1", "260"],
    vdi3805: ["curves[id=curve-kvs].yUnit.siFactor", "-1", "2"],
  };
  const spoken = () => all("[role=alert], [data-notice-code], [data-slot=stepper-refusal]").map(e => e.textContent.trim()).filter(Boolean);
  const oneLanguage = text => !/ \/ |\bnorm\.|refused \(|\b(nicht|wurde|Wert|Eingabe)\b/.test(text);
  async function refused(names = NORMS) {
    const results = [];
    for (const name of names) {
      state.at = `refused ${name}`;
      const [path, bad, good] = REFUSED[name];
      await open(name);
      state.until = performance.now() + 120000;
      const row = await reach(path);
      if (!row) { results.push({ norm: name, skipped: `${path}: field not found` }); continue; }
      const id = row.id, held = control(id).value, before = spoken();
      faults.splice(0);
      await enter(path, bad);
      const sentence = spoken().filter(text => !before.includes(text)), kept = control(id)?.value;
      await undo();
      await quiet(20000, 4000);
      const typed = (await enter(path, good)).split("typed ")[1];
      const said = census(), now = control(id)?.value, lost = LOST.test(frame.contentDocument.body.textContent);
      const refusedIt = sentence.length > 0;
      results.push({ norm: name, field: path, bad, held, kept, sentence, now, lost, faults: said.slice(0, 2), passed: !lost && now === typed && sentence.every(oneLanguage) && (refusedIt || Number(kept) !== Number(held)) && !said.some(text => /terminal|Invariant|poll\.failed|undeclared/i.test(text)) });
    }
    state.at = "done";
    return { results };
  }
  const EXTRA = { iso16757: { example: "IFC box", tab: "Product", downloads: ["Download IFC catalogue", "Download IFC geometry", "Download STEP geometry"] } };
  const DEAD = /not responding|no longer updating|reagiert nicht/i;
  function catchFiles(give) {
    const view = frame.contentWindow, got = { blobs: [], names: [], asked: [] };
    const make = view.URL.createObjectURL.bind(view.URL);
    view.URL.createObjectURL = blob => { if (blob instanceof view.Blob) got.blobs.push(blob); return make(blob); };
    const save = e => { const anchor = e.target.closest?.("a[download]"); if (anchor) { e.preventDefault(); got.names.push(anchor.download); } };
    view.document.addEventListener("click", save, true);
    const anchor = view.HTMLAnchorElement.prototype.click;
    view.HTMLAnchorElement.prototype.click = function () { if (this.hasAttribute("download")) got.names.push(this.download); else anchor.call(this); };
    const input = view.HTMLInputElement.prototype.click;
    view.HTMLInputElement.prototype.click = function () {
      if (this.type !== "file") return input.call(this);
      got.asked.push(this.accept);
      const data = new view.DataTransfer();
      if (give.file) data.items.add(new view.File([give.file.blob], give.file.name, { type: give.file.blob.type }));
      this.files = data.files;
      setTimeout(() => this.dispatchEvent(new view.Event("change", { bubbles: true })), 100);
    };
    return got;
  }
  async function fileCommand(entry) {
    const view = frame.contentWindow, menu = frame.contentDocument.getElementById("ui.menuBar.file");
    for (const kind of ["pointerdown", "pointerup", "click"]) menu.dispatchEvent(new (kind === "click" ? view.MouseEvent : view.PointerEvent)(kind, { bubbles: true, button: 0, pointerType: "mouse" }));
    await sleep(1000);
    const item = all("[role=menuitem]").find(e => e.textContent.includes(entry));
    item?.click();
    return Boolean(item);
  }
  async function stillAlive() {
    const row = inputRows().find(e => /^\d+\.\d+$/.test(e.querySelector(":scope > * input")?.value ?? "")) ?? inputRows().find(e => e.querySelector(":scope > * input[type=text], :scope > * input:not([type])")?.value);
    const held = row?.querySelector(":scope > * input").value;
    const typed = row && (/^\d+\.\d+$/.test(held) ? String(Number((held * 1.37).toFixed(4)) || 0.5) : held + " x");
    if (row) await type(row.id, typed);
    const bad = faults.filter(f => /terminal|trap|Invariant|panicked|poll\.failed/i.test(f));
    return { alive: !DEAD.test(frame.contentDocument.body.textContent) && !bad.length, edited: row ? `${held} -> ${typed}` : "no input", bad: bad.slice(0, 2) };
  }
  async function arrived(got) {
    await quiet();
    const blob = got.blobs.splice(0).at(-1), name = got.names.splice(0).at(-1);
    const head = blob ? (await blob.slice(0, 64).text()).replace(/[^\x20-\x7e]+/g, ".") : "";
    return { file: name ?? null, type: blob?.type ?? null, size: blob?.size ?? 0, head, blob };
  }
  const rightType = (name, head) => name?.endsWith(".semio-archive") ? head.includes("SEM") : name?.endsWith(".ifc") || name?.endsWith(".stp") || name?.endsWith(".step") ? head.startsWith("ISO-10303-21") : false;
  async function files(names = NORMS) {
    const results = [], give = {};
    const record = async (norm, command, made) => {
      const { blob, ...file } = made, after = await stillAlive();
      results.push({ norm, command, ...file, ...after, passed: after.alive && (command.startsWith("Import") || (made.size > 0 && rightType(made.file, made.head))) });
    };
    for (const norm of names) {
      state.at = `files ${norm}`;
      await open(norm); faults.splice(0); delete give.file;
      const field = norm === "din4108" ? inputRows().find(row => /^\d+\.\d+$/.test(control(row.id)?.value ?? "")) : undefined;
      const original = field ? Number(control(field.id).value) : NaN;
      const edited = field ? Number((original * 1.1 + 0.01).toFixed(4)) : NaN;
      if (field) await type(field.id, String(edited));
      const exportedEdit = field && Number(control(field.id)?.value) === edited;
      let got = catchFiles(give);
      await fileCommand("Export Document");
      const made = await arrived(got);
      if (made.blob) give.file = { blob: made.blob, name: made.file };
      await record(norm, "Export Document", made);
      await open(norm); faults.splice(0);
      if (field && Number(control(field.id)?.value) === edited) await type(field.id, String(original));
      const beforeImport = field ? Number(control(field.id)?.value) : NaN;
      got = catchFiles(give);
      await fileCommand("Import Document");
      await quiet(12000, 2500);
      const restored = field ? Number(control(field.id)?.value) : NaN;
      const roundTrip = norm === "din4108" ? { original, edited, beforeImport, restored, passed: Boolean(exportedEdit && Number.isFinite(beforeImport) && beforeImport !== edited && restored === edited) } : undefined;
      const after = await stillAlive();
      results.push({ norm, command: "Import Document (own export)", accept: got.asked[0] ?? null, roundTrip, ...after, passed: after.alive && got.asked.length > 0 && (roundTrip?.passed ?? true) });
      const extra = EXTRA[norm];
      for (const label of extra?.downloads ?? []) {
        await open(norm); await pick(extra.example); await quiet();
        if (label.includes("geometry")) { all("button").find(e => e.textContent.trim() === extra.tab)?.click(); await quiet(); }
        faults.splice(0);
        got = catchFiles(give);
        all("[role=treeitem]").find(e => e.textContent.startsWith(label))?.querySelector("button")?.click();
        await record(norm, label, await arrived(got));
      }
    }
    state.at = "done";
    state.files = { results, failed: results.filter(r => !r.passed) };
    return state.files;
  }
  async function stepDownloads() {
    const give = {}, results = [], label = "Download STEP geometry";
    const prepare = async () => {
      await open("iso16757"); await pick(EXTRA.iso16757.example); await quiet();
      all("button").find(e => e.textContent.trim() === EXTRA.iso16757.tab)?.click(); await quiet();
      faults.splice(0);
      return catchFiles(give);
    };
    const press_ = () => { const button = all("[role=treeitem]").find(e => e.textContent.startsWith(label))?.querySelector("button"); button?.click(); return Boolean(button); };
    const record = async (name, passed, detail) => { const after = await stillAlive(); results.push({ name, passed: passed && after.alive, detail: `${detail} ${after.alive ? "page alive" : "page DEAD " + after.bad}` }); };
    let got = await prepare();
    for (const nth of ["first", "second"]) {
      const pressed = press_(), made = await arrived(got);
      await record(`STEP download, ${nth}`, pressed && made.size > 0 && rightType(made.file, made.head), `${made.file} ${made.size} bytes`);
    }
    got = await prepare();
    let pressed = press_(), cancel = null;
    for (let i = 0; pressed && i < 100 && !cancel && !got.blobs.length; i++) { cancel = all("button").find(e => /^(Cancel|Abbrechen)$/.test((e.getAttribute("aria-label") ?? e.textContent).trim())); if (!cancel) await sleep(50); }
    cancel?.click();
    await quiet(12000, 2500);
    if (cancel) await record("STEP download, cancelled", !got.blobs.length, `${got.blobs.length} files after cancel`);
    else results.push({ name: "STEP download, cancelled", verdict: "check", detail: pressed ? "no Cancel control appeared before the file" : "no download button" });
    got = await prepare();
    pressed = press_();
    await sleep(150);
    const early = !got.blobs.length;
    frame.contentWindow.location.hash = "#vdi3805";
    await quiet(20000, 3000);
    await record("STEP download, document left midway", pressed && all("[role=treeitem]").length > 0, early ? "left before the file arrived" : "file arrived before leaving");
    frame.contentWindow.location.hash = "#iso16757";
    await quiet(20000, 3000);
    await record("STEP download, back again", all("[role=treeitem]").length > 0, "returned");
    return { results };
  }
  window.round = {
    refused,
    stepDownloads,
    files,
    unsafe,
    quiet,
    pick,
    checks,
    open,
    reach,
    enter,
    state,
    overtaken,
    catalogue,
    zeros,
    integers,
    settle,
    start: (names = NORMS) => { state.out = []; (async () => { for (const name of names) await norm(name).catch(e => state.out.push({ norm: name, error: String(e) })); await load().catch(e => (state.load = { error: String(e) })); await fault().catch(e => (state.fault = { error: String(e) })); state.at = "done"; })(); return "started"; },
    status: () => `${state.at} (${state.out.length} records)`,
    load, fault,
    report: (from = 0) => [
      ...state.out.slice(from).map(r => r.error ? `${r.norm} ERROR ${r.error}` : r.drawn !== undefined ? `${r.norm} drawn ${r.drawn ?? "none picked"} -> ${r.section ?? ""} ${[...(r.notices ?? []), ...(r.faults ?? [])].join(" | ")}` : r.kind ? `${r.norm} ${r.kind} ${r.entity}${r.chosen ? "" : " NOT SELECTABLE"} -> ${r.section} doc ${r.document.before}>${r.document.end}${r.document.complete ? "" : " INCOMPLETE"} ${[...r.notices, ...r.faults].join(" | ")}` : `${r.norm} document ${r.document.before}>${r.document.end}${r.document.complete ? "" : " INCOMPLETE"} (14:35 ${BEFORE.document[r.norm] ?? "complete"}) ${[...r.notices, ...r.faults].join(" | ")}`),
      `14:35 dies: ${BEFORE.dies.join(", ")}; not drawn: ${BEFORE.notDrawn.join(", ")}; no section: ${BEFORE.noSection.join(", ")}`,
      `load ${JSON.stringify(state.load)}`,
      `fault ${JSON.stringify(state.fault)}`,
    ].join("\n"),
  };
  return "round ready";
})()
