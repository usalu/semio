/** 🏁️ How a result stands and the parts of a quiz screen: a credit is wrong at 0, partly right above it and right at 1 — recomputed with `d3-scale`'s threshold scale from language-agnostic vectors —, and `Block`, `Rows`, `Tag` and `Meter` render the landmarks a screen reader and the stylesheet rely on.
 *
 * @see ../🧫️fixtures/🏁️results-standing/🔣️.json
 * @see ../../🎯️targets/⚛️react/🔨️modules/🏁️results/🟦️.tsx
 * @see ../../🎯️targets/⚛️react/🔨️modules/🪟️chrome/🧮️records/🟦️.tsx
 * @see https://d3js.org/d3-scale/threshold
 */
import { cleanup, render, screen, within } from "@testing-library/react";
import { scaleThreshold } from "d3-scale";
import { afterEach, describe, expect, it } from "vitest";
import { standingOf } from "../../🎯️targets/⚛️react/🔨️modules/🏁️results/🟦️.tsx";
import { Block, Meter, Rows, Tag } from "../../🎯️targets/⚛️react/🔨️modules/🪟️chrome/🧮️records/🟦️.tsx";
import vectors from "../🧫️fixtures/🏁️results-standing/🔣️.json";

afterEach(cleanup);

describe("🚦️ how a result stands", () => {
  it("is wrong at nothing, partly right above it and right at everything, as a threshold scale says", () => {
    const oracle = scaleThreshold<number, string>().domain([Number.MIN_VALUE, 1]).range(vectors.standings);
    for (const credit of vectors.credits) expect(standingOf(credit), String(credit)).toBe(oracle(credit));
  });
});

describe("🧱️ the parts of a quiz screen", () => {
  it("names a block by its heading and keeps a flush one free of its own padding hook", () => {
    render(<Block id="b" title="Tasks" flush data-block="tasks">content</Block>);
    const block = screen.getByRole("region", { name: "Tasks" });
    expect(block.getAttribute("data-flush")).toBe("");
    expect(within(block).getByRole("heading", { level: 2, name: "Tasks" })).toBeTruthy();
    expect(block.getAttribute("data-block")).toBe("tasks");
  });

  it("makes a list of rows a list that keeps its role, ordered where asked", () => {
    render(
      <>
        <Rows aria-label="plain"><li>a</li><li>b</li></Rows>
        <Rows as="ol" aria-label="numbered"><li>c</li></Rows>
      </>,
    );
    expect(within(screen.getByRole("list", { name: "plain" })).getAllByRole("listitem")).toHaveLength(2);
    expect(screen.getByRole("list", { name: "numbered" }).tagName).toBe("OL");
  });

  it("draws a tag as text with a tone and a meter as the share of its maximum", () => {
    render(<Tag tone="success">Done</Tag>);
    expect(screen.getByText("Done").closest(".course-tag")?.getAttribute("data-tone")).toBe("success");
    cleanup();
    for (const { value, max, share } of vectors.meters) {
      const view = render(<><span id="l">Progress</span><Meter value={value} max={max} labelledBy="l" /></>);
      const meter = view.container.querySelector("progress")!;
      expect(meter.getAttribute("aria-labelledby")).toBe("l");
      expect(Math.min(1, meter.value / meter.max)).toBeCloseTo(share, 3);
      view.unmount();
    }
  });
});
