/** 🎯 Fitting the value columns of a freshly mounted tree forces one layout, not one per row, and leaves columns without controls untouched. */
import { render } from "@testing-library/react";
import * as React from "react";
import { describe, expect, it } from "vitest";
import { TREE_VALUE_CAPTIONS_ATTRIBUTE, useTreeValueControlsFit } from "./🟦️.ts";

const trace: string[] = [];

const Column: React.FC<{ readonly buttons: number }> = ({ buttons }) => {
  const ref = React.useRef<HTMLDivElement>(null);
  useTreeValueControlsFit(ref);
  return (
    <div ref={ref} data-testid="column">
      {Array.from({ length: buttons }, (_, index) => <span key={index} data-slot="button-group-item" />)}
    </div>
  );
};

describe("tree value controls fit", () => {
  it("writes every caption state before it reads any width", async () => {
    const widths = Object.getOwnPropertyDescriptor(HTMLElement.prototype, "offsetWidth")!;
    Object.defineProperty(HTMLElement.prototype, "offsetWidth", { configurable: true, get() { trace.push("read"); return 40; } });
    const setAttribute = Element.prototype.setAttribute;
    Element.prototype.setAttribute = function (this: Element, name: string, value: string) { if (name === TREE_VALUE_CAPTIONS_ATTRIBUTE) trace.push(`write:${value}`); return setAttribute.call(this, name, value); };
    try {
      const view = render(<>{Array.from({ length: 12 }, (_, index) => <Column key={index} buttons={index < 10 ? 2 : 0} />)}</>);
      await Promise.resolve();
      const first = trace.indexOf("read");
      expect(trace.filter(entry => entry === "read").length).toBeGreaterThan(0);
      expect(trace.slice(0, first).filter(entry => entry.startsWith("write")).length).toBe(10);
      expect(trace.slice(first).filter(entry => entry.startsWith("write")).length).toBe(10);
      expect(trace.slice(0, first).every(entry => entry === "write:full")).toBe(true);
      expect(view.getAllByTestId("column").slice(10).every(column => !column.hasAttribute(TREE_VALUE_CAPTIONS_ATTRIBUTE))).toBe(true);
    } finally {
      Element.prototype.setAttribute = setAttribute;
      Object.defineProperty(HTMLElement.prototype, "offsetWidth", widths);
    }
  });
});
