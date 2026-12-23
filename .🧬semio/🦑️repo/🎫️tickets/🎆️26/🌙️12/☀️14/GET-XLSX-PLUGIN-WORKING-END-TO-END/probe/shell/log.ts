/** 🪵️ Installs the event log of the shell probes in the page: every pointer, touch, mouse, key and focus event with its target and whether it was prevented, the mode of the active cell and every menu that comes or goes. */
export async function log(j: any): Promise<() => Promise<string>> {
  await j.page.evaluate(() => {
    const w = window as any;
    if (w.__log) return void (w.__log.length = 0);
    const seen: string[] = (w.__log = []);
    const start = performance.now();
    const name = (node: EventTarget | null) => { const e = node as Element | null; if (!e?.tagName) return String((node as any)?.nodeName ?? node); const cell = e.closest('[role="gridcell"]'); return `${e.tagName.toLowerCase()}${e.id ? `#${e.id.slice(-40)}` : ""}[${(e.getAttribute("role") ?? e.getAttribute("data-slot") ?? "").slice(0, 30)}]${cell ? `@r${cell.closest("[data-table-row-index]")?.getAttribute("data-table-row-index")}c${cell.getAttribute("data-table-column-index")}` : ""}`; };
    const put = (text: string) => { if (seen.length < 400) seen.push(`${Math.round(performance.now() - start)} ${text}`); };
    w.__put = put;
    for (const type of ["pointerdown", "pointerup", "pointercancel", "touchstart", "touchend", "touchcancel", "mousedown", "mouseup", "click", "dblclick", "contextmenu", "focusin", "focusout", "keydown", "blur"])
      window.addEventListener(type, (event) => { put(`${type} ${name(event.target)}${type === "focusout" || type === "focusin" ? ` <> ${name((event as FocusEvent).relatedTarget)}` : ""}${type === "keydown" ? ` ${(event as KeyboardEvent).key}` : ""}`); setTimeout(() => event.defaultPrevented && put(`  ${type} was prevented`), 0); }, { capture: true });
    new MutationObserver((records) => {
      for (const record of records) {
        if (record.type === "attributes" && record.attributeName === "data-cell-mode") put(`mode ${record.oldValue} -> ${(record.target as Element).getAttribute("data-cell-mode")} ${name(record.target)}`);
        for (const [word, nodes] of [["added", record.addedNodes], ["removed", record.removedNodes]] as const)
          for (const node of nodes) if (node instanceof Element && (node.matches('[role="menu"], [role="dialog"]') || node.querySelector('[role="menu"], [role="dialog"]'))) put(`${word} menu or dialog`);
      }
    }).observe(document.body, { subtree: true, childList: true, attributes: true, attributeOldValue: true, attributeFilter: ["data-cell-mode"] });
  });
  return () => j.page.evaluate(() => (window as any).__log.splice(0).join("\n"));
}
