() => {
  (
() => {
  window.__ctx = [];
  window.__dl = [];
  window.__fileReq = [];
  const blobs = new Map();
  const create = URL.createObjectURL.bind(URL);
  URL.createObjectURL = (obj) => { const u = create(obj); blobs.set(u, obj); return u; };
  window.__blobs = blobs;
  HTMLAnchorElement.prototype.click = function () {
    if (this.download) {
      const blob = blobs.get(this.href);
      const entry = { name: this.download, size: blob ? blob.size : -1, type: blob ? blob.type : "", href: this.href.slice(0, 40), at: Date.now() };
      window.__dl.push(entry);
      if (blob) blob.arrayBuffer().then((b) => { entry.bytes = new Uint8Array(b); entry.head = new TextDecoder().decode(entry.bytes.slice(0, 80)); });
    }
  };
  const nativeClick = HTMLInputElement.prototype.click;
  HTMLInputElement.prototype.click = function () {
    if (this.type === "file") {
      this.id = "__file-input"; this.style.display = "none";
      window.__fileReq.push({ accept: this.accept, multiple: this.multiple, at: Date.now() });
      document.body.appendChild(this);
      return;
    }
    return nativeClick.call(this);
  };
  window.__keys = [];
  window.addEventListener('keydown', (e) => window.__keys.push([e.key, e.code, e.metaKey, e.shiftKey, (e.target && e.target.tagName) || '', e.defaultPrevented, Date.now() % 100000]), true);
  window.__h = {
    wait: (ms) => new Promise((r) => setTimeout(r, ms)),
    text: () => document.body.innerText,
    nm(e) {
      const a = e.getAttribute("aria-label"); if (a && a.trim()) return a.trim();
      const first = e.innerText.trim().split("\n")[0].trim();
      const leaf = [...e.querySelectorAll("*")].find((x) => !x.children.length && x.textContent.trim());
      const l = leaf ? leaf.textContent.trim() : "";
      return l && l.length < first.length && first.startsWith(l) ? l : first;
    },
    find(label, scope) {
      const root = scope || document;
      const norm = (s) => String(s || "").trim();
      return [...root.querySelectorAll("button,[role=tab],[role=menuitem],[role=option],[role=button]")].find((b) => norm(b.getAttribute("aria-label")) === label || norm(b.innerText) === label || this.nm(b) === label);
    },
    async click(label, scope) {
      if (!scope) await this.reveal(label).catch(() => {});
      const pane = document.querySelector("[data-slot=window-action-pane]");
      const b = (!scope && pane && this.find(label, pane)) || this.find(label, scope);
      if (!b) throw new Error("no button: " + label + " in " + document.body.innerText.slice(0, 300).replace(/\n/g, "|"));
      b.click();
      return label;
    },
    steps() {
      const m = document.body.innerText.match(/(\d+)\/(\d+) Steps · ([\d.]+(?:e-?\d+)?) m³/);
      if (m) return { k: +m[1], n: +m[2], vol: +m[3] };
      const f = document.body.innerText.match(/(\d+)\/(\d+) Steps · (Preview failed[^\n]{0,80})/);
      return f ? { k: +f[1], n: +f[2], vol: null, preview: f[3] } : null;
    },
    async until(fn, ms = 20000, what = "condition") {
      const t0 = Date.now(), end = t0 + ms;
      while (Date.now() < end) { let v; try { v = fn(); } catch { v = null; } if (v) { this.ms = Date.now() - t0; if (typeof v === "object") v.ms = this.ms; return v; } await this.wait(250); }
      throw new Error("timeout waiting for " + what + " :: " + document.body.innerText.slice(0, 600).replace(/\n/g, "|"));
    },
  };

  Object.assign(window.__h, {
    ok(cond, msg) { if (!cond) throw new Error("ASSERT " + msg); return msg; },
    json: (v) => JSON.stringify(v),
    frames: () => [...document.querySelectorAll("[data-slot=panel-tab-frame]")],
    groupTabs() { return [...document.querySelectorAll('[role=tablist][aria-label$=" groups"] [role=tab], [role=tablist][aria-label^="Gruppen von"] [role=tab]')]; },
    tabBtn(name) { return document.querySelector('button[aria-label="' + name + '"][data-slot=panel-tab-button]'); },
    paneOpen: () => !!document.querySelector("[data-slot=window-action-pane] [data-slot=tree-label]"),
    async surfaces() {
      if (!this.paneOpen()) { const t = [...document.querySelectorAll("[data-slot=window-pane-chrome-toggle]")].find((b) => b.innerText.trim() === "Actions"); if (!t) throw new Error("ASSERT no Actions toggle"); if (!t.getAttribute("aria-controls")) throw new Error("ASSERT Actions toggle lacks aria-controls"); t.click(); const live = () => document.getElementById(t.id); await this.until(() => live() && live().getAttribute("aria-expanded") === "true", 20000, "actions toggle expanded"); await this.until(() => this.paneOpen(), 20000, "actions pane"); }
      const c = () => this.tabBtn("Command"); if (c().getAttribute("aria-pressed") !== "true") { c().click(); await this.until(() => c().getAttribute("aria-pressed") === "true" && this.groupTabs().length, 20000, "command panel"); }
    },
    async missing(list) { const m = []; for (const a of list) { try { await this.reveal(a); } catch { m.push(a); } } return m; },
    async actionSet() {
      await this.surfaces();
      const pick = (root) => [...root.querySelectorAll("[data-slot=tree-item-row]")].filter((r) => /^(action\.|command[.-])/.test(r.id)).map((r) => this.nm(r.querySelector("[data-slot=tree-label]")));
      const set = pick(document.querySelector("[data-slot=window-action-pane]"));
      for (const g of this.groupTabs()) { if (!/^(Document|Transfer|Dokument|Übertragung)$/.test(g.getAttribute("aria-label"))) continue; g.click(); await this.wait(900); set.push(...pick(document)); }
      return [...new Set(set)];
    },
    async openWith(entry = "View with…") {
      await this.reveal(entry); this.find(entry).click(); await this.wait(1500);
      const rows = () => [...document.querySelectorAll("[data-slot=tree-section-row]")].filter((r) => /OPEN WITH/.test(r.innerText));
      await this.until(() => rows().length === 2, 15000, "open-with sections");
      for (const r of rows()) { if (r.getAttribute("aria-expanded") !== "true") { r.click(); await this.wait(900); } }
      const o = {}; for (const r of rows()) o[r.innerText.trim()] = [...r.closest("[data-slot=tree-section-wrapper]").querySelectorAll("[data-slot=tree-label]")].map((e) => this.nm(e)).filter((t) => t !== r.innerText.trim());
      return o;
    },
    async actions() { await this.surfaces(); },
    has(label) { return !!this.find(label) || this.formOpen(label); },
    async reveal(label) {
      if (this.has(label)) return;
      if (/^(Undo|Redo|Commit Checkpoint|Create Alternative|Checkout Checkpoint)$/.test(label)) { const h = this.tabBtn("History"); if (h.getAttribute("aria-pressed") !== "true") h.click(); await this.until(() => this.has(label), 8000, label).catch(() => {}); if (this.has(label)) return; }
      await this.surfaces();
      if (this.has(label)) return;
      const back = () => document.getElementById("command.category.list");
      if (back()) { back().click(); await this.until(() => !back() && this.groupTabs().length, 8000, "command list").catch(() => {}); if (this.has(label)) return; }
      for (const g of this.groupTabs()) { g.click(); await this.until(() => this.has(label), 3000, label).catch(() => {}); if (this.has(label)) return; }
      { const hb = this.tabBtn("History"); if (hb && hb.getAttribute("aria-pressed") !== "true") { hb.click(); await this.until(() => this.has(label), 8000, label).catch(() => {}); if (this.has(label)) return; } }
      throw new Error("ASSERT no action: " + label + " groups=" + this.groupTabs().map((g) => g.getAttribute("aria-label") + ":" + g.getAttribute("aria-selected")).join(",") + " lists=" + [...document.querySelectorAll("[role=tablist]")].map((l) => l.getAttribute("aria-label")).join(",") + " cmd=" + (this.tabBtn("Command") && this.tabBtn("Command").getAttribute("aria-pressed")) + " btns=" + [...document.querySelectorAll("button")].map((b) => b.innerText.trim().split("\n")[0]).slice(0, 60).join("|"));
    },
    async panel(name) { const b = () => this.tabBtn(name); if (b().getAttribute("aria-pressed") !== "true") { b().click(); await this.until(() => b().getAttribute("aria-pressed") === "true", 10000, name + " panel"); } await this.wait(1200); },
    formRow(label) { const head = label.replace("…", "").trim().toUpperCase(); return [...document.querySelectorAll("[data-slot=tree-section-row]")].find((r) => r.innerText.trim().split("\n")[0].trim() === head && [...r.querySelectorAll("button")].some((x) => x.innerText.trim() === "Execute")); },
    formOpen(label) { return !!this.formRow(label); },
    async form(label) { await this.actions(); this.lastForm = label; if (this.formOpen(label)) return; await this.reveal(label); if (!this.formOpen(label)) this.find(label).click(); await this.until(() => this.formOpen(label), 8000, "form " + label); await this.wait(300); },
    formScope() { const r = this.lastForm && this.formRow(this.lastForm); return (r && r.closest("[data-slot=tree-section-wrapper]")) || document; },
    async pick(option) {
      const boxes = [...this.formScope().querySelectorAll("[role=combobox]")].filter((b) => b.getAttribute("aria-label") !== "Example");
      const box = boxes[boxes.length - 1];
      if (!box) throw new Error("ASSERT no form combobox");
      box.click();
      const opt = await this.until(() => this.find(option), 8000, "option " + option);
      opt.click();
      await this.wait(500);
    },
    async exec() { const r = this.lastForm && this.formRow(this.lastForm); const b = r ? [...r.querySelectorAll("button")].find((x) => x.innerText.trim() === "Execute") : this.find("Execute"); if (!b) throw new Error("ASSERT no Execute for " + this.lastForm); b.click(); await this.wait(800); },
    setInput(el, value) {
      const setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value").set;
      el.focus(); setter.call(el, String(value));
      el.dispatchEvent(new Event("input", { bubbles: true })); el.dispatchEvent(new Event("change", { bubbles: true }));
      el.dispatchEvent(new KeyboardEvent("keydown", { key: "Enter", bubbles: true })); el.blur();
    },
    treeLabels() { return [...document.querySelectorAll("[data-slot=tree-label]")].filter((e) => { const r = e.closest("[data-slot=tree-item-row][id],[data-slot=tree-section-row][id],[data-slot=tree-property-item][id]"); return !(r && /^(action\.|command[.-]|panel:framework\.panel\.history)/.test(r.id)); }); },
    labels() { return this.treeLabels().map((e) => this.nm(e)); },
    scroller() { const l = this.treeLabels()[0]; for (let e = l && l.parentElement; e; e = e.parentElement) if (e.scrollHeight > e.clientHeight + 4 && /auto|scroll/.test(getComputedStyle(e).overflowY)) return e; return null; },
    async allLabels() { const s = this.scroller(), seen = []; if (!s) return this.labels(); s.scrollTop = 0; await this.wait(300); for (let i = 0; i < 60; i++) { for (const l of this.labels()) if (!seen.includes(l)) seen.push(l); if (s.scrollTop + s.clientHeight >= s.scrollHeight - 2) break; s.scrollTop += Math.max(40, s.clientHeight * 0.6); await this.wait(250); } return seen; },
    async seek(label) { let e = this.find(label); if (e) return e; const s = this.scroller(); if (!s) return null; s.scrollTop = 0; await this.wait(300); for (let i = 0; i < 60; i++) { e = this.find(label); if (e) return e; if (s.scrollTop + s.clientHeight >= s.scrollHeight - 2) break; s.scrollTop += Math.max(40, s.clientHeight * 0.6); await this.wait(250); } return null; },
    async stepsNow(pred, ms = 30000, what = "steps") { return this.until(() => { const s = this.steps(); return s && pred(s) ? s : null; }, ms, what); },
    row(label) { return this.find(label).closest("[data-slot=tree-row-content]"); },
    notices: () => [...document.querySelectorAll("[role=status],[role=alert],[data-slot=toast],[data-sonner-toast],[data-slot=notice]")].map((e) => e.innerText.trim()).filter(Boolean),
    async ctxmenu(el, item) {
      const r = el.getBoundingClientRect();
      el.dispatchEvent(new MouseEvent("contextmenu", { bubbles: true, cancelable: true, clientX: r.x + 10, clientY: r.y + 5, button: 2 }));
      const mi = await this.until(() => [...document.querySelectorAll("[role=menuitem]")].find((e) => e.innerText.trim().includes(item)), 8000, "menu " + item);
      mi.click(); await this.wait(600);
    },
    ready: () => document.querySelectorAll("canvas").length >= 1 && !/Loading document/.test(document.body.innerText) && !!document.querySelector("[role=combobox]"),
  });

  Object.assign(window.__h, {
    rowStart(prefix) { return this.treeLabels().find((e) => this.nm(e).startsWith(prefix)); },
    rowLabels() { return this.treeLabels().map((e) => this.nm(e).replace(/ pending$/, "")); },
    async stepsRows(names, ms = 120000) { return this.until(() => { const l = this.rowLabels(); return names.every((n) => l.includes(n)) && !l.includes("__none__") ? l : null; }, ms, "rows " + names.join(",")); },
    ptr(el) { el.scrollIntoView({ block: "center" }); const r = el.getBoundingClientRect(); return JSON.stringify([r.x + Math.min(40, r.width / 2), r.y + r.height / 2]); },
  });
}
  )();
  window.__utl = [];
  const t0 = Date.now();
  let last = null;
  setInterval(() => {
    try {
      const h = document.querySelector('.semio-world-3d-host');
      const s = h && h.dataset.selectionJson ? JSON.parse(h.dataset.selectionJson) : null;
      const cur = s ? s.activeUtility + '|' + s.engagementSessionActive : 'nohost';
      if (cur !== last) { window.__utl.push([Date.now() - t0, cur, document.activeElement ? (document.activeElement.id || document.activeElement.tagName) : '']); last = cur; }
    } catch (e) {}
  }, 50);

  window.__tdc = [];
  const od = TextDecoder.prototype.decode;
  TextDecoder.prototype.decode = function (...a) {
    const r = od.apply(this, a);
    try { if (typeof r === 'string' && r.length < 400000 && /etActiveUtility|set-active-utility/.test(r)) { const i = r.search(/etActiveUtility|set-active-utility/); window.__tdc.push([Date.now() - t0, r.slice(Math.max(0, i - 160), i + 200)]); } } catch (x) {}
    return r;
  };
  const oj = JSON.parse;
  JSON.parse = function (t, ...a) {
    try { if (typeof t === 'string' && t.length < 400000 && /etActiveUtility/.test(t)) { const i = t.search(/etActiveUtility/); window.__tdc.push([Date.now() - t0, 'J:' + t.slice(Math.max(0, i - 160), i + 200)]); } } catch (x) {}
    return oj.call(this, t, ...a);
  };

  window.__notice = [];
  new MutationObserver((ms) => { for (const m of ms) for (const n of m.addedNodes) { const t = n.textContent || ''; if (/not applied because its window changed|nicht angewendet, weil sich das Fenster/.test(t)) window.__notice.push([Date.now() - t0, t.slice(0, 160)]); } }).observe(document, { childList: true, subtree: true });
  window.__wmsg = [];
  const NW = window.Worker;
  if (NW) window.Worker = class extends NW {
    constructor(...a) {
      super(...a);
      this.addEventListener('message', (e) => {
        try {
          const d = e.data;
          const txt = typeof d === 'string' ? d : (d && typeof d === 'object' && !(d instanceof ArrayBuffer) ? JSON.stringify(d) : '');
          if (txt && txt.includes('etActiveUtility')) window.__wmsg.push([Date.now() - t0, txt.slice(0, 400)]);
        } catch (x) {}
      });
    }
  };
}
