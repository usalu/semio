/** 🎛️ The shared shell keeps the app identity, state labels and controls in one border row. */
import { JSDOM } from "jsdom";
import { renderToStaticMarkup } from "react-dom/server";
import { ButtonGroup, ButtonGroupItem, Navbar, NavbarExampleSelect } from "@semio-tech/ui-react";
import { expect, it } from "vitest";
import { useBrandState } from "../../🧱️elements/🏛️ShellHost/📋️panel-hosting/🔶️brand/🟦️.tsx";
import { EMPTY_APP_LABELS_OVERLAY } from "../../🧱️elements/🛠️ShellHelpers/🏷️labels/🟦️.tsx";
import cases from "./🔣️.json";

type Scenario = (typeof cases)[number];

function AppNavbar({ mobile, multipleModes, roleSwitcher, role, mode }: Scenario) {
  const modes = [{ id: mode, iconId: "file", label: mode }];
  if (multipleModes) modes.push({ id: "inspect", iconId: "file", label: "Inspect" });
  const app = { id: `s.draw.drawing@1/*#${role}`, role, breadcrumb: ["semio", "drawing"], modes };
  const exampleOptions = [{ id: "demo", label: "Demo", icon: "file" }] as const;
  const { navbarItems } = useBrandState({
    core: {
      mobile,
      mobilePanelTabs: [],
      scope: { storage: null },
      hostMode: true,
      session: { app, viewState: { activeModeId: mode } },
      focusedApp: app,
      locks: {},
      defaults: {},
      appLabelsOverlay: EMPTY_APP_LABELS_OVERLAY,
      uiLocale: "en",
      uiTerminology: "default",
      dock: { anchors: { "top-left": [], "top-middle": [], "top-right": [] } },
      panels: { "top-left": { visible: false }, "top-middle": { visible: false }, "top-right": { visible: false } },
      panelActivePaths: {},
      shownPanelTabIdsRef: { current: new Set<string>() },
      openDocumentSessionsRef: { current: new Map() },
      localCatalog: { documents: [] },
      exampleOptions,
      dispatch: () => {},
      exampleSelectElement: <NavbarExampleSelect key="fixture" id="playground.navbar.fixture" value="demo" commitSequence={42} options={exampleOptions} onValueChange={() => {}} />,
      modeSwitcherElement: multipleModes ? (
        <ButtonGroup key="modes" id="playground.navbar.modes" role="group" aria-label="App mode">
          <ButtonGroupItem icon="file" text="Edit" />
          <ButtonGroupItem icon="file" text="Inspect" />
        </ButtonGroup>
      ) : null,
      roleSwitcherElement: roleSwitcher ? (
        <ButtonGroup key="roles" id="playground.navbar.roles" role="group" aria-label="Surface role">
          <ButtonGroupItem icon="file" text="Editor" />
          <ButtonGroupItem icon="file" text="Viewer" />
        </ButtonGroup>
      ) : null,
    } as unknown as Parameters<typeof useBrandState>[0]["core"],
  });
  return <Navbar items={navbarItems} showFullscreenToggle={false} />;
}

for (const scenario of cases) {
  it(`groups the ${scenario.name} app navbar controls on a shared border`, () => {
    const dom = new JSDOM(renderToStaticMarkup(<AppNavbar {...scenario} />), { url: "https://example.test/" });
    const { document } = dom.window;
    try {
      const controls = scenario.selectors.map((selector) => document.querySelector(selector));
      expect(controls.every(Boolean)).toBe(true);
      if (!scenario.mobile) expect(document.getElementById("playground.navbar.fixture")?.getAttribute("data-commit-sequence")).toBe("42");
      if (scenario.mobile) {
        const band = document.querySelector("[data-slot=navbar-band] > [data-shared-border-group]")!;
        const items = controls.map(control => control?.closest("[data-slot=navbar-item]"));
        expect(items.every(item => item?.parentElement === band)).toBe(true);
        expect(items[0]?.nextElementSibling).toBe(items[1]);
        expect(band.className).not.toMatch(/(?:^| )gap-/);
      } else {
        const row = controls[0]?.closest("[data-shared-border-cells]");
        expect(row).toBeTruthy();
        expect(row?.hasAttribute("data-shared-border-frame")).toBe(false);
        expect(row?.className).not.toMatch(/(?:^| )gap-/);
        expect(Array.from(row?.children ?? [])).toEqual(controls.map((control) => control?.closest("[data-shared-border-cell], [data-shared-border-frame]")));
      }
    } finally {
      dom.window.close();
    }
  });
}
