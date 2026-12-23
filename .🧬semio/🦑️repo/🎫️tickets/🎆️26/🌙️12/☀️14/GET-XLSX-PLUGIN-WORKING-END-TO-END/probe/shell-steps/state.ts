/** 🪟️ Which window is in front, its tabs, and the controls that are small or unreachable. */
export default async (j: any, { width }: any) => {
  await j.shot("state");
  return j.page.evaluate((width: number) => {
    const label = (e: Element) => (e.getAttribute("aria-label") || e.textContent?.trim() || e.getAttribute("title") || e.id || e.tagName).slice(0, 34);
    const controls = [...document.querySelectorAll('button, input, select, textarea, summary, a[href], [role="button"], [role="tab"], [role="combobox"], [role="menuitem"], [role="slider"]')].filter((e) => { const b = e.getBoundingClientRect(); return b.width > 0 && b.height > 0 && getComputedStyle(e).visibility !== "hidden"; });
    const after = (e: Element) => { const a = getComputedStyle(e, "::after"); return a.content !== "none" && a.position === "absolute" ? Math.min(parseFloat(a.width) || 0, parseFloat(a.height) || 0) : 0; };
    const small = controls.filter((e) => { const b = e.getBoundingClientRect(); return Math.max(Math.min(b.width, b.height), after(e)) < 43.5; });
    const scrollX = (e: Element) => { for (let p = e.parentElement; p; p = p.parentElement) if (/(auto|scroll)/u.test(getComputedStyle(p).overflowX) && p.scrollWidth > p.clientWidth + 1) return p; return null; };
    const cut = controls.filter((e) => { const b = e.getBoundingClientRect(); return (b.right > innerWidth + 1 || b.left < -1) && !scrollX(e); });
    const clipped = controls.filter((e) => { const b = e.getBoundingClientRect(); for (let p = e.parentElement; p; p = p.parentElement) { const s = getComputedStyle(p), q = p.getBoundingClientRect(); if (/(hidden|clip)/u.test(s.overflowX) && (b.right > q.right + 2 || b.left < q.left - 2)) return true; if (/(auto|scroll)/u.test(s.overflowX)) return false; } return false; });
    const box = (e: Element) => { const b = e.getBoundingClientRect(); return `${label(e)} ${Math.round(b.width)}x${Math.round(b.height)}@${Math.round(b.x)},${Math.round(b.y)}`; };
    const tabs = [...document.querySelectorAll('[id^="mode-dock-tab-"], [data-slot="mode-dock-tab"]')].map((e) => `${e.id.slice(-50)}|${label(e)}|active=${e.getAttribute("data-active") ?? e.getAttribute("aria-selected")}`);
    const grid = document.querySelector('[role="grid"]')?.getBoundingClientRect();
    return `width ${innerWidth}/${width} page ${document.documentElement.scrollWidth}; grid ${grid ? `${Math.round(grid.width)}x${Math.round(grid.height)}@${Math.round(grid.x)},${Math.round(grid.y)}` : "none"}\ntabs ${[...new Set(tabs)].join("\n     ")}\ncontrols ${controls.length}\nsmall ${small.length}: ${small.map(box).join("; ")}\ncut off ${cut.length}: ${cut.map(box).join("; ")}\nclipped ${clipped.length}: ${clipped.map(box).join("; ")}`;
  }, width);
};
