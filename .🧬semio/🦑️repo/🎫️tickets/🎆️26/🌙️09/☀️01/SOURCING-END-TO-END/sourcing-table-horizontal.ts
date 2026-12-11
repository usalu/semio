/** 📜️ Checks and resets the table's actual innermost horizontal scroll host. */
export function probeTableHorizontalScroll(row: Element) {
 const host = row.closest<HTMLElement>('[data-slot="scroll-area"]');
 if (!host) throw new Error("Table row has no scroll host");
 const clientWidth = host.clientWidth, scrollWidth = host.scrollWidth, max = Math.max(0, scrollWidth - clientWidth);
 const overflowX = getComputedStyle(host).overflowX;
 let reached = 0;
 try {
  if (max > 1) {
   if (overflowX !== "auto" && overflowX !== "scroll") throw new Error(`Table overflow is not scrollable: ${overflowX}`);
   host.scrollLeft = max;
   reached = host.scrollLeft;
   if (reached < max - 1) throw new Error(`Table scroll stopped at ${reached} of ${max}`);
  }
 } finally { host.scrollLeft = 0; }
 if (Math.abs(host.scrollLeft) > 1) throw new Error("Table scroll did not reset");
 return {clientWidth, scrollWidth, overflowX, max, reached, reset:host.scrollLeft};
}
