/** 📐️ Captures resize observer activity and its nearest Draw journey phase. */
export async function collectDrawResizeDiagnosticsV1(page) {
  await page.addInitScript(() => {
    const Native = window.ResizeObserver;
    const history = [];
    globalThis.__drawResizeFaults = [];
    let phase = "boot";
    const mark = event => {
      const node = event.target?.closest?.("[id], [data-slot]");
      phase = [event.type, event.key, node?.id, node?.getAttribute("data-slot")].filter(Boolean).join(" ");
    };
    for (const kind of ["click", "change", "keydown"]) addEventListener(kind, mark, true);
    window.ResizeObserver = new Proxy(Native, {
      construct(target, [callback]) {
        const owner = String(new Error().stack).split("\n").slice(1, 7);
        return new target((entries, observer) => {
          history.push({ at: performance.now(), phase, owner, boxes: entries.map(({ target, contentRect }) => ({
            tag: target.localName, id: target.id, key: target.getAttribute("data-ui-node-key"),
            slot: target.getAttribute("data-slot"), className: target.getAttribute("class")?.slice(0, 100),
            parent: target.parentElement?.id, width: contentRect.width, height: contentRect.height,
          })) });
          if (history.length > 18) history.shift();
          callback(entries, observer);
        });
      },
    });
    addEventListener("error", event => {
      if (/ResizeObserver/.test(event.message)) globalThis.__drawResizeFaults.push({ at: performance.now(), phase, history: history.slice() });
    });
  });
}
