import * as React from "react";
import { afterEach, describe, expect, it } from "vitest";
import { act, cleanup, fireEvent, render, within } from "@testing-library/react";
import overflow from "../../🧫️fixtures/↔️overflow/🔣️.json";
import { UiI18nProvider, createShellI18nInstance } from "@semio-tech/ui-react/source";
import { PanelTabBar, singleTreeLeaf, type PanelTabNode } from "../../🟦️.tsx";

HTMLElement.prototype.scrollIntoView = () => {};
afterEach(cleanup);

const Stub = (): null => null;
const leaf = (id: string, name: string) => singleTreeLeaf({ id, icon: Stub, name, tree: { sections: [] } });
const tabs: PanelTabNode[] = [leaf("artifact", "Artifact"), { kind: "branch", id: "command", icon: Stub, name: "Command", children: [leaf("group-layout", "Layout"), leaf("group-artifact", "Artifact")] }];

describe("🗂️ PanelTabBar nested group tabs", () => {
  for (const [locale, name] of [["en", "Command groups"], ["de", "Gruppen von Command"]] as const) {
    it(`exposes a labelled tablist of tabs distinct from same-named root toggles in ${locale}`, () => {
      const view = render(<UiI18nProvider instance={createShellI18nInstance(locale)}><div className="semio-scope"><PanelTabBar variant="panel" tabs={tabs} activePath={["command", "group-artifact"]} onActivePathChange={() => {}} /></div></UiI18nProvider>);
      const list = view.getByRole("tablist", { name });
      const selected = within(list).getAllByRole("tab").map((tab) => [tab.textContent, tab.getAttribute("aria-selected")]);
      expect(selected).toEqual([["Layout", "false"], ["Artifact", "true"]]);
      expect(view.getAllByRole("button", { name: "Artifact" })).toHaveLength(1);
      expect(view.getAllByRole("button").map((button) => button.getAttribute("aria-pressed"))).toEqual(["false", "true"]);
    });
  }
});

describe("↔️ a PanelTabBar row wider than its panel", () => {
  const scene = (locale: "en" | "de", scrolled: number) => {
    const view = render(<UiI18nProvider instance={createShellI18nInstance(locale)}><div className="semio-scope"><PanelTabBar variant="mobile" tabs={tabs} activePath={[]} onActivePathChange={() => {}} /></div></UiI18nProvider>);
    const row = view.container.querySelector<HTMLElement>("[data-slot='mobile-panel-tabs']")!;
    const steps: number[] = [];
    Object.defineProperties(row, { clientWidth: { configurable: true, value: overflow.row.width }, scrollWidth: { configurable: true, value: overflow.row.content }, scrollBy: { configurable: true, value: (to: ScrollToOptions) => steps.push(to.left!) } });
    const scrollTo = (left: number) => act(() => { row.scrollLeft = left; fireEvent.scroll(row); });
    scrollTo(scrolled);
    return { view, row, steps, scrollTo };
  };

  for (const locale of ["en", "de"] as const) {
    for (const position of overflow.positions) {
      it(`${locale}: offers the arrows that lead somewhere ${position.name}`, () => {
        const { view, row, steps } = scene(locale, position.scrolled);
        for (const side of ["back", "forward"] as const) {
          const arrow = view.queryByRole("button", { name: overflow.labels[locale][side] });
          expect(arrow !== null).toBe(position.arrows.includes(side));
          if (!arrow) continue;
          expect([arrow.tagName, arrow.tabIndex]).toEqual(["BUTTON", 0]);
          fireEvent.click(arrow);
          expect(steps.pop()).toBe(side === "back" ? -overflow.row.step : overflow.row.step);
        }
        expect(row.style.maskImage.startsWith("linear-gradient")).toBe(true);
      });
    }
  }

  it("reveals the controlled active tab without moving keyboard focus", () => {
    const { view, row } = scene("en", 0);
    Object.defineProperty(row, "clientHeight", { configurable: true, value: 40 });
    row.style.overflowX = "auto";
    row.getBoundingClientRect = () => new DOMRect(0, 0, overflow.row.width, 40);
    const target = row.querySelector<HTMLButtonElement>('[data-tab-id="command"]')!;
    target.getBoundingClientRect = () => new DOMRect(overflow.selection.left, 0, overflow.selection.right - overflow.selection.left, 40);
    view.rerender(<UiI18nProvider instance={createShellI18nInstance("en")}><div className="semio-scope"><PanelTabBar variant="mobile" tabs={tabs} activePath={["command"]} onActivePathChange={() => {}} /></div></UiI18nProvider>);
    expect(row.scrollLeft).toBe(overflow.selection.reveal);
    expect(document.activeElement).not.toBe(target);
  });

  it("keeps the keyboard on the row when the pressed arrow has nowhere left to lead", () => {
    const { view, row, scrollTo } = scene("en", 200);
    view.getByRole("button", { name: overflow.labels.en.forward }).focus();
    scrollTo(400);
    expect(row.contains(document.activeElement)).toBe(true);
  });

  it("shows neither arrow nor fade when every tab fits", () => {
    const view = render(<UiI18nProvider instance={createShellI18nInstance("en")}><div className="semio-scope"><PanelTabBar variant="mobile" tabs={tabs} activePath={[]} onActivePathChange={() => {}} /></div></UiI18nProvider>);
    expect(view.queryByRole("button", { name: overflow.labels.en.forward })).toBeNull();
    expect(view.container.querySelector<HTMLElement>("[data-slot='mobile-panel-tabs']")!.style.maskImage).toBe("");
  });
});
