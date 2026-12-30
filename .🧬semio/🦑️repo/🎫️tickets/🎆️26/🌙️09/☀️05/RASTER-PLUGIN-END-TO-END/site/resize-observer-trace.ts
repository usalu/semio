/** 🔬️ Installs a bounded observer trace before application code loads. */
export function installResizeObserverTrace(): void {
  const Native = window.ResizeObserver;
  const entries: unknown[] = [];
  const push = (entry: unknown) => { entries.push(entry); if (entries.length > 100) entries.shift(); };
  const describe = (element: Element) => ({ tag: element.tagName, id: element.id, slot: element.getAttribute("data-slot"), class: element.getAttribute("class")?.slice(0, 160) });
  let serial = 0;
  class TracedObserver extends Native {
    constructor(callback: ResizeObserverCallback) {
      const id = ++serial;
      const stack = new Error().stack?.split("\n").slice(0, 4).join("\n");
      super((observed, observer) => {
        const targets = observed.map(({ target, contentRect }) => ({
          target,
          dimensions: { ...describe(target), width: contentRect.width, height: contentRect.height },
          before: target.getAttribute("style"),
        }));
        try {
          callback(observed, observer);
        } finally {
          push({ kind: "callback", id, stack, targets: targets.map(({ target, dimensions, before }) => {
            const after = target.getAttribute("style");
            return before === after ? dimensions : { ...dimensions, styleBefore: before?.slice(0, 360), styleAfter: after?.slice(0, 360) };
          }) });
        }
      });
      this.traceId = id;
      push({ kind: "create", id, stack });
    }
    private readonly traceId: number;
    override observe(target: Element, options?: ResizeObserverOptions): void {
      push({ kind: "observe", id: this.traceId, target: describe(target) });
      super.observe(target, options);
    }
    override unobserve(target: Element): void {
      push({ kind: "unobserve", id: this.traceId, target: describe(target) });
      super.unobserve(target);
    }
    override disconnect(): void { push({ kind: "disconnect", id: this.traceId }); super.disconnect(); }
  }
  window.ResizeObserver = TracedObserver;
  Object.defineProperty(window, "__resizeObserverTrace", { value: entries });
  window.addEventListener("error", event => {
    if (/ResizeObserver loop/i.test(event.message)) console.warn("[RESIZE-OBSERVER-TRACE]", JSON.stringify(entries.slice(-25)));
  });
}
