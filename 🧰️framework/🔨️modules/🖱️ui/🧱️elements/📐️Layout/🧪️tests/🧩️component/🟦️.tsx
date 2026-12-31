// #region 🔌️Adapters
import { readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { compile } from "@tailwindcss/node";
import { fireEvent, render, waitFor } from "@testing-library/react";
import * as React from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it, vi } from "vitest";
// 🔁️ Through the package barrel, not the element file: `📐️Layout` → `🖼️Panel` → `🎯️targets/⚛️react`
// is a real runtime cycle, and entering it at the element leaves `PanelTabButton`'s own imports
// undefined in jsdom ("Element type is invalid … Check the render method of `PanelTabButton`").
import { Canvas, Footer, Layout, Mode, Navbar, Toggle, uiDataLabel } from "@semio-tech/ui-react";
import reserveFixture from "../../../../🧪️tests/🧫️fixtures/🛟️panel-window-reservation/🔣️.json";
import scrollFixture from "./scroll-canvas.cases.json";
import mobileTabs from "./mobile-tabs.json";
import type { PanelTabNode } from "../../../🧭️PanelTabBar/🟦️.tsx";
import { Icon } from "../../../🔣️Icons/🟦️.tsx";
import bandsFixture from "./shell-borders.cases.json";
import { launchChromium } from "../../../../🧪️tests/🌐️chromium-launch/🟦️";
import { createShellScope, ShellScopeProvider, type ShellScope } from "../../../🐚️ShellScope/🟦️.tsx";
import { useShellChromePanelBoxes } from "../../../../🔨️modules/🛟️chrome-safe-area/🟦️.tsx";
import { createBrowserStoragePort } from "../../../../🔨️modules/🗄️storage-port/🟦️.ts";
// #endregion 🔌️Adapters

describe("Layout panel overlay", () => {
  it("keeps the window column full width so panels can float over the windows", () => {
    const { container } = render(<Layout canvas={<div data-testid="canvas" />} />);
    const column = container.querySelector('[data-slot="layout-canvas-column"]') as HTMLElement;

    expect(column).not.toBeNull();
    expect(container.querySelector('[data-slot="layout-canvas-bleed"]')?.contains(container.querySelector('[data-testid="canvas"]'))).toBe(true);
    expect(column.contains(container.querySelector('[data-slot="layout-canvas-bleed"]'))).toBe(false);
    expect(column.style.paddingLeft).toBe("");
    expect(column.style.paddingRight).toBe("");
    expect(column.getAttribute("style")).toBeNull();
  });
});

describe("Shell band borders", () => {
  it.each(bandsFixture.bands)("keeps the $slot seam in place on hover over a toggle", async ({ slot, edge, top }) => {
    const { width, height, toggleWidth } = bandsFixture;
    const groupRect = new DOMRect(0, top, toggleWidth, height);
    const bandRect = new DOMRect(0, top, width, height);
    const measure = vi.spyOn(HTMLElement.prototype, "getBoundingClientRect").mockImplementation(function (this: HTMLElement) {
      if (this.dataset.slot === slot || this.hasAttribute("data-shared-border-group")) return bandRect;
      if (this.dataset.slot === "navbar-item" || this.dataset.slot?.startsWith("toggle-group")) return groupRect;
      return new DOMRect();
    });
    const items = [{ content: <Toggle id="test.shell.toggle" icon="x" /> }];
    const { container, getByRole, unmount } = render(slot === "navbar" ? <Navbar items={items} showFullscreenToggle={false} /> : <Footer items={items} />);
    try {
      const band = container.querySelector<HTMLElement>(`[data-slot="${slot}"]`)!;
      const toggle = getByRole("button");
      const seam = () => [...band.querySelectorAll(":scope > [data-shared-border-overlay] > [data-shared-border-segment]")];
      const control = () => band.querySelectorAll('[data-slot="toggle-group"] [data-shared-border-state="hover"]');
      expect(band.getAttribute("data-shared-border-edges")).toBe(edge);
      expect(band.hasAttribute("data-shared-border-hover")).toBe(true);
      await waitFor(() => expect(seam().some(path => path.getAttribute("data-shared-border-state") === "normal")).toBe(true));
      const centerline = () => new Set(seam().flatMap(path => [...(path.getAttribute("d") ?? "").matchAll(/[ML] ([\d.+-]+) ([\d.+-]+)/g)].map(point => Number(point[2]))));
      const normal = centerline();
      expect(normal.size).toBe(1);
      fireEvent.pointerOver(toggle);
      await waitFor(() => {
        expect(seam().filter(path => path.getAttribute("data-shared-border-state") === "hover").length).toBeGreaterThan(0);
        expect(control().length).toBeGreaterThan(0);
        expect(centerline()).toEqual(normal);
      });
      fireEvent.pointerOut(toggle);
      await waitFor(() => {
        expect(seam().every(path => path.getAttribute("data-shared-border-state") === "normal")).toBe(true);
        expect(centerline()).toEqual(normal);
      });
    } finally {
      unmount();
      measure.mockRestore();
    }
  });
});

