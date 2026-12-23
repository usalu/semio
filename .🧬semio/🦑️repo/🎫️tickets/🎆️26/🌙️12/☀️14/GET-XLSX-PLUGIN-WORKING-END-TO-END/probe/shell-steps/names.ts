/** 🔊️ What a screen reader is given: controls without a name, wrong roles, duplicate ids, the grid's structure, the landmarks, and the order Tab visits. */
export default async (j: any) => {
  const page = await j.page.evaluate(() => {
    const shown = (e: Element) => { const b = e.getBoundingClientRect(); return b.width > 0 && b.height > 0 && getComputedStyle(e).visibility !== "hidden" && !e.closest("[aria-hidden=true]"); };
    const name = (e: Element) => (e.getAttribute("aria-label") || (e.getAttribute("aria-labelledby") ?? "").split(" ").map((id) => document.getElementById(id)?.textContent ?? "").join(" ").trim() || (e as HTMLInputElement).labels?.[0]?.textContent?.trim() || (e.tagName === "INPUT" ? "" : e.textContent?.trim()) || e.getAttribute("title") || "").trim();
    const controls = [...document.querySelectorAll("button, input, select, textarea, summary, a[href], [role=button], [role=tab], [role=combobox], [role=dialog], [role=grid], [role=tree], [role=menu], [role=region], [role=slider], [role=switch]")].filter(shown);
    const ids = [...document.querySelectorAll("[id]")].map((e) => e.id), twice = [...new Set(ids.filter((id, i) => ids.indexOf(id) !== i))];
    const grid = document.querySelector("[role=grid]")!;
    const badChildren = [...grid.querySelectorAll("[role=row]")].flatMap((row) => [...row.children].filter((c) => !["gridcell", "rowheader", "columnheader"].includes(c.getAttribute("role") ?? "") && c.getAttribute("aria-hidden") !== "true").map((c) => c.outerHTML.slice(0, 80)));
    const refs = [...document.querySelectorAll("[aria-controls], [aria-describedby], [aria-labelledby]")].flatMap((e) => ["aria-controls", "aria-describedby", "aria-labelledby"].flatMap((a) => (e.getAttribute(a) ?? "").split(" ").filter((id) => id && !document.getElementById(id)).map((id) => `${a}=${id.slice(-40)} on ${name(e).slice(0, 20)}`)));
    return [
      `controls ${controls.length}, without a name: ${controls.filter((e) => !name(e)).map((e) => e.outerHTML.slice(0, 160)).join("\n   ") || "none"}`,
      `ids used twice: ${twice.slice(0, 10).join(", ") || "none"}`, `references to nothing: ${[...new Set(refs)].slice(0, 12).join("; ") || "none"}`,
      `grid "${name(grid)}" rows ${grid.getAttribute("aria-rowcount")} columns ${grid.getAttribute("aria-colcount")} readonly ${grid.getAttribute("aria-readonly")} multiselect ${grid.getAttribute("aria-multiselectable")} activedescendant ${grid.getAttribute("aria-activedescendant")}; wrong row children ${badChildren.length} ${badChildren.slice(0, 2).join(" ")}`,
      `landmarks ${[...document.querySelectorAll("main, nav, header, footer, aside, [role=main], [role=navigation], [role=banner], [role=contentinfo], [role=region], [role=complementary]")].filter(shown).map((e) => `${e.getAttribute("role") ?? e.tagName.toLowerCase()} "${name(e).slice(0, 24)}"`).join(", ")}`,
      `headings ${[...document.querySelectorAll("h1, h2, h3, [role=heading]")].filter(shown).map((e) => `${e.tagName}:${name(e).slice(0, 20)}`).join(", ") || "none"}; lang ${document.documentElement.lang}; title ${document.title}`,
    ].join("\n");
  });
  await j.page.evaluate(() => (document.activeElement as HTMLElement)?.blur());
  const order: string[] = [];
  for (let step = 0; step < 45; step += 1) {
    await j.page.keyboard.press("Tab");
    order.push(await j.page.evaluate(() => { const e = document.activeElement as HTMLElement; const b = e.getBoundingClientRect(); const s = getComputedStyle(e); return `${(e.getAttribute("aria-label") ?? e.textContent ?? "").trim().slice(0, 22) || e.tagName}@${Math.round(b.x)},${Math.round(b.y)}${s.outlineStyle === "none" && s.boxShadow === "none" ? " no-ring?" : ""}`; }));
  }
  return `${page}\ntab order: ${order.join(" > ")}`;
};
