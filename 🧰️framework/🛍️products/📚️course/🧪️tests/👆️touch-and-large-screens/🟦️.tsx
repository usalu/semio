/** 👆️ Touch and large screens: every control of the course is finger-sized wherever the pointer is coarse (a phone, and a tablet of any width), a large display scales the page (the root size grows with the window) instead of shrinking its text, the design system's tiniest label reads at 12 px, a flex summary draws its own chevron, a chip of a card keeps no inline height that would beat the touch rule, and the segments of a choice fill their row. The stylesheet is read and printed by `lightningcss` as the oracle of what the browser will see.
 *
 * @see ../../🎯️targets/⚛️react/🎨️styles/🏠️chrome-and-home/🎨️.css
 * @see https://www.w3.org/WAI/WCAG22/Understanding/target-size-enhanced.html
 */

import { cleanup, render, screen } from "@testing-library/react";
import { transform } from "lightningcss";
import { afterEach, describe, expect, it } from "vitest";
import { BodyButton, BodyLink } from "@semio-tech/course-react";
import { quizStylesheet } from "@semio-tech/course-react/stylesheet";

const printed = new TextDecoder().decode(transform({ filename: "🎨️.css", code: new TextEncoder().encode(quizStylesheet), minify: true, targets: { chrome: 120 << 16 } }).code);

/** 🔎️ The printed body of the first rule inside `@media <query>` whose selector contains `selector`. */
function inMedia(query: string, selector: string): string {
  const start = printed.indexOf(`@media ${query}{`);
  expect(start, `@media ${query}`).toBeGreaterThanOrEqual(0);
  const block = printed.slice(start);
  const at = block.indexOf(selector);
  expect(at, `${selector} inside @media ${query}`).toBeGreaterThanOrEqual(0);
  return block.slice(at, block.indexOf("}", at));
}

afterEach(cleanup);

describe("👆️ touch and large screens", () => {
  it("gives every button, select, summary, text field and block link the finger size under a coarse pointer, of any width", () => {
    const rule = inMedia("(pointer:coarse)", ".course-app :is(button,select,summary");
    expect(rule).toContain("min-block-size:var(--layout-touch-min,2.75rem)");
    expect(rule).toContain("a[href]:not(");
  });

  it("gives icon-only buttons the finger width too, except the swipe hints, which are as long as the page's edge", () => {
    const rule = inMedia("(pointer:coarse)", '[data-course-grip])');
    expect(rule).toContain("min-inline-size:var(--layout-touch-min,2.75rem)");
  });

  it("leaves out the hotkey badge where there is no hover", () => {
    expect(inMedia("(hover:none) and (pointer:coarse)", '[data-slot=control-hotkey]')).toContain("display:none");
  });

  it("scales the root size with the window from 1920 px of width, without a viewport query, and lifts the tiniest label to 12 px", () => {
    expect(printed).toMatch(/:root\{font-size:max\(calc\(100% \* var\(--course-text-scale,1\)\), calc\(\(16px \+ \(100vw - 1920px\) \* \.00625\) \* var\(--course-text-scale,1\)\)\)/u);
    expect(printed).not.toContain("min-width:2200px");
    expect(printed).toMatch(/\.course-app \.text-tiny\{font-size:var\(--text-xs,\.75rem\)/u);
  });

  it("draws a chevron for a summary whose flex row removed the browser's marker", () => {
    expect(printed).toMatch(/summary\.course-target\.flex:before\{content:"";/u);
    expect(printed).toMatch(/details\[open\]>summary\.course-target\.flex:before\{transform:/u);
  });

  it("keeps the radar figure on the centre line of a bin wider than it", () => {
    expect(printed).toMatch(/\.course-radar\{[^}]*margin-inline:auto/u);
  });

  it("sets no inline minimum height on a body button, so that the stylesheet's touch rule applies", () => {
    render(<BodyButton icon="info" onClick={() => undefined}>Open</BodyButton>);
    expect(screen.getByRole("button", { name: "Open" }).style.minHeight).toBe("");
  });

  it("sets no inline minimum height on a body link either, so a download link is finger-sized on touch", () => {
    render(<BodyLink icon="download" href="/a.pdf" download="a.pdf">Get</BodyLink>);
    expect(screen.getByRole("link", { name: "Get" }).style.minHeight).toBe("");
  });
});