describe("Layout canvas beneath the bands", () => {
  it.each(scrollFixture.touchBands)("contains the entire $device touch control inside each chrome band", async ({ device, width, height, minimum }) => {
    const markup = renderToStaticMarkup(
      <div data-ui-theme="" style={{ height: "100%" }}>
        <Layout
          mobile={device === "mobile"}
          navbar={<Navbar items={[{ content: <Toggle id="test.navbar.touch" text="Panel" /> }]} showFullscreenToggle={false} />}
          footer={<Footer items={[{ content: <Toggle id="test.footer.touch" text="Tools" /> }]} />}
          canvas={<div />}
        />
      </div>,
    );
    const ui = resolve(import.meta.dirname, "../../../..");
    const cssPath = resolve(ui, "🎨️styling/🖌️ui/🎨️.css");
    const compiler = await compile(readFileSync(cssPath, "utf8"), { base: dirname(cssPath), onDependency: () => {} });
    const css = compiler.build([...markup.matchAll(/class="([^"]*)"/g)].flatMap((match) => match[1].split(" ")));
    const browser = await launchChromium();
    try {
      const page = await browser.newPage({ viewport: { width, height }, hasTouch: true });
      await page.setContent(`<!doctype html><html class="touch" data-ui-device="${device}" lang="en"><head><style>${css}html,body{height:100%;margin:0}</style></head><body>${markup}</body></html>`);
      const bands = await page.evaluate(() => ["navbar", "footer"].map(slot => {
        const band = document.querySelector(`[data-slot="${slot}"]`)!.getBoundingClientRect();
        const button = document.getElementById(`test.${slot}.touch`)!;
        const target = button.getBoundingClientRect();
        return { band: band.height, button: target.height, top: target.top - band.top, bottom: band.bottom - target.bottom };
      }));
      for (const band of bands) {
        expect(band.band).toBeGreaterThanOrEqual(minimum);
        expect(band.button).toBeGreaterThanOrEqual(minimum);
        expect(band.top).toBeGreaterThanOrEqual(-1);
        expect(band.bottom).toBeGreaterThanOrEqual(-1);
      }
    } finally {
      await browser.close();
    }
  }, 30_000);

  it.each(scrollFixture.cases.filter(({ scrolls }) => !scrolls).map(({ id, width, height, mobile, dark }) => ({ id, width, height, mobile, dark })))("runs the canvas from the top to the bottom client edge under the glass bands: $id", async ({ width, height, mobile, dark }) => {
    const markup = renderToStaticMarkup(
      <Layout
        mobile={mobile}
        navbar={<Navbar items={[{ content: <button type="button">Navigation</button> }]} showFullscreenToggle={false} />}
        footer={<Footer items={[{ content: <button type="button">Footer action</button> }]} />}
        canvas={<div data-test-canvas style={{ height: "100%", backgroundColor: "red" }} />}
      />,
    );
    const ui = resolve(import.meta.dirname, "../../../..");
    const cssPath = resolve(ui, "🎨️styling/🖌️ui/🎨️.css");
    const compiler = await compile(readFileSync(cssPath, "utf8"), { base: dirname(cssPath), onDependency: () => {} });
    const css = compiler.build([...markup.matchAll(/class="([^"]*)"/g)].flatMap((match) => match[1].split(" "))) + readFileSync(resolve(ui, "🌐️globals/🎨️.css"), "utf8");
    const browser = await launchChromium();
    try {
      const page = await browser.newPage({ viewport: { width, height } });
      await page.setContent(`<!doctype html><html class="${dark ? "dark" : ""}" lang="en"><head><style>${css}html,body{height:100%;margin:0}</style></head><body>${markup}</body></html>`);
      const layout = await page.evaluate(() => {
        const rect = (selector: string) => document.querySelector(selector)!.getBoundingClientRect().toJSON() as DOMRect;
        const top = (selector: string) => document.elementsFromPoint(window.innerWidth / 2, rect(selector).top + rect(selector).height / 2)[0]?.closest(selector) !== null;
        return { bleed: rect('[data-slot="layout-canvas-bleed"]'), navbar: rect('[data-slot="navbar"]'), footer: rect('[data-slot="footer"]'), navbarWins: top('[data-slot="navbar"]'), footerWins: top('[data-slot="footer"]') };
      });
      expect(layout.bleed.top).toBe(0);
      expect(layout.bleed.bottom).toBe(height);
      expect(layout.navbar.top).toBe(0);
      expect(layout.footer.bottom).toBe(height);
      expect(layout.navbarWins && layout.footerWins).toBe(true);
    } finally {
      await browser.close();
    }
  }, 30_000);

  it("keeps the layout rows in the band, middle, band order with the canvas as a full-bleed layer", () => {
    const { container } = render(<Layout navbar={<div data-testid="navbar" />} footer={<div data-testid="footer" />} canvas={<div data-testid="canvas" />} />);
    const layout = container.querySelector('[data-slot="layout"]') as HTMLElement;
    expect([...layout.children].map((row) => row.getAttribute("data-layout-band"))).toEqual(["start", null, null, "end"]);
    expect(layout.querySelector('[data-slot="layout-canvas-bleed"]')?.contains(container.querySelector('[data-testid="canvas"]'))).toBe(true);
    expect(["--layout-clearance-top", "--layout-clearance-bottom", "--layout-subfooter-height"].map((name) => layout.style.getPropertyValue(name))).toEqual(["0px", "0px", "0px"]);
  });
});

describe("Layout docked windows between the bands", () => {
  const windowsOf = (count: number) => Array.from({ length: count }, (_, index) => ({ id: `w${index}`, title: uiDataLabel(`Window ${index}`), iconId: "app-window" as const, children: <div>Body {index}</div> }));
  it.each([1, 2])("keeps every chip of %i docked window(s) outside both bands and hit-testable", async (count) => {
    const windows = windowsOf(count);
    const markup = renderToStaticMarkup(
      <Layout
        navbar={<Navbar items={[{ content: <button type="button">Navigation</button> }]} showFullscreenToggle={false} />}
        footer={<Footer items={[{ content: <button type="button">Footer action</button> }]} />}
        canvas={<Canvas><Mode windows={windows} activeWindowId="w0" onActiveWindowChange={() => {}} layout={{ kind: "split", axis: "horizontal", children: windows.map(({ id }) => ({ kind: "stack", children: [{ kind: "window", windowKindId: id }] })) }} /></Canvas>}
      />,
    );
    const ui = resolve(import.meta.dirname, "../../../..");
    const cssPath = resolve(ui, "🎨️styling/🖌️ui/🎨️.css");
    const compiler = await compile(readFileSync(cssPath, "utf8"), { base: dirname(cssPath), onDependency: () => {} });
    const css = compiler.build([...markup.matchAll(/class="([^"]*)"/g)].flatMap((match) => match[1].split(" "))) + readFileSync(resolve(ui, "🌐️globals/🎨️.css"), "utf8");
    const browser = await launchChromium();
    try {
      const page = await browser.newPage({ viewport: { width: 1000, height: 600 } });
      await page.setContent(`<!doctype html><html lang="en"><head><style>${css}html,body{height:100%;margin:0}</style></head><body>${markup}</body></html>`);
      const read = await page.evaluate(() => {
        const root = document.querySelector<HTMLElement>('[data-slot="layout"]')!;
        const height = (edge: string) => [...root.querySelectorAll<HTMLElement>(`:scope > [data-layout-band="${edge}"]`)].reduce((sum, band) => sum + band.offsetHeight, 0);
        root.style.setProperty("--layout-clearance-top", `${height("start")}px`);
        root.style.setProperty("--layout-clearance-bottom", `${height("end")}px`);
        const rect = (element: Element) => element.getBoundingClientRect().toJSON() as DOMRect;
        const chips = [...document.querySelectorAll<HTMLElement>("[data-window-frame-chip]")].map((chip) => {
          const box = rect(chip);
          const hit = document.elementFromPoint(box.left + box.width / 2, box.top + box.height / 2);
          return { box, hit: hit !== null && chip.contains(hit), what: `${chip.dataset.slot} <- ${hit?.tagName}.${hit?.getAttribute("data-slot")}.${String(hit?.getAttribute("class")).slice(0, 60)}` };
        });
        return { navbar: rect(document.querySelector('[data-slot="navbar"]')!), footer: rect(document.querySelector('[data-slot="footer"]')!), stage: rect(document.querySelector('[data-slot="canvas-stage"]')!), canvas: rect(document.querySelector('[data-slot="canvas"]')!), chips, stacks: document.querySelectorAll('[data-slot="mode-dock-stack"]').length };
      });
      expect(read.stacks).toBe(count);
      expect(read.chips.length).toBeGreaterThanOrEqual(count);
      expect(read.canvas.top).toBe(0);
      expect(read.canvas.bottom).toBe(600);
      expect(read.stage.top).toBe(read.navbar.bottom);
      expect(read.stage.bottom).toBe(read.footer.top);
      for (const { box, hit, what } of read.chips) {
        expect(box.top).toBeGreaterThanOrEqual(read.navbar.bottom);
        expect(box.bottom).toBeLessThanOrEqual(read.footer.top);
        expect(hit, what).toBe(true);
      }
    } finally {
      await browser.close();
    }
  }, 30_000);

  it("publishes the measured bands to their mounted shell root", async () => {
    const first = createShellScope({ storage: createBrowserStoragePort(), initialLocale: "en" });
    const second = createShellScope({ storage: createBrowserStoragePort(), initialLocale: "en" });
    const measure = vi.spyOn(HTMLElement.prototype, "getBoundingClientRect").mockImplementation(function (this: HTMLElement) {
      if (this.dataset.layoutBand !== "end") return new DOMRect();
      const footer = this.firstElementChild?.getAttribute("data-testid");
      return footer === "first-footer" ? new DOMRect(0, 575, 800, 25) : new DOMRect(810, 564, 600, 36);
    });
    function BandProbe({ scope }: { scope: ShellScope }) {
      const [, setMounted] = React.useState(false);
      React.useEffect(() => setMounted(true), []);
      const panels = useShellChromePanelBoxes(scope.rootRef.current ?? undefined);
      return <output data-testid={scope.shellId}>{panels.map(panel => panel.box.top).join(",")}</output>;
    }
    const shell = (scope: ShellScope, name: string) => <ShellScopeProvider scope={scope}>
      <div ref={element => { scope.rootRef.current = element; }}>
        <Layout canvas={<BandProbe scope={scope} />} footer={<div data-testid={name} />} />
      </div>
    </ShellScopeProvider>;
    const view = render(<>{shell(first, "first-footer")}{shell(second, "second-footer")}</>);
    try {
      await waitFor(() => {
        expect(view.getByTestId(first.shellId).textContent).toBe("575");
        expect(view.getByTestId(second.shellId).textContent).toBe("564");
      });
    } finally {
      view.unmount();
      measure.mockRestore();
    }
  });

  it("publishes the band heights as clearance of the layout root", () => {
    const heights = new Map([["navbar", 29], ["footer", 25]]);
    const offset = vi.spyOn(HTMLElement.prototype, "offsetHeight", "get").mockImplementation(function (this: HTMLElement) { return heights.get(this.firstElementChild?.getAttribute("data-testid") ?? "") ?? 0; });
    try {
      const { container } = render(<Layout navbar={<div data-testid="navbar" />} footer={<div data-testid="footer" />} canvas={<div />} />);
      const layout = container.querySelector('[data-slot="layout"]') as HTMLElement;
      expect([layout.style.getPropertyValue("--layout-clearance-top"), layout.style.getPropertyValue("--layout-clearance-bottom")]).toEqual(["29px", "25px"]);
    } finally {
      offset.mockRestore();
    }
  });
});

describe("Layout subfooter row", () => {
  it("keeps the subfooter in flow as the last row, directly under the footer — the footer stays next to the region whose docked panels reach into it — and renders no row without one", () => {
    for (const mobile of [false, true]) {
      const { container, unmount } = render(<Layout mobile={mobile} navbar={<div data-testid="navbar" />} footer={<div data-testid="footer" />} subfooter={<div data-testid="band" />} canvas={<div data-testid="canvas" />} />);
      const layout = container.querySelector('[data-slot="layout"]') as HTMLElement;
      const row = container.querySelector('[data-slot="layout-subfooter"]') as HTMLElement;
      const rows = Array.from(layout.children).filter((child) => child.getAttribute("data-slot") !== "layout-canvas-bleed");
      const holding = (testId: string) => testId === "canvas" ? rows.findIndex((child) => !child.hasAttribute("data-layout-band") && child.getAttribute("data-slot") !== "layout-subfooter") : rows.findIndex((child) => child.querySelector(`[data-testid="${testId}"]`) !== null);
      expect([row.parentElement === layout, holding("navbar"), holding("canvas"), holding("footer"), holding("band"), rows.length], `mobile=${mobile}: navbar, middle, footer, subfooter — one row each, in this order`).toEqual([true, 0, 1, 2, 3, 4]);
      expect([row.className, rows[holding("canvas")]!.contains(row), holding("footer") === holding("canvas") + 1], `mobile=${mobile}: the row is in flow, outside the region the panels and the canvas share, and never between that region and the footer`).toEqual(["flex-shrink-0", false, true]);
      unmount();
    }
    const bare = render(<Layout footer={<div data-testid="footer" />} canvas={<div data-testid="canvas" />} />);
    expect(bare.container.querySelector('[data-slot="layout-subfooter"]')).toBeNull();
  });
});

describe("Layout scroll canvas", () => {
  it("allocates room between bands in auto height and shrinks inside short hosts", async () => {
    const { autoCanvasRem, boundedHeight, bandHeight } = scrollFixture.hostSizes;
    const cases = [false, true].flatMap(mobile => [false, true].map(scrollCanvas => ({ mobile, scrollCanvas })));
    const markup = cases.map(props => renderToStaticMarkup(
      <Layout {...props} canvas={<div />} navbar={<div style={{ height: bandHeight }} />} footer={<div style={{ height: bandHeight }} />} />,
    ));
    const cssPath = resolve(import.meta.dirname, "../../../../🎨️styling/🖌️ui/🎨️.css");
    const compiler = await compile(readFileSync(cssPath, "utf8"), { base: dirname(cssPath), onDependency() {} });
    const css = compiler.build([...markup.join("").matchAll(/class="([^"]*)"/g)].flatMap(match => match[1].split(" ")));
    const browser = await launchChromium();
    try {
      const page = await browser.newPage();
      for (const [index, { scrollCanvas, mobile }] of cases.entries()) {
        await page.setContent(`<!doctype html><style>${css}</style><main>${markup[index]}</main>`);
        const heights = await page.evaluate(height => {
          const root = document.querySelector<HTMLElement>('[data-slot="layout"]')!;
          const auto = root.offsetHeight;
          document.querySelector("main")!.style.height = height + "px";
          return { auto, bounded: root.offsetHeight, rem: parseFloat(getComputedStyle(document.documentElement).fontSize) };
        }, boundedHeight);
        const context = JSON.stringify({ mobile, scrollCanvas });
        expect(heights.auto, context).toBe(autoCanvasRem * heights.rem + (scrollCanvas ? 0 : 2 * bandHeight));
        expect(heights.bounded, context).toBe(boundedHeight);
      }
    } finally {
      await browser.close();
    }
  });

  it("keeps tinted bars in reach as the canvas scrolls underneath them", async () => {
    const markup = scrollFixture.cases.map(({ canvasHeight, mobile, auxiliaryRows }) =>
      renderToStaticMarkup(
        <Layout
          scrollCanvas
          mobile={mobile}
          navbar={<Navbar items={[{ content: <button type="button">Navigation</button> }]} showFullscreenToggle={false} />}
          subnavbar={auxiliaryRows && <div data-test-subnavbar style={{ height: 22 }} />}
          footer={<Footer items={[{ content: <button type="button">Footer action</button> }]} />}
          subfooter={auxiliaryRows && <div style={{ height: 26 }}>Status</div>}
          canvas={<div data-test-canvas style={{ position: "relative", zIndex: 999, height: canvasHeight, backgroundColor: "red" }} />}
        />,
      ),
    );
    const ui = resolve(import.meta.dirname, "../../../..");
    const cssPath = resolve(ui, "🎨️styling/🖌️ui/🎨️.css");
    const compiler = await compile(readFileSync(cssPath, "utf8"), { base: dirname(cssPath), onDependency: () => {} });
    const classes = [...markup.join("").matchAll(/class="([^"]*)"/g)].flatMap((match) => match[1].split(" "));
    const css = compiler.build(classes) + readFileSync(resolve(ui, "🌐️globals/🎨️.css"), "utf8");
    const browser = await launchChromium();
    try {
      const page = await browser.newPage();
      for (const [index, row] of scrollFixture.cases.entries()) {
        await page.setViewportSize({ width: row.width, height: row.height });
        await page.setContent(`<!doctype html><html class="${row.dark ? "dark" : ""}" lang="en"><head><style>${css}html,body{height:100%;margin:0}</style></head><body>${markup[index]}</body></html>`);
        const scrollport = page.locator('[data-slot="layout-scrollport"]');
        expect(await scrollport.count(), row.id).toBe(1);
        const read = () => scrollport.evaluate((port) => {
          const rect = (selector: string) => document.querySelector(selector)?.getBoundingClientRect().toJSON() as DOMRect | undefined;
          const navbar = rect('[data-slot="navbar"]')!;
          const footer = rect('[data-slot="footer"]')!;
          const aboveCanvas = (band: DOMRect, slot: string) => {
            const stack = document.elementsFromPoint(band.left + band.width / 2, band.top + band.height / 2);
            return Boolean(stack[0]?.closest(`[data-slot="${slot}"]`)) && stack.some((element) => element.hasAttribute("data-test-canvas"));
          };
          return {
            top: port.scrollTop,
            range: port.scrollHeight - port.clientHeight,
            port: port.getBoundingClientRect().toJSON() as DOMRect,
            navbar,
            subnavbar: rect("[data-test-subnavbar]"),
            footer,
            subfooter: rect('[data-slot="layout-subfooter"]'),
            canvas: rect("[data-test-canvas]")!,
            navbarAboveCanvas: aboveCanvas(navbar, "navbar"),
            footerAboveCanvas: aboveCanvas(footer, "footer"),
          };
        });
        const initial = await read();
        expect(initial.top, row.id).toBe(0);
        expect(initial.range > 0, row.id).toBe(row.scrolls);
        expect(Boolean(initial.subnavbar), row.id).toBe(row.auxiliaryRows);
        expect(Boolean(initial.subfooter), row.id).toBe(row.auxiliaryRows);
        expect(initial.navbar.top, row.id).toBeCloseTo(initial.port.top);
        expect(initial.canvas.top, row.id).toBeGreaterThanOrEqual((initial.subnavbar ?? initial.navbar).bottom);
        expect(initial.footer.bottom, row.id).toBeCloseTo(initial.port.bottom);
        expect(initial.subfooter?.top ?? row.height, row.id).toBeCloseTo(initial.footer.bottom);
        if (!row.scrolls) {
          expect(initial.canvas.bottom, row.id).toBeLessThanOrEqual(initial.footer.top);
          continue;
        }
        await scrollport.focus();
        expect(await scrollport.evaluate((port) => document.activeElement === port && port.tabIndex === 0), row.id).toBe(true);
        const scroll = async (send: () => Promise<void>) => {
          await scrollport.evaluate(port => {
            delete port.dataset.settled;
            port.addEventListener("scrollend", () => { port.dataset.settled = "true"; }, { once: true });
          });
          await send();
          await page.locator('[data-slot="layout-scrollport"][data-settled="true"]').waitFor({ state: "attached", timeout: 5000 });
          return read();
        };
        expect((await scroll(() => page.keyboard.press("PageDown"))).top, row.id).toBeGreaterThan(0);
        expect((await scroll(() => page.keyboard.press("Home"))).top, row.id).toBe(0);

        await page.mouse.move(row.width / 2, row.height / 2);
        const middle = await scroll(() => page.mouse.wheel(0, Math.floor(initial.range / 2)));
        expect(middle.top, row.id).toBeGreaterThan(0);
        expect(middle.navbar.top, row.id).toBeCloseTo(initial.navbar.top);
        expect(middle.footer.bottom, row.id).toBeCloseTo(initial.footer.bottom);
        expect(middle.navbarAboveCanvas, row.id).toBe(true);
        expect(middle.footerAboveCanvas, row.id).toBe(true);

        const pixels = async () => {
          const png = await page.screenshot();
          return page.evaluate(async ({ source, points }) => {
            const image = await createImageBitmap(await (await fetch("data:image/png;base64," + source)).blob());
            const canvas = document.createElement("canvas");
            canvas.width = image.width;
            canvas.height = image.height;
            const context = canvas.getContext("2d")!;
            context.drawImage(image, 0, 0);
            return points.map(({ x, y }) => Array.from(context.getImageData(x, y, 1, 1).data));
          }, {
            source: png.toString("base64"),
            points: [middle.navbar, middle.footer].map(({ left, width, top, height }) => ({ x: Math.floor(left + width / 2), y: Math.floor(top + height / 2) })),
          });
        };
        const redTinted = await pixels();
        await page.locator("[data-test-canvas]").evaluate((canvas) => { canvas.style.backgroundColor = "blue"; });
        const blueTinted = await pixels();
        for (let band = 0; band < 2; band++) {
          expect(redTinted[band], row.id).not.toEqual([255, 0, 0, 255]);
          expect(blueTinted[band], row.id).not.toEqual([0, 0, 255, 255]);
          expect(redTinted[band][0], row.id).toBeGreaterThan(blueTinted[band][0]);
          expect(blueTinted[band][2], row.id).toBeGreaterThan(redTinted[band][2]);
        }

        await scrollport.evaluate((port) => { port.scrollTop = port.scrollHeight; });
        const end = await read();
        expect(end.top, row.id).toBe(end.range);
        expect(end.canvas.bottom, row.id).toBeLessThanOrEqual(end.footer.top + 1);
        expect(end.subfooter?.top ?? row.height, row.id).toBeCloseTo(end.footer.bottom);
      }
    } finally {
      await browser.close();
    }
  }, 30_000);
});

describe("Shared native panel overlay contract", () => {
  it("keeps the window canvas full width under every open panel", async () => {
    const browser = await launchChromium();
    try {
      const page = await browser.newPage();
      for (const row of reserveFixture.cases) {
        const markup = renderToStaticMarkup(<div id="column" style={{ boxSizing: "border-box", width: row.width }}><div id="canvas" style={{ height: 400 }} /></div>);
        await page.setContent(`<style>body{margin:0;--spacing-single:${reserveFixture.spacing}px}</style>${markup}`);
        const rect = await page.locator("#canvas").boundingBox();
        expect(rect, row.id).not.toBeNull();
        expect(rect!.x, row.id).toBeCloseTo(row.reserved[0]!, 1);
        expect(rect!.width, row.id).toBeCloseTo(row.width - row.reserved[0]! - row.reserved[1]!, 1);
      }
      await page.setContent('<canvas id="scene" width="900" height="600"></canvas>');
      await page.evaluate(() => {
        const scene = document.querySelector("#scene")!;
        scene.addEventListener("pointerdown", () => document.body.dataset.owner = "surface");
        scene.addEventListener("wheel", () => document.body.dataset.wheel = "true");
      });
      await page.mouse.click(400, 300);
      await page.mouse.wheel(0, 120);
      await expect.poll(() => page.evaluate(() => document.body.dataset.wheel === "true")).toBe(reserveFixture.retainedWorld.wheel);
      expect(await page.evaluate(() => document.body.dataset.owner)).toBe(reserveFixture.retainedWorld.owner);
      for (const row of reserveFixture.pointerCases) {
        await page.setContent(`<div id="window" style="position:absolute;inset:0"></div>${row.visible && row.tabs ? '<div id="panel" style="position:absolute;left:100px;top:100px;width:300px;height:300px;z-index:30"></div>' : ""}`);
        await page.evaluate(() => {
          document.querySelector("#window")!.addEventListener("pointerdown", () => document.body.dataset.activated = "true", { capture: true });
        });
        await page.mouse.click(250, 250);
        expect(await page.evaluate(() => document.body.dataset.activated === "true"), JSON.stringify(row)).toBe(row.activates);
      }
    } finally {
      await browser.close();
    }
  }, 30000);
});

/** 🪪️ Keeps shared React and native vectors at their physical neutral owner. */
it("shared UI examples have one neutral owner and no corpus contracts", async () => {
  const [{ existsSync }, { join }, { findWorkspaceRoot }, { default: corpus }] = await Promise.all([import("node:fs"), import("node:path"), import("../../../../../🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts"), import("../../../../🧪️tests/🧫️fixtures/🪪️fixture-ownership/🔣️.json")]);
  const root = findWorkspaceRoot(process.cwd());
  for (const row of corpus.cases) {
    expect(existsSync(join(root, row.fixture)), row.fixture).toBe(true);
    for (const removed of row.removed) expect(existsSync(join(root, removed)), removed).toBe(false);
  }
});

describe("narrow panel sheet", () => {
  const Layers = () => <Icon icon="layers" size="small" />;
  const leaf = ({ id, name, order }: { id: string; name: string; order: number }): PanelTabNode => ({ kind: "leaf", id, name, order, icon: Layers, trees: [] });
  const tabs: PanelTabNode[] = mobileTabs.tabs.map(tab => tab.children
    ? { ...tab, kind: "branch", icon: Layers, children: tab.children.map(leaf) }
    : leaf(tab));

  it("folds the empty body while keeping explicit Tool choices interactive", () => {
    const toolTabs: PanelTabNode[] = [{
      kind: "branch", id: "tool", name: "Tool", icon: Layers,
      children: [{ kind: "leaf", id: "tool.fill", name: "Fill", icon: Layers, trees: [], explicitSelection: true }],
    }];
    const sheet = render(<Layout mobile canvas={<div />} mobilePanel={{ visible: true, tabs: toolTabs }} />);
    const host = sheet.container.querySelector('[data-panel="mobilePanel"]');
    expect(host?.getAttribute("data-active-tab-id")).toBe("tool");
    expect(host?.classList.contains("bottom-0")).toBe(false);
    expect(host?.querySelector('[data-slot="mobile-panel-content"]')).toBeNull();
    fireEvent.click(sheet.container.querySelector('[data-tab-id="tool.fill"]')!);
    expect(host?.getAttribute("data-active-tab-id")).toBe("tool.fill");
    expect(host?.classList.contains("bottom-0")).toBe(true);
    expect(host?.querySelector('[data-slot="mobile-panel-content"]')).not.toBeNull();
  });

  it("uses the displayed order and restores the last selected child without a controlled path", () => {
    const changed = vi.fn();
    const sheet = render(<Layout mobile canvas={<div />} mobilePanel={{ visible: true, tabs, onActiveTabPathChange: changed }} />);
    const selected = () => sheet.container.querySelector('[data-panel="mobilePanel"]')?.getAttribute("data-active-tab-id");
    expect(selected()).toBe(mobileTabs.initial.at(-1));
    for (const [pressed, expected] of mobileTabs.steps) {
      fireEvent.click(sheet.container.querySelector(`[data-tab-id="${pressed}"]`)!);
      expect(selected()).toBe(expected);
    }
    expect(changed).toHaveBeenLastCalledWith(mobileTabs.remembered);
    fireEvent.click(sheet.container.querySelector('[data-tab-id="view"]')!);
    expect(selected()).toBe("command");
    expect(changed).toHaveBeenLastCalledWith(["command"]);
  });

  it("returns keyboard focus to the opener when the sheet folds", () => {
    const Host = () => {
      const [visible, setVisible] = React.useState(false);
      return <Layout mobile navbar={<button data-opener onClick={() => setVisible(true)}>Menu</button>} canvas={<div />} mobilePanel={{ visible, tabs, onVisibleChange: setVisible }} />;
    };
    const { container } = render(<Host />);
    const opener = container.querySelector<HTMLButtonElement>("[data-opener]")!;
    opener.focus();
    fireEvent.click(opener);
    const root = container.querySelector<HTMLButtonElement>('[data-tab-id="command"]')!;
    root.focus();
    fireEvent.click(root);
    expect(container.querySelector('[data-panel="mobilePanel"]')).toBeNull();
    expect(document.activeElement === opener).toBe(true);
  });

  it("moves keyboard focus into its own sheet and returns it on Escape", () => {
    const Host = () => {
      const [visible, setVisible] = React.useState(false);
      return <Layout mobile navbar={<button data-opener onClick={() => setVisible(true)}>Menu</button>} canvas={<div />} mobilePanel={{ visible, tabs, onVisibleChange: setVisible }} />;
    };
    const view = render(<Host />);
    const opener = view.container.querySelector<HTMLButtonElement>("[data-opener]")!;
    opener.focus();
    fireEvent.keyDown(opener, { key: "Enter" });
    fireEvent.click(opener, { detail: 0 });
    expect(view.container.querySelector('[data-panel="mobilePanel"]')?.contains(document.activeElement)).toBe(true);
    fireEvent.keyDown(document.activeElement!, { key: "Escape" });
    expect(view.container.querySelector('[data-panel="mobilePanel"]')).toBeNull();
    expect(document.activeElement).toBe(opener);
  });

  it.each(mobileTabs.foreignSheetFocus)("keeps keyboard focus and Escape in the owning layout when a $placement sheet opens", ({ placement, focusRetained, closed }) => {
    const close = vi.fn();
    const layouts = (visible: boolean) => {
      const other = <Layout mobile canvas={<div />} mobilePanel={{ visible, tabs, onVisibleChange: close }} />;
      return <><Layout mobile navbar={<button data-sibling>Sibling</button>} canvas={placement === "nested" ? other : <div />} />{placement === "sibling" && other}</>;
    };
    const view = render(layouts(false));
    const sibling = view.container.querySelector<HTMLButtonElement>("[data-sibling]")!;
    sibling.focus();
    fireEvent.keyDown(sibling, { key: "a" });
    view.rerender(layouts(true));
    expect(document.activeElement === sibling).toBe(focusRetained);
    fireEvent.keyDown(sibling, { key: "Escape" });
    expect(close.mock.calls.length > 0).toBe(closed);
    view.container.querySelector<HTMLButtonElement>('[data-panel="mobilePanel"] button')!.focus();
    view.rerender(layouts(false));
    expect(document.activeElement).not.toBe(sibling);
  });

  it("announces one remembered leaf in strict mode and folds on an active root press", () => {
    const opened = vi.fn();
    const visible = vi.fn();
    const sheet = render(<React.StrictMode><Layout mobile canvas={<div />} mobilePanel={{ visible: true, tabs, activeTabPath: [], pathMemory: mobileTabs.memory, onActiveTabPathChange: opened, onVisibleChange: visible }} /></React.StrictMode>);
    expect(opened.mock.calls).toEqual([[mobileTabs.remembered]]);
    fireEvent.click(sheet.container.querySelector('[data-tab-id="command"]')!);
    expect(visible.mock.calls).toEqual([[false]]);
    expect(opened).toHaveBeenCalledTimes(1);
  });

  it("tells the shell once which tab it opened by itself, so the shell fetches that body", () => {
    const opened = vi.fn();
    const sheet = (visible: boolean, activeTabPath: readonly string[]) => <Layout mobile canvas={<div />} mobilePanel={{ visible, tabs, activeTabPath, onActiveTabPathChange: opened }} />;
    const view = render(sheet(false, []));
    expect(opened).not.toHaveBeenCalled();
    view.rerender(sheet(true, []));
    expect(opened.mock.calls).toEqual([[["command", "transfer"]]]);
    view.rerender(sheet(true, ["command", "transfer"]));
    expect(opened).toHaveBeenCalledTimes(1);
  });
});
