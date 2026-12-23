/** 🫥️ Which controls of the grid lie under other chrome: each control's centre asked for the element drawn on top. */
export default async (j: any) => j.page.evaluate(() => {
  const name = (e: Element | null) => (e ? `${e.tagName.toLowerCase()}[${e.closest("[data-slot]")?.getAttribute("data-slot") ?? ""}] ${(e.getAttribute("aria-label") ?? e.textContent ?? "").trim().slice(0, 24)}` : "none");
  const lines: string[] = [];
  for (const e of document.querySelectorAll('[data-table-name-box], [data-table-formula-bar], [data-table-formula-bar] input, [data-table-tools], [data-table-tools] summary, [data-table-tools] button, [data-slot="table-selection"], [data-slot="window-pane-chrome-toggle"], [data-slot="window-engagement-quick-actions"], [role=grid]')) {
    const b = e.getBoundingClientRect(); if (!b.width) continue;
    const top = document.elementFromPoint(b.x + b.width / 2, b.y + b.height / 2);
    lines.push(`${e.contains(top) || top?.contains(e) ? "free   " : "COVERED"} ${name(e)} ${Math.round(b.width)}x${Math.round(b.height)}@${Math.round(b.x)},${Math.round(b.y)}${e.contains(top) || top?.contains(e) ? "" : ` by ${name(top)}`}`);
  }
  const body = document.querySelector('[data-slot="window-body"]')!;
  lines.push([...body.children].map((e) => `${e.getAttribute("data-slot") ?? e.className.toString().slice(0, 60)} ${JSON.stringify(e.getBoundingClientRect().toJSON()).slice(0, 80)} pad ${getComputedStyle(e).paddingTop}`).join("\n"), (document.querySelector('[data-slot="window"]') as HTMLElement).getAttribute("style") ?? "");
  return lines.join("\n");
});
