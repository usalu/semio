import * as React from "react";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { afterEach, describe, expect, it } from "vitest";
import { cleanup, render } from "@testing-library/react";
import { WindowChrome, windowChromeTitleChipClass } from "../🟦️.tsx";
import { OverviewCard } from "../../🃏️OverviewCard/🟦️.tsx";

afterEach(cleanup);

const chrome = (chipSize?: "default" | "prominent", chipOnly = false) => (
  <WindowChrome chipSize={chipSize} chipOnly={chipOnly} titleChips={<div className={windowChromeTitleChipClass}><h1>Title</h1></div>} body={<p>Body</p>} footerLeftChips={<span>Next</span>} />
);

const css = readFileSync(resolve(import.meta.dirname, "../../../🎨️styling/🖌️ui/🎨️.css"), "utf8");
const additions = css.slice(css.indexOf("#region course-neutral additions"));

describe("WindowChrome prominent title chip", () => {
  it("stamps the frame and its title chip only when asked", () => {
    const { container, rerender } = render(chrome("prominent"));
    expect(container.querySelector("[data-window-frame]")?.getAttribute("data-chip-size")).toBe("prominent");
    expect(container.querySelector("[data-window-frame-chip][data-dock=top]")?.getAttribute("data-chip-size")).toBe("prominent");
    expect(container.querySelector("[data-window-frame-chip][data-dock=bottom]")?.hasAttribute("data-chip-size")).toBe(false);
    rerender(chrome("prominent", true));
    expect(container.querySelector("[data-window-frame]")?.getAttribute("data-chip-size")).toBe("prominent");
  });

  it.each([undefined, "default"] as const)("leaves default chips unchanged for chipSize=%s", chipSize => {
    const { container } = render(chrome(chipSize));
    expect(container.querySelector("[data-chip-size]")).toBeNull();
  });

  it("passes through OverviewCard", () => {
    const { container } = render(<OverviewCard as="section" slot="c" headingId="h" icon={null} title="T" chipSize="prominent"><p>x</p></OverviewCard>);
    expect(container.querySelector("[data-window-frame]")?.getAttribute("data-chip-size")).toBe("prominent");
    const plain = render(<OverviewCard as="section" slot="d" headingId="i" icon={null} title="T"><p>x</p></OverviewCard>);
    expect(plain.container.querySelector("[data-chip-size]")).toBeNull();
  });

  it("scales the chip row from the title size through attribute-scoped rules only, with sharp corners and no shadow", () => {
    expect(additions).toMatch(/\[data-window-frame-chip\]\[data-chip-size="prominent"\] > \* \{\s*min-block-size: round\(nearest, calc\(var\(--chip-prominent-size\) \* 1\.9\)/u);
    expect(additions).not.toContain("--chip-row-height:");
    expect(additions).toContain("--chip-prominent-size: var(--course-title-size, 1.5rem)");
    const rules = [...additions.matchAll(/([^{}]+)\{[^{}]*\}/gu)].map(match => match[1]!.trim()).filter(selector => /chip-size/u.test(selector));
    expect(rules.length).toBeGreaterThan(0);
    expect(additions).not.toMatch(/border-radius|box-shadow|text-shadow|drop-shadow/u);
  });
});
