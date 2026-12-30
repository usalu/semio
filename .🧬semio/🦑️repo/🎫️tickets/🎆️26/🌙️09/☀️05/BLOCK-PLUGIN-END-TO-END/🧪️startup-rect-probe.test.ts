import { expect, test } from "bun:test";
import { installStartupRectProbe } from "./🧪️startup-rect-probe.ts";

test("rectangle counts are separated by phase, bounded and removable", () => {
  const original = globalThis.Element;
  class ElementDouble { getBoundingClientRect() { return { width: 7 }; } }
  Object.defineProperty(globalThis, "Element", { configurable: true, value: ElementDouble });
  try {
    installStartupRectProbe();
    const probe = (globalThis as any).__semioStartupRectProbe;
    const element = new ElementDouble();
    expect(element.getBoundingClientRect()).toEqual({ width: 7 });
    probe.phase("hover");
    element.getBoundingClientRect(); element.getBoundingClientRect();
    probe.phase("focus");
    element.getBoundingClientRect();
    const report = probe.stop();
    expect(report.mount.total).toBe(1);
    expect(report.hover.total).toBe(2);
    expect(report.focus.total).toBe(1);
    expect(report.hover.stacks.reduce((sum: number, entry: any) => sum + entry.count, 0) + report.hover.overflow).toBe(2);
    element.getBoundingClientRect();
    expect(probe.snapshot().focus.total).toBe(1);
    expect(ElementDouble.prototype.getBoundingClientRect).toBe(probe.original);
  } finally { Object.defineProperty(globalThis, "Element", { configurable: true, value: original }); }
});

test("unbounded caller diversity increments overflow without losing totals", () => {
  const original = globalThis.Element;
  class ElementDouble { getBoundingClientRect() { return {}; } }
  Object.defineProperty(globalThis, "Element", { configurable: true, value: ElementDouble });
  try {
    installStartupRectProbe();
    const probe = (globalThis as any).__semioStartupRectProbe;
    const element = new ElementDouble();
    for (let index = 0; index < 130; index++) new Function("element", `element.getBoundingClientRect();\n//# sourceURL=rect-${index}.js`)(element);
    const report = probe.stop().mount;
    expect(report.total).toBe(130);
    expect(report.stacks.length).toBe(128);
    expect(report.overflow).toBe(2);
  } finally { Object.defineProperty(globalThis, "Element", { configurable: true, value: original }); }
});
