// @vitest-environment jsdom

import { readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { compile } from "@tailwindcss/node";
import Ajv2020 from "ajv/dist/2020.js";
import { launchChromium } from "../../../../../../../../../🔨️modules/🖱️ui/🧪️tests/🌐️chromium-launch/🟦️";
import { afterEach, describe, expect, it } from "vitest";
import { createMemoryStoragePort } from "@semio-tech/framework";
import { createShellScope, ShellScopeProvider, disposeShellI18nInstance } from "@semio-tech/ui-react";
import narrow from "../🧫️fixtures/history-rows.json" with { type: "json" };
import { cleanup, fireEvent, render } from "@testing-library/react";
import checkpoints from "../🧫️fixtures/🎯️checkpoint-hit/🔣️.json" with { type: "json" };
import { WindowInstanceIdContext } from "../../../🗣️Interpreter/🌉️scene-host-contract/🟦️.ts";
import { GraphTimelineHost } from "../../🟦️.tsx";

type Fixture = {
  readonly viewport: { readonly width: number; readonly height: number };
  readonly columns: readonly unknown[];
  readonly expected: {
    readonly hostPaddingPx: number;
    readonly rowHeightPx: number;
    readonly graphWidthPx: number;
    readonly graphColumnWidthPx: number;
    readonly labelTrackPx: number;
    readonly labelTrackTolerancePx: number;
    readonly labelTrackMaximumViewportFraction: number;
    readonly authorLeftPx: number;
    readonly avatarSizePx: number;
    readonly avatarOverlapPx: number;
    readonly mutationLevel: string;
    readonly descriptionInert: boolean;
  };
};

const suiteRoot = dirname(fileURLToPath(import.meta.url));
const repoRoot = resolve(suiteRoot, "../../../../../../../../../..");
const fixturePath = resolve(suiteRoot, "../🧫️fixtures/🎨️layout/🔣️.json");
const fixture = JSON.parse(readFileSync(fixturePath, "utf8")) as Fixture;

afterEach(() => cleanup());

describe("GraphTimeline styled layout", () => {
  it("measures the actual React DOM with production CSS and Chromium", async () => {
    const view = render(
      <GraphTimelineHost
        node={{
          type: "componentScene",
          surfaceId: "vcs.layout.timeline",
          controllerId: "vcs-layout",
          componentKind: "graphTimeline",
          graphTimeline: { columnsJson: JSON.stringify(fixture.columns) },
        }}
        onAction={() => undefined}
      />,
    );
    const stylesPath = resolve(repoRoot, "🧰️framework/🔨️modules/🖱️ui/🎨️styling/🖌️ui/🎨️.css");
    const compiler = await compile(readFileSync(stylesPath, "utf8"), { base: dirname(stylesPath), from: stylesPath, onDependency: () => {} });
    const candidates = [...new Set([...view.container.querySelectorAll("[class]")].flatMap((element) => [...element.classList]))];
    const css = compiler.build(candidates).replace(/url\("\/🖼️assets\/([^"\n]+)"\)/gu, (_, path: string) => `url("data:font/woff2;base64,${readFileSync(resolve(repoRoot, "🧰️framework/🔨️modules/🖼️assets", path)).toString("base64")}")`);
    const browser = await launchChromium();
    try {
      const page = await browser.newPage({ viewport: fixture.viewport });
      await page.setContent(`<div class="semio-scope" style="width:${fixture.viewport.width}px;height:${fixture.viewport.height}px">${view.container.innerHTML}</div>`);
      await page.addStyleTag({ content: css });
      await page.evaluate(() => document.fonts.ready);
      const observed = await page.evaluate((mutationLevel) => {
        const host = document.querySelector<HTMLElement>(".semio-graph-timeline-host");
        const button = document.querySelector<HTMLElement>('[role="button"][aria-label="feature-hosts"]');
        if (!host || !button) throw new Error("layout contract host/button missing");
        const labels = button.children.item(0) as HTMLElement | null;
        const graph = button.children.item(1) as HTMLElement | null;
        const grid = button.parentElement;
        const svg = grid?.querySelector<SVGSVGElement>("svg");
        const avatars = [...button.querySelectorAll<HTMLElement>('[data-slot="avatar"]')];
        const description = [...(grid?.querySelectorAll<HTMLElement>("span") ?? [])].find((node) => node.textContent === "wire up TableHost story");
        const badge = [...(description?.parentElement?.querySelectorAll<HTMLElement>("span") ?? [])].find((node) => node.dataset.mutationLevel === mutationLevel);
        if (!labels || !graph || !grid || !svg || avatars.length < 2 || !description || !badge) throw new Error("layout contract geometry nodes missing");
        const hostRect = host.getBoundingClientRect();
        const buttonRect = button.getBoundingClientRect();
        const labelsRect = labels.getBoundingClientRect();
        const graphRect = graph.getBoundingClientRect();
        const svgRect = svg.getBoundingClientRect();
        const firstAvatar = avatars[0]!.getBoundingClientRect();
        const secondAvatar = avatars[1]!.getBoundingClientRect();
        return {
          hostPaddingLeft: Number.parseFloat(getComputedStyle(host).paddingLeft),
          contentLeft: buttonRect.left - hostRect.left,
          rowHeight: buttonRect.height,
          labelTrackWidth: labelsRect.width,
          graphColumnWidth: graphRect.width,
          graphWidth: svgRect.width,
          selectableWidth: buttonRect.width,
          authorLeft: firstAvatar.left - graphRect.left,
          avatarSize: firstAvatar.width,
          avatarOverlap: firstAvatar.right - secondAvatar.left,
          descriptionLeft: description.parentElement!.getBoundingClientRect().left - hostRect.left,
          mutationLevel: badge.dataset.mutationLevel,
          badgeUppercase: getComputedStyle(badge).textTransform,
          descriptionInert: description.closest('[role="button"]') === null,
        };
      }, fixture.expected.mutationLevel);
      expect(observed.hostPaddingLeft).toBeCloseTo(fixture.expected.hostPaddingPx, 3);
      expect(observed.contentLeft).toBeCloseTo(fixture.expected.hostPaddingPx, 1);
      expect(observed.rowHeight).toBeCloseTo(fixture.expected.rowHeightPx, 3);
      expect(observed.graphWidth).toBeCloseTo(fixture.expected.graphWidthPx, 3);
      expect(observed.graphColumnWidth).toBeCloseTo(fixture.expected.graphColumnWidthPx, 3);
      expect(observed.labelTrackWidth).toBeCloseTo(fixture.expected.labelTrackPx, 2);
      expect(observed.selectableWidth).toBeCloseTo(observed.labelTrackWidth + observed.graphColumnWidth, 3);
      expect(observed.labelTrackWidth).toBeLessThan(fixture.viewport.width * fixture.expected.labelTrackMaximumViewportFraction);
      expect(observed.authorLeft).toBeCloseTo(fixture.expected.authorLeftPx, 3);
      expect(observed.avatarSize).toBeCloseTo(fixture.expected.avatarSizePx, 3);
      expect(observed.avatarOverlap).toBeCloseTo(fixture.expected.avatarOverlapPx, 3);
      expect(observed.descriptionLeft).toBeCloseTo(fixture.expected.hostPaddingPx + observed.selectableWidth, 1);
      expect(observed.mutationLevel).toBe(fixture.expected.mutationLevel);
      expect(observed.badgeUppercase).toBe("uppercase");
      expect(observed.descriptionInert).toBe(fixture.expected.descriptionInert);

      const hit = render(<GraphTimelineHost node={{
        type: "componentScene", surfaceId: checkpoints.surfaceId, controllerId: checkpoints.controllerId,
        componentKind: "graphTimeline", graphTimeline: { columnsJson: JSON.stringify(checkpoints.columns) },
      }} onAction={() => undefined} />);
      const [x, y, width, height] = checkpoints.bounds;
      await page.setViewportSize({ width: x! + width! + 1, height: y! + height! + 1 });
      await page.setContent(`<div class="semio-scope" style="position:absolute;left:${x}px;top:${y}px;width:${width}px;height:${height}px">${hit.container.innerHTML}</div>`);
      await page.addStyleTag({ content: css });
      await page.evaluate(() => document.fonts.ready);
      const region = await page.locator('[aria-label="Base"]').boundingBox();
      expect(region?.x).toBe(x);
      expect(region?.y).toBe(y! + fixture.expected.rowHeightPx);
      expect(region?.width).toBeCloseTo(checkpoints.selectableWidth, 2);
      const measured = await page.evaluate(({ cases, top, rowHeight }) => cases.map(sample =>
        document.elementFromPoint(sample.x, top + (sample.row + 0.5) * rowHeight)?.closest('[role="button"]')?.getAttribute("aria-label") ?? null
      ), { cases: checkpoints.cases, top: y!, rowHeight: fixture.expected.rowHeightPx });
      expect(measured).toEqual(checkpoints.cases.map(sample => sample.action ? checkpoints.accessibility.accessibleName : null));
      hit.unmount();
      const compact = render(timeline().host);
      await page.setViewportSize(narrow.viewport);
      await page.setContent(`<div class="semio-scope" style="position:fixed;inset:0">${compact.container.innerHTML}</div>`);
      await page.addStyleTag({ content: css });
      await page.evaluate(() => document.fonts.ready);
      const geometry = await page.evaluate(() => {
        const host = document.querySelector<HTMLElement>(".semio-graph-timeline-host")!;
        const buttons = [...host.querySelectorAll<HTMLElement>('[role="button"]')];
        const [labels, graph] = [...buttons[0]!.children] as HTMLElement[];
        const chips = [...labels!.querySelectorAll("span")].map(el => el.getBoundingClientRect());
        const authors = graph!.querySelectorAll('[data-slot="avatar"]');
        const end = authors[authors.length - 1]!.getBoundingClientRect().right;
        const graphRect = graph!.getBoundingClientRect();
        const description = buttons[0]!.nextElementSibling as HTMLElement;
        return {
          scrolls: host.scrollWidth > host.clientWidth && host.scrollHeight > host.clientHeight,
          gap: chips[1]!.left - chips[0]!.right, graphWidth: graphRect.width,
          sameLine: chips[1]!.top === chips[0]!.top,
          aligned: buttons.every(button => button.children[1]!.getBoundingClientRect().left === graphRect.left),
          authorFits: end <= graphRect.right, descriptionFits: description.scrollWidth <= description.clientWidth,
          dividers: host.querySelectorAll('[data-slot="history-row-divider"]').length,
        };
      });
      expect(geometry).toEqual({ scrolls: true, gap: narrow.labelGap, sameLine: true, graphWidth: narrow.graphColumnWidth,
        aligned: true, authorFits: true, descriptionFits: true, dividers: narrow.columns.length - 1 });
      compact.unmount();
    } finally {
      await browser.close();
      view.unmount();
    }
  }, 90_000);
});

function timeline() {
  const actions: unknown[] = [];
  const host = <GraphTimelineHost node={{
    type: "componentScene", surfaceId: checkpoints.surfaceId, controllerId: checkpoints.controllerId,
    componentKind: "graphTimeline", graphTimeline: { columnsJson: JSON.stringify(narrow.columns) },
  }} onAction={action => { actions.push(action); }} />;
  return { host, actions };
}

it.each(["en", "de"] as const)("names the outcome and identifies every checkpoint in %s", locale => {
  const scope = createShellScope({ storage: createMemoryStoragePort(), initialLocale: locale });
  const { host, actions } = timeline();
  const view = render(<ShellScopeProvider scope={scope}>{host}</ShellScopeProvider>);
  try {
    const ids = [...view.container.querySelectorAll("[id]")].map(el => el.id);
    expect(new Set(ids).size).toBe(ids.length);
    expect(view.getByText(narrow.levels[locale])).toBeTruthy();
    expect(view.getByText("c1")).toBeTruthy();
    const first = view.getByRole("button", { name: narrow.columns[0]!.labels.join(", ") });
    expect(first.getAttribute("aria-describedby")?.split(" ").map(id => document.getElementById(id)?.textContent).join(" ")).toContain(narrow.columns[0]!.description);
    fireEvent.click(view.getByText(narrow.columns[0]!.description));
    expect(actions).toEqual([]);
  } finally {
    view.unmount();
    disposeShellI18nInstance(scope.i18n);
  }
});

it("navigates only the focused timeline and checks out once per intentional press", () => {
  const first = timeline(), second = timeline();
  const view = render(<>
    <WindowInstanceIdContext.Provider value="first">{first.host}</WindowInstanceIdContext.Provider>
    <WindowInstanceIdContext.Provider value="second">{second.host}</WindowInstanceIdContext.Provider>
  </>);
  const ids = Array.from(view.container.querySelectorAll("[id]"), element => element.id);
  expect(new Set(ids).size).toBe(ids.length);
  const buttons = view.getAllByRole("button");
  const rows = buttons.slice(narrow.columns.length);
  rows[0]!.focus();
  for (const step of narrow.navigation) {
    fireEvent.keyDown(document.activeElement!, { key: step.key });
    expect(document.activeElement).toBe(rows[narrow.columns.findIndex(row => row.checkpointId === step.focus)]);
    expect(rows.filter(row => row.tabIndex === 0)).toEqual([document.activeElement]);
    if (step.checkout) {
      fireEvent.keyDown(document.activeElement!, { key: step.key, repeat: true });
      expect(second.actions.splice(0)).toEqual([{ controllerId: checkpoints.controllerId, action: "checkoutCheckpoint", args: { checkpointId: step.checkout } }]);
    }
  }
  expect(first.actions).toEqual([]);
});
