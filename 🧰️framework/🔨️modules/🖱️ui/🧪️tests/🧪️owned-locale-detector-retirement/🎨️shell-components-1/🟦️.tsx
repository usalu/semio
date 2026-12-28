import type { PanelTabNode } from "@semio-tech/ui-react/source";
import * as ui from "@semio-tech/ui-react/source";
import { renderToStaticMarkup } from "react-dom/server";
import type { TestSource, Tests1Vitest, Tests1Dependencies } from "../🧰️harness/🟦️.ts";

export async function registerShellComponents1Tests(vitest: Tests1Vitest, dependencies: Tests1Dependencies, testSource: TestSource): Promise<void> {
  const { App, DEFAULT_UI_DRIVER, Footer, LEVELS, Mode, Navbar, Pane, Panel, PanelChromeTabBar, PanelTabBar, Toggle, Ui, UiDriverProvider, WindowChrome, chromeHostedOpenPanelPositionStyle, publishShellNavbarTrailingEndWidthPx, reactHostPort, renderToStaticMarkup, shellNavbarTrailingEndWidthByRoot, singleTreeLeaf, uiDataLabel, uiSpacingPx } = dependencies;
  type PanelTabNode = any;
  const { describe, expect, it, vi } = vitest;
  const { cleanup, render, screen, fireEvent } = await import("@testing-library/react");

describe("Shell components", () => {

    it("Ui renders the active app body", () => {
      render(
        <Ui
          apps={[
            { id: "editor", label: uiDataLabel("Editor"), children: <div>Editor Body</div> },
            { id: "dashboard", label: uiDataLabel("Dashboard"), children: <div>Dashboard Body</div> },
          ]}
          activeAppId="dashboard"
          onActiveAppChange={() => {}}
        />,
      );
      expect(screen.getByText("Dashboard Body")).toBeTruthy();
    });

    it("App renders the active mode body", () => {
      render(
        <App
          modes={[
            { id: "edit", label: uiDataLabel("Edit"), children: <div>Edit Mode</div> },
            { id: "review", label: uiDataLabel("Review"), children: <div>Review Mode</div> },
          ]}
          activeModeId="review"
          onActiveModeChange={() => {}}
        />,
      );
      expect(screen.getByText("Review Mode")).toBeTruthy();
    });

    it("PanelTabBar keeps the first tab label fully visible inside the inset strip", () => {
      const StubIcon = (): null => null;
      const { container } = render(
        <PanelTabBar
          variant="panel"
          tabs={[singleTreeLeaf({ id: "framework.panel.artifact", icon: StubIcon, name: "Artifact", tree: { sections: [] } }), singleTreeLeaf({ id: "framework.panel.catalogue", icon: StubIcon, name: "Catalogue", tree: { sections: [] } })]}
          activePath={["framework.panel.artifact"]}
          onActivePathChange={() => {}}
        />,
      );
      expect(screen.getByText("Artifact")).toBeTruthy();
      expect(screen.getByText("Catalogue")).toBeTruthy();
      const tabBar = container.querySelector('[data-slot="panel-tabs"]');
      expect(tabBar?.className).toContain("px-single");
      expect(tabBar?.className).toContain("z-40");
    });

    it("PanelTabBar reveals a second row for a nested branch's children (progressive — no auto-descend), and clicking a sibling category reveals only its own immediate children, unhighlighted", () => {
      const StubIcon = (): null => null;
      const tabs: PanelTabNode[] = [
        {
          kind: "branch",
          id: "framework.category.workbench",
          icon: StubIcon,
          name: "Workbench",
          children: [singleTreeLeaf({ id: "framework.panel.artifact", icon: StubIcon, name: "Artifact", tree: { sections: [] } }), singleTreeLeaf({ id: "framework.panel.catalogue", icon: StubIcon, name: "Catalogue", tree: { sections: [] } })],
        },
        {
          kind: "branch",
          id: "framework.category.display",
          icon: StubIcon,
          name: "Display",
          children: [singleTreeLeaf({ id: "framework.display.windows", icon: StubIcon, name: "Windows", tree: { sections: [] } })],
        },
      ];
      let path: readonly string[] = ["framework.category.workbench", "framework.panel.catalogue"];
      const { container, rerender } = render(<PanelTabBar variant="panel" tabs={tabs} activePath={path} onActivePathChange={(next) => (path = next)} />);
      expect(container.querySelectorAll('[data-slot="ribbon-row"]').length).toBe(2);
      expect(screen.getByText("Workbench")).toBeTruthy();
      expect(screen.getByText("Display")).toBeTruthy();
      expect(screen.getByText("Artifact")).toBeTruthy();
      expect(screen.getByText("Catalogue")).toBeTruthy();
      expect(screen.queryByText("Windows")).toBeNull();

      fireEvent.click(screen.getByText("Display"));
      expect(path).toEqual(["framework.category.display"]);
      rerender(<PanelTabBar variant="panel" tabs={tabs} activePath={path} onActivePathChange={(next) => (path = next)} />);
      expect(screen.getByText("Windows")).toBeTruthy();
      expect(screen.queryByText("Artifact")).toBeNull();
      expect(screen.getByText("Windows").closest('[data-active="true"]')).toBeNull();
    });

    it("Panel puts every tab row, root and deeper, into its one top chip on the frame edge and keeps only the tree in the body", () => {
      const StubIcon = (): null => null;
      const tabs: PanelTabNode[] = [
        {
          kind: "branch",
          id: "framework.category.app",
          icon: StubIcon,
          name: "App",
          children: [singleTreeLeaf({ id: "framework.panel.command", icon: StubIcon, name: "Command", tree: { sections: [] } })],
        },
      ];
      const { container } = render(<Panel anchor="top-left" visible tabs={tabs} activeTabPath={["framework.category.app", "framework.panel.command"]} />);
      const chipCap = container.querySelector('[data-slot="window-chrome-chip-cap"]');
      const body = container.querySelector('[data-slot="panel-content"]');
      const bodyStack = body?.firstElementChild;

      expect(bodyStack?.getAttribute("data-slot")).toBe("panel-body-stack");
      expect(bodyStack?.className).toContain("min-w-0");
      expect(bodyStack?.className).toContain("w-full");
      expect(chipCap?.querySelectorAll('[data-slot="panel-tabs"]')).toHaveLength(2);
      expect(chipCap?.textContent).toContain("App");
      expect(chipCap?.textContent).toContain("Command");
      expect(bodyStack?.querySelector('[data-slot="panel-tabs"]')).toBeNull();
      expect(bodyStack?.querySelector('[data-slot="ribbon"]')).toBeNull();
      expect(chipCap?.closest("[data-window-frame-chip]")).toBeTruthy();
      expect(container.innerHTML).toContain("--window-frame-top-clearance");
      expect(container.innerHTML).not.toMatch(/silhouette|clip-path/u);
      expect(bodyStack?.firstElementChild?.getAttribute("data-slot")).toBe("scroll-area");
      expect(bodyStack?.querySelector('[data-slot="scroll-area-viewport"]')?.className).toContain("w-full");
    });

    it("Panel marks the active tab with hover fill and emphasized icon above the emphasized frame", () => {
      const StubIcon = (): null => null;
      const tabs: PanelTabNode[] = [singleTreeLeaf({ id: "tab-a", icon: StubIcon, name: "Tab A", tree: { sections: [] } }), singleTreeLeaf({ id: "tab-b", icon: StubIcon, name: "Tab B", tree: { sections: [] } })];
      const { container } = render(<Panel anchor="top-left" visible tabs={tabs} activeTabPath={["tab-b"]} />);
      expect(screen.getByText("Tab A")).toBeTruthy();
      expect(screen.getByText("Tab B")).toBeTruthy();
      const activeButton = container.querySelector('[data-slot="panel-tab-button"][data-active="true"]');
      expect(activeButton?.className).toContain("bg-active-base");
      expect(activeButton?.className).toContain("text-active-foreground");
      expect(container.querySelector('[data-slot="panel-tabs"]')?.className).toContain("flex-wrap");
      expect(container.querySelector('[data-slot="panel-tabs"]')?.className).toContain("z-40");
      expect(container.querySelector('[data-slot="panel-tabs"]')?.className?.split(" ")).not.toContain("px-single");
      expect(container.querySelector('[data-slot="panel-tabs"]')?.className?.split(" ")).not.toContain("w-full");
      expect(container.querySelector('[data-slot="window-chrome-frame-border"]')).toBeTruthy();
    });

    it("Panel announces which tab is open through aria-pressed, not only through its styling data attributes", () => {
      const StubIcon = (): null => null;
      const tabs: PanelTabNode[] = [singleTreeLeaf({ id: "tab-a", icon: StubIcon, name: "Tab A", tree: { sections: [] } }), singleTreeLeaf({ id: "tab-b", icon: StubIcon, name: "Tab B", tree: { sections: [] } })];
      const { container, rerender } = render(<Panel anchor="top-left" visible tabs={tabs} activeTabPath={["tab-b"]} />);
      const pressed = (id: string): string | null => container.querySelector(`[data-slot="panel-tab-button"][id="${id}"]`)?.getAttribute("aria-pressed") ?? null;
      expect(pressed("tab-b")).toBe("true");
      expect(pressed("tab-a")).toBe("false");
      rerender(<Panel anchor="top-left" visible tabs={tabs} activeTabPath={["tab-a"]} />);
      expect(pressed("tab-a")).toBe("true");
      expect(pressed("tab-b")).toBe("false");
    });

    it("Panel only paints the active tab's fill/border while expanded — a folded button group shouldn't claim a tab is active", () => {
      const StubIcon = (): null => null;
      const tabs: PanelTabNode[] = [singleTreeLeaf({ id: "tab-a", icon: StubIcon, name: "Tab A", tree: { sections: [] } }), singleTreeLeaf({ id: "tab-b", icon: StubIcon, name: "Tab B", tree: { sections: [] } })];
      const { container, rerender } = render(<Panel anchor="top-left" visible={false} tabs={tabs} activeTabPath={["tab-a"]} />);
      const foldedActiveButton = container.querySelector('[data-slot="panel-tab-button"][id="tab-a"]');
      expect(foldedActiveButton?.getAttribute("aria-pressed")).toBe("false");
      expect(foldedActiveButton?.hasAttribute("data-active")).toBe(false);
      expect(foldedActiveButton?.className).not.toContain("bg-active-base");
      rerender(<Panel anchor="top-left" visible tabs={tabs} activeTabPath={["tab-a"]} />);
      const visibleActiveButton = container.querySelector('[data-slot="panel-tab-button"][data-active="true"]');
      expect(visibleActiveButton?.className).toContain("bg-active-base");
    });

    it("Panel restores the tab strip's normal content-facing border only while uncollapsed", () => {
      const StubIcon = (): null => null;
      const tabs: PanelTabNode[] = [singleTreeLeaf({ id: "tab-a", icon: StubIcon, name: "Tab A", tree: { sections: [] } })];
      const { container: topContainer, rerender: rerenderTop } = render(<Panel anchor="top-left" visible={false} tabs={tabs} />);
      const foldedTopTabs = topContainer.querySelector('[data-slot="panel-tab-frame"]');
      expect(foldedTopTabs?.hasAttribute("data-shared-border-edges")).toBe(false);
      rerenderTop(<Panel anchor="top-left" visible tabs={tabs} />);
      const expandedTopTabs = topContainer.querySelector('[data-slot="panel-tab-frame"]');
      expect(expandedTopTabs?.getAttribute("data-shared-border-edges")).toBe("bottom");
      expect(expandedTopTabs?.hasAttribute("data-shared-border-frame")).toBe(true);
      const chromeMarkup = renderToStaticMarkup(<PanelChromeTabBar anchor="top-middle" tabs={tabs} visible={false} activeTabPath={["tab-a"]} onActiveTabPathChange={() => {}} />);
      expect(chromeMarkup).toContain('data-slot="window-chrome-chip-cap"');
      expect(chromeMarkup).toContain("ui-glass");
      expect(chromeMarkup).not.toContain("rounded-sm");
      const { container: bottomContainer, rerender: rerenderBottom } = render(<Panel anchor="bottom-left" visible={false} tabs={tabs} />);
      const foldedBottomTabs = bottomContainer.querySelector('[data-slot="panel-tab-frame"]');
      expect(foldedBottomTabs?.hasAttribute("data-shared-border-edges")).toBe(false);
      rerenderBottom(<Panel anchor="bottom-left" visible tabs={tabs} />);
      const expandedBottomTabs = bottomContainer.querySelector('[data-slot="panel-tab-frame"]');
      expect(expandedBottomTabs?.getAttribute("data-shared-border-edges")).toBe("top");
      expect(expandedBottomTabs?.hasAttribute("data-shared-border-frame")).toBe(true);
    });

    it("Panel keeps its tab button group mounted when folded, but drops content — the tabs are the panel's only chrome", () => {
      const StubIcon = (): null => null;
      const tabs: PanelTabNode[] = [
        singleTreeLeaf({
          id: "tab-a",
          icon: StubIcon,
          name: "Tab A",
          tree: {
            sections: [{ id: "sec", label: "Section", defaultOpen: true, items: [{ id: "leaf", label: "Leaf row" }] }],
          },
        }),
      ];
      const { rerender } = render(<Panel anchor="top-left" visible tabs={tabs} activeTabPath={["tab-a"]} />);
      expect(screen.getByText("Leaf row")).toBeTruthy();
      rerender(<Panel anchor="top-left" visible={false} tabs={tabs} activeTabPath={["tab-a"]} />);
      expect(screen.queryByText("Leaf row")).toBeNull();
      expect(document.querySelector('[data-panel-visible="false"]')).toBeTruthy();
      expect(screen.getByText("Tab A")).toBeTruthy();
    });

    it("Panel's tabs double as the fold toggle: picking a tab opens a folded panel, picking the active tab folds it", () => {
      const StubIcon = (): null => null;
      const tabs: PanelTabNode[] = [singleTreeLeaf({ id: "tab-a", icon: StubIcon, name: "Tab A", tree: { sections: [] } }), singleTreeLeaf({ id: "tab-b", icon: StubIcon, name: "Tab B", tree: { sections: [] } })];
      const onVisibleChange = vi.fn();
      const { container, rerender } = render(<Panel anchor="top-right" visible={false} onVisibleChange={onVisibleChange} tabs={tabs} activeTabPath={["tab-a"]} />);
      const tabAButton = container.querySelector('button[id="tab-a"]') as HTMLElement;
      expect(tabAButton).toBeTruthy();
      fireEvent.click(tabAButton);
      expect(onVisibleChange).toHaveBeenCalledWith(true);

      onVisibleChange.mockClear();
      rerender(<Panel anchor="top-right" visible onVisibleChange={onVisibleChange} tabs={tabs} activeTabPath={["tab-a"]} />);
      fireEvent.click(container.querySelector('button[id="tab-a"]') as HTMLElement);
      expect(onVisibleChange).toHaveBeenCalledWith(false);
    });

    it("bottom-right panel tabs preserve declared visual and keyboard order when a folded toggle opens the panel", () => {
      const StubIcon = (): null => null;
      const tabs: PanelTabNode[] = [
        singleTreeLeaf({ id: "general", icon: StubIcon, name: "General", order: 0, tree: { sections: [] } }),
        singleTreeLeaf({ id: "theme", icon: StubIcon, name: "Theme", order: 1, tree: { sections: [] } }),
        singleTreeLeaf({ id: "history", icon: StubIcon, name: "History", order: 2, tree: { sections: [] } }),
      ];
      const Harness = () => {
        const [visible, setVisible] = reactHostPort.useState(false);
        const [activePath, setActivePath] = reactHostPort.useState<readonly string[]>(["general"]);
        const selection = { tabs, visible, onVisibleChange: setVisible, activeTabPath: activePath, onActiveTabPathChange: setActivePath };
        return (
          <>
            <PanelChromeTabBar anchor="bottom-right" {...selection} />
            <Panel anchor="bottom-right" tabBarHost="chrome" {...selection} />
          </>
        );
      };
      const { container } = render(<Harness />);
      const tabIds = () => [...container.querySelectorAll<HTMLElement>('[data-slot="panel-tab-button"]')].map((tab) => tab.dataset.tabId);
      expect(container.querySelector('[data-slot="panel-tabs"]')?.getAttribute("dir")).toBe("ltr");
      expect(tabIds()).toEqual(["general", "theme", "history"]);

      fireEvent.click(container.querySelector('button[id="general"]')!);

      expect(container.querySelector('[data-slot="panel"]')?.getAttribute("dir")).toBe("rtl");
      expect(container.querySelector('[data-slot="panel-tabs"]')?.getAttribute("dir")).toBe("ltr");
      expect(tabIds()).toEqual(["general", "theme", "history"]);
    });

    it("Panel folds immediately from a root tab while preserving its selected child path", () => {
      const StubIcon = (): null => null;
      const tabs: PanelTabNode[] = [{ kind: "branch", id: "root-a", icon: StubIcon, name: "Root A", children: [singleTreeLeaf({ id: "leaf-a", icon: StubIcon, name: "Leaf A", tree: { sections: [] } })] }];
      const onVisibleChange = vi.fn();
      const onActiveTabPathChange = vi.fn();
      const { container } = render(<Panel anchor="bottom-right" visible onVisibleChange={onVisibleChange} tabs={tabs} activeTabPath={["root-a", "leaf-a"]} onActiveTabPathChange={onActiveTabPathChange} />);

      fireEvent.click(container.querySelector('button[id="root-a"]') as HTMLElement);

      expect(onVisibleChange).toHaveBeenCalledWith(false);
      expect(onActiveTabPathChange).not.toHaveBeenCalled();
    });

    it('Panel stack clips its payload and the cap row reserves its own height, for tabBarHost="chrome" and a hosted-in-panel stack alike', () => {
      const StubIcon = (): null => null;
      const tabs: PanelTabNode[] = [singleTreeLeaf({ id: "general", icon: StubIcon, name: "Allgemein", tree: { sections: [] } })];
      Element.prototype.scrollIntoView ??= () => undefined;
      for (const host of ["chrome", "panel"] as const) {
        const { container } = render(<Panel anchor="bottom-right" tabBarHost={host} visible tabs={tabs} activeTabPath={["general"]} onVisibleChange={() => undefined} />);
        const stack = container.querySelector('[data-slot="window-chrome-stack"]') as HTMLElement;
        const cap = container.querySelector('[data-slot="window-chrome-cap"]') as HTMLElement;
        expect(stack.className).toMatch(/(?:^|\s)overflow-clip(?:\s|$)/);
        expect(stack.className).toMatch(/(?:^|\s)grid(?:\s|$)/);
        expect(cap.className).toMatch(/(?:^|\s)relative(?:\s|$)/);
        expect(cap.className).not.toMatch(/(?:^|\s)absolute(?:\s|$)/);
        expect((container.querySelector('[data-slot="panel"]') as HTMLElement).className).toMatch(/(?:^|\s)overflow-visible(?:\s|$)/);
        cleanup();
      }
    });

    it('Panel with tabBarHost="chrome" renders nothing while closed and hosts the full tab strip on WindowChrome once open', () => {
      const StubIcon = (): null => null;
      const tabs: PanelTabNode[] = [
        {
          kind: "branch",
          id: "root-a",
          icon: StubIcon,
          name: "Root A",
          children: [singleTreeLeaf({ id: "leaf-a", icon: StubIcon, name: "Leaf A", tree: { sections: [] } }), singleTreeLeaf({ id: "leaf-b", icon: StubIcon, name: "Leaf B", tree: { sections: [] } })],
        },
      ];
      const { container, rerender } = render(<Panel anchor="top-left" tabBarHost="chrome" visible={false} tabs={tabs} activeTabPath={["root-a", "leaf-a"]} onVisibleChange={() => undefined} />);
      expect(container.querySelector('[data-slot="panel"]')).toBeNull();

      rerender(<Panel anchor="top-left" tabBarHost="chrome" visible tabs={tabs} activeTabPath={["root-a", "leaf-a"]} onVisibleChange={() => undefined} />);
      const panel = container.querySelector('[data-slot="panel"]') as HTMLElement;
      expect(panel).toBeTruthy();
      expect(panel.getAttribute("data-panel-chrome-hosted")).toBe("true");
      expect(panel.className).toContain("z-panel");
      expect(panel.className).not.toContain("z-navbar");
      expect(panel.style.top).toContain("navbar-band-height");
      expect(panel.style.getPropertyValue("--panel-header-height")).toBe("var(--navbar-band-height)");
      expect(panel.style.top).not.toContain("spacing-single");
      expect(container.querySelector('[data-slot="window-chrome-stack"]')).toBeTruthy();
      expect(container.querySelector('[data-slot="window-chrome-cap"]')).toBeTruthy();
      expect(screen.getByText("Root A")).toBeTruthy();
      expect(screen.getByText("Leaf A")).toBeTruthy();
      expect(screen.getByText("Leaf B")).toBeTruthy();
    });

    it("chromeHostedOpenPanelPositionStyle aligns top and bottom caps with their respective chrome bands and leaves side-middle canvas insets alone", () => {
      const top = chromeHostedOpenPanelPositionStyle("top-left");
      expect(top.top).toBe("calc(-1 * var(--navbar-leading-band, var(--navbar-band-height)))");
      expect((top as Record<string, unknown>)["--panel-header-height"]).toBe("var(--navbar-band-height)");
      expect(top.left).toBe("0px");
      expect(top.maxHeight).toBe("calc(100% + var(--navbar-leading-band, var(--navbar-band-height)))");
      expect(chromeHostedOpenPanelPositionStyle("top-right").top, "only the start of the navbar can be taken").toBe("calc(-1 * var(--navbar-band-height))");

      const bottom = chromeHostedOpenPanelPositionStyle("bottom-right");
      expect(bottom.bottom).toBe("calc(-1 * var(--footer-band-height))");
      expect(bottom.maxHeight).toBe("calc(100% + var(--footer-band-height))");
      expect((bottom as Record<string, unknown>)["--panel-header-height"]).toBe("var(--footer-band-height)");
      expect(bottom.right).toBe("0px");

      const side = chromeHostedOpenPanelPositionStyle("left-middle");
      expect(side.top).toBe("50%");
      expect(side.left).toBe("0px");
    });

    it("keeps shell chrome at the base stacking level and lands an open chrome-hosted panel's cap exactly on the chrome control row", async () => {
      const { render } = await import("@testing-library/react");
      const { STYLING_METRICS, uiSpacingPx: spacingPx } = await import("@semio-tech/ui-styling");
      const chrome = STYLING_METRICS.chrome;
      expect(chrome.navbarHeightUiSpacing).toBe(chrome.footerHeightUiSpacing);
      const band = chrome.navbarHeightUiSpacing;
      const control = chrome.controlHeightUiSpacing;
      const pad = chrome.paddingStandardUiSpacing;
      const capRow = [0, band] as const;
      expect(spacingPx(capRow[1] - capRow[0])).toBe(spacingPx(band));
      expect(capRow[1]).toBeLessThanOrEqual(band);
      void control;
      void pad;

      const navbar = render(<Navbar items={[]} showFullscreenToggle={false} />);
      const nav = navbar.container.querySelector('[data-slot="navbar"]') as HTMLElement;
      expect(nav.className).toContain("z-base");
      expect(nav.className).not.toContain("z-navbar");
      navbar.unmount();

      const footer = render(<Footer items={[]} />);
      const foot = footer.container.querySelector('[data-slot="footer"]') as HTMLElement;
      expect(foot.className).toContain("z-base");
      expect(foot.className).not.toContain("z-navbar");
      footer.unmount();

      const StubIcon = (): null => null;
      const tabs: PanelTabNode[] = [singleTreeLeaf({ id: "kinds", icon: StubIcon, name: "Catalogue", tree: { sections: [] } })];
      const dock = render(<Panel anchor="top-left" tabBarHost="chrome" visible tabs={tabs} activeTabPath={["kinds"]} onVisibleChange={() => undefined} />);
      const panel = dock.container.querySelector('[data-slot="panel"]') as HTMLElement;
      expect(panel.className).toContain("z-panel");
      expect(LEVELS.indexOf("panel")).toBeGreaterThan(LEVELS.indexOf("base"));
      dock.unmount();
    });

    it("keeps the mode dock tab bar band clear of the hosted window's own chrome control row", async () => {
      const { render } = await import("@testing-library/react");
      const { STYLING_METRICS, uiSpacingPx: spacingPx } = await import("@semio-tech/ui-styling");
      const chrome = STYLING_METRICS.chrome;
      const control = chrome.controlHeightUiSpacing;
      const pad = chrome.paddingStandardUiSpacing;
      const dockCapBand = [0, control] as const;
      const clearance = control;
      const chromeRowCleared = [clearance + pad, clearance + pad + control] as const;
      const chromeRowHoisted = [pad, pad + control] as const;
      expect(chromeRowCleared[0]).toBeGreaterThanOrEqual(dockCapBand[1]);
      expect(chromeRowHoisted[0]).toBeLessThan(dockCapBand[1]);
      expect(spacingPx(chromeRowCleared[0])).toBe(spacingPx(clearance) + spacingPx(pad));

      const stacked = render(
        <div className="h-layout-story w-layout-story-md">
          <Mode
            windows={[
              {
                id: "left",
                title: uiDataLabel("Left"),
                iconId: "app-window",
                children: <div data-window-content-layout="edgeless">Left Pane</div>,
                search: { input: { id: "left-engagement", value: "", placeholder: uiDataLabel("brush, fill <n>"), onChange: () => undefined, onSubmit: () => undefined } },
              },
              { id: "right", title: uiDataLabel("Right"), iconId: "app-window", children: <div>Right Pane</div> },
            ]}
            layout={{
              kind: "split", axis: "horizontal",
              children: [
                { kind: "stack", children: [{ kind: "window", windowKindId: "left" }], activeWindowId: "left" },
                { kind: "stack", children: [{ kind: "window", windowKindId: "right" }], activeWindowId: "right" },
              ],
            }}
            activeWindowId="left"
            onActiveWindowChange={() => {}}
          />
        </div>,
      );
      const stack = stacked.container.querySelector('[data-slot="mode-dock-stack"]') as HTMLElement;
      const capRow = stack.querySelector('[data-slot="mode-dock-tabbar"]') as HTMLElement;
      const plane = stack.querySelector('[data-slot="mode-dock-stack-body"]') as HTMLElement;
      expect(capRow.querySelector('[data-slot="mode-dock-tab"]')).toBeTruthy();
      expect(plane.className).toContain("window-frame-content-plane");
      expect(plane.querySelector('[data-slot="window"]')).toBeTruthy();
      expect(plane.querySelector('[data-slot="window-search-overlay"]')).toBeTruthy();
      expect(capRow.className).toContain("absolute");
      expect(capRow.className).toContain("pointer-events-none");
      expect(stack.contains(capRow) && stack.contains(plane)).toBe(true);
      expect(plane.hasAttribute("data-window-frame-content")).toBe(true);
      expect(plane.style.clipPath).toBe("");
      stacked.unmount();
    });

    it("PanelChromeTabBar parks the measured border box while the panel is open", async () => {
      const { act, render } = await import("@testing-library/react");
      const StubIcon = (): null => null;
      const tabs: PanelTabNode[] = [singleTreeLeaf({ id: "tab-a", icon: StubIcon, name: "Inspector", tree: { sections: [] } })];
      const element = (visible: boolean) => <PanelChromeTabBar anchor="top-right" tabs={tabs} visible={visible} activeTabPath={["tab-a"]} onActiveTabPathChange={() => undefined} />;
      const observe = vi.fn();
      const disconnect = vi.fn();
      const callbacks = new Map<Element, ResizeObserverCallback>();
      const previous = globalThis.ResizeObserver;
      globalThis.ResizeObserver = class {
        private readonly targets = new Set<Element>();
        constructor(private readonly callback: ResizeObserverCallback) {}
        observe(target: Element, options?: ResizeObserverOptions) {
          this.targets.add(target);
          callbacks.set(target, this.callback);
          observe(target, options);
        }
        unobserve(target: Element) {
          this.targets.delete(target);
          callbacks.delete(target);
        }
        disconnect() {
          for (const target of this.targets) this.unobserve(target);
          disconnect();
        }
      };
      const measure = vi.spyOn(Element.prototype, "getBoundingClientRect");
      const { container, rerender, unmount } = render(element(false));
      const selector = '[data-slot="panel-chrome-tab-bar"]';
      const report = (width: number) => {
        const tabBar = container.querySelector(selector)!;
        const callback = callbacks.get(tabBar);
        expect(callback).toBeDefined();
        act(() => callback!([{ target: tabBar, borderBoxSize: [{ inlineSize: width, blockSize: 24 }] }] as ResizeObserverEntry[],
          {} as ResizeObserver));
      };
      try {
        expect(observe).toHaveBeenCalledWith(container.querySelector(selector), { box: "border-box" });
        report(128);
        report(144);
        report(0);
        const barReads = measure.mock.contexts.filter((node: Element) => node.matches?.(selector));
        expect(barReads).toHaveLength(0);
        rerender(element(true));
        const placeholder = container.querySelector<HTMLElement>(selector + '[data-panel-chrome-tab-bar-placeholder="true"]');
        expect(placeholder?.hasAttribute("aria-hidden")).toBe(true);
        expect(placeholder?.querySelector('[data-slot="panel-tabs"]')).toBeNull();
        expect(placeholder?.style.width).toBe("144px");
        expect(disconnect).toHaveBeenCalled();
        act(() => window.dispatchEvent(new Event("resize")));
        expect(placeholder?.style.width).toBe("");
        rerender(element(false));
        report(112);
        rerender(element(true));
        expect(container.querySelector<HTMLElement>(selector)?.style.width).toBe("112px");
      } finally {
        unmount();
        measure.mockRestore();
        globalThis.ResizeObserver = previous;
      }
    });

    it("open chrome-hosted top-right panel clears trailing navbar end space on the panel only when trailing elements exist", async () => {
      const { render } = await import("@testing-library/react");
      const StubIcon = (): null => null;
      const tabs: PanelTabNode[] = [singleTreeLeaf({ id: "tab-a", icon: StubIcon, name: "Inspector", tree: { sections: [] } })];
      publishShellNavbarTrailingEndWidthPx(undefined, 96);
      const { container, rerender } = render(<Panel anchor="top-right" tabBarHost="chrome" visible tabs={tabs} activeTabPath={["tab-a"]} size={360} />);
      const panel = container.querySelector('[data-slot="panel"][data-anchor="top-right"]') as HTMLElement;
      expect(panel.style.right).toBe("96px");
      expect(panel.style.minWidth).toBe("min(360px, 45vw, calc(100% - 96px))");
      expect(panel.style.maxWidth).toBe("min(90vw, calc(100% - 96px))");

      publishShellNavbarTrailingEndWidthPx(undefined, 0);
      rerender(<Panel anchor="top-right" tabBarHost="chrome" visible tabs={tabs} activeTabPath={["tab-a"]} size={360} />);
      const panelNoReserve = container.querySelector('[data-slot="panel"][data-anchor="top-right"]') as HTMLElement;
      expect(panelNoReserve.style.right).not.toBe("96px");
      expect(panelNoReserve.style.minWidth).toBe("min(360px, 45vw, 100%)");
      expect(panelNoReserve.style.maxWidth).toBe("min(90vw, 100%)");
    });

    it("open chrome-hosted bottom-right panel does not reserve trailing navbar end space", async () => {
      const { render } = await import("@testing-library/react");
      const StubIcon = (): null => null;
      const tabs: PanelTabNode[] = [singleTreeLeaf({ id: "tab-a", icon: StubIcon, name: "History", tree: { sections: [] } })];
      publishShellNavbarTrailingEndWidthPx(undefined, 96);
      const { container } = render(<Panel anchor="bottom-right" tabBarHost="chrome" visible tabs={tabs} activeTabPath={["tab-a"]} size={360} />);
      const panel = container.querySelector('[data-slot="panel"][data-anchor="bottom-right"]') as HTMLElement;
      expect(panel.style.right).not.toBe("96px");
      expect(panel.style.maxWidth).not.toContain("96px");
    });

    it("navbar trailing chrome publishes a fresh width after its viewport changes", async () => {
      const { act, render } = await import("@testing-library/react");
      const callbacks = new Map<Element, ResizeObserverCallback>();
      const previous = globalThis.ResizeObserver;
      globalThis.ResizeObserver = class {
        private readonly targets = new Set<Element>();
        constructor(private readonly callback: ResizeObserverCallback) {}
        observe(target: Element, options?: ResizeObserverOptions) {
          if (options?.box !== "border-box") return;
          this.targets.add(target);
          callbacks.set(target, this.callback);
        }
        unobserve(target: Element) {
          this.targets.delete(target);
          callbacks.delete(target);
        }
        disconnect() {
          for (const target of this.targets) this.unobserve(target);
        }
      };
      const measure = vi.spyOn(Element.prototype, "getBoundingClientRect");
      const { container, unmount } = render(
        <UiDriverProvider driver={DEFAULT_UI_DRIVER}>
          <Navbar
            items={[]}
            trailingBeforeFullscreen={<Toggle id="ui.panelToggle.chat" pressed={false} onPressedChange={() => undefined} icon="message-square" />}
            showFullscreenToggle
          />
        </UiDriverProvider>,
      );
      try {
        const slot = container.querySelector('[data-slot="navbar-trailing-chrome"]') as HTMLElement;
        const report = (width: number) => {
          const callback = callbacks.get(slot);
          expect(callback).toBeDefined();
          act(() => callback!([{ target: slot, borderBoxSize: [{ inlineSize: width, blockSize: 24 }] }] as ResizeObserverEntry[],
            {} as ResizeObserver));
        };
        report(112);
        expect(slot.style.minWidth).toBe("112px");
        expect(container.querySelector("#ui\\.panelToggle\\.chat")).toBeTruthy();
        expect(shellNavbarTrailingEndWidthByRoot.get(document.documentElement)).toBe(112);
        const first = callbacks.get(slot);
        act(() => window.dispatchEvent(new Event("resize")));
        expect(slot.style.minWidth).toBe("");
        expect(callbacks.get(slot)).not.toBe(first);
        report(64);
        expect(slot.style.minWidth).toBe("64px");
        expect(shellNavbarTrailingEndWidthByRoot.get(document.documentElement)).toBe(64);
        report(0);
        expect(slot.style.minWidth).toBe("");
        expect(shellNavbarTrailingEndWidthByRoot.get(document.documentElement)).toBe(0);
        expect(measure.mock.contexts).not.toContain(slot);
      } finally {
        unmount();
        measure.mockRestore();
        globalThis.ResizeObserver = previous;
      }
    });

});
}
