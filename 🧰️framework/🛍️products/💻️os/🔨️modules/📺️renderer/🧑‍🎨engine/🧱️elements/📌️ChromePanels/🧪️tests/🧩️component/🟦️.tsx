import { cleanup, fireEvent, render } from "@semio-tech/ui-react/test";
import { afterEach, describe, expect, it, vi } from "vitest";
import { createFrameworkSettingsPanelTab } from "../../🟦️.tsx";
import { createFrameworkDisplayPanelTabs, type DisplayHostApi } from "../../🖥️display-panel/🟦️.tsx";
import { buildSettingsGeneralTree, type SettingsHostApi } from "../../⚙️settings-general/🟦️.tsx";
import { openArtifactWithRoleText, syncShellLabelLocale } from "../../../🛠️ShellHelpers/🏷️labels/🟦️.tsx";
import openWithFixture from "../🧫️fixtures/📂️open-with-sections/🔣️.json";
import { fallbackArtifactPanelTab } from "../../../🏛️ShellHost/📤️document-transfer-tabs/🟠️workbench-left-tabs/🟦️.tsx";
import { ShellProductContext, WHOLE_SHELL_PRODUCT_V1 } from "../../../🏛️ShellHost/🛍️product/🟦️.ts";
import { useSettingsHost } from "../../../🏛️ShellHost/🎨️theme-driver-settings/🛍️settings-and-marketplace-hosts/🟦️.tsx";
import selectorNames from "../🧫️fixtures/🔽️selector-names/🔣️.json";
import { themeAlphaInput, themeContrastBadgeText, themeContrastRatioFormatter, themeNumberInputRow, themeTextInputRow } from "../../🎨️settings-theme/🟦️.tsx";
import { buildSettingsKeybindingsTree, keybindingCaptureStepV1, settingsShortcutRowsV1, useShortcutOverviewKey, type KeybindingCaptureKeyV1 } from "../../⌨️settings-keybindings/🟦️.tsx";
import { buildSettingsDefaultAppsTree, type ConflictsHostApi, type DefaultAppsHostApi } from "../../📱️settings-defaults-and-conflicts/🟦️.tsx";
import shortcutTruth from "../🧫️fixtures/⌨️shortcut-overview/🔣️.json";
import shellShortcuts from "../../../../../../../../../🔨️modules/🛂️manifest/⌨️shortcuts/🔣️shell.json";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import Ajv from "ajv";
import userEvent from "@testing-library/user-event";
import { DEFAULT_UI_DRIVER, Tree, buildKeysByActionId, isElementId, type PanelTabLeaf } from "@semio-tech/ui-react";
import type { Rgba8 } from "@semio-tech/ui-styling";
import type { ReactElement } from "react";
import { inlineTreeControlsFixtureUrl } from "@semio-tech/ui/testing/fixtures";

afterEach(() => {
  cleanup();
  vi.restoreAllMocks();
});

describe("Settings selector names", () => {
  it("uses the current shell distribution's settings visibility", () => {
    const settingsHostRef = { current: null as SettingsHostApi | null };
    const inputs = {
      settingsHostRef, uiLocale: "en", locks: {}, uiDriverList: [DEFAULT_UI_DRIVER],
      uiDriverBase: DEFAULT_UI_DRIVER, uiDriverId: DEFAULT_UI_DRIVER.id, driverSaveLabel: "",
      uiLayout: "desktop", uiAppearance: "system", uiTerminology: "native",
      displayHostRef: { current: null }, defaultAppsHostRef: { current: null }, conflictsHostRef: { current: null },
    } as unknown as Parameters<typeof useSettingsHost>[0];
    function GeneralSettings() {
      useSettingsHost(inputs);
      const { sections } = buildSettingsGeneralTree(settingsHostRef.current!);
      return <Tree sections={sections.map((section) => ({ ...section, defaultOpen: true }))} />;
    }
    const { hidden, kept } = selectorNames.distribution;
    const app = (ids: readonly string[]) => <ShellProductContext.Provider value={{ ...WHOLE_SHELL_PRODUCT_V1, hidden: ids }}><GeneralSettings /></ShellProductContext.Provider>;
    const view = render(app(hidden));
    const present = (id: string) => view.container.querySelector(`[id="${id}"]`) !== null;
    expect(hidden.map(present)).toEqual([false, false]);
    expect(kept.map(present)).toEqual([true, true]);
    view.rerender(app([]));
    expect(hidden.map(present)).toEqual([true, true]);
  });

  it("exposes each visible setting label as its combobox name in both locales", () => {
    try {
      for (const locale of selectorNames.locales) {
        if (locale !== "en" && locale !== "de") throw Error(`Unknown fixture locale ${locale}`);
        syncShellLabelLocale(locale);
        const host = {
          locale, locks: {}, layout: "desktop", appearance: "system", terminology: "native", terminologies: ["native"],
          driverId: "default", drivers: [], driverSaveLabel: "", mergePolicy: "Normal", setMergePolicy: vi.fn(), offers: () => true,
          driver: { labels: "full", labelTier: "normal", drag: "handle", chrome: "hover", gumball: "always", tooltips: "full", hotkeys: "inline" },
        } as unknown as SettingsHostApi;
        const config = buildSettingsGeneralTree(host);
        const view = render(<Tree {...config} sections={config.sections.map((section) => ({ ...section, defaultOpen: true }))} />);
        for (const id of selectorNames.ids) {
          const row = config.sections.flatMap((section) => section.items ?? []).find((item) => item.id === id);
          expect(row, id).toBeDefined();
          expect(view.getByRole("combobox", { name: String(row!.label) })).toHaveProperty("id", id);
        }
        view.unmount();
      }
    } finally {
      syncShellLabelLocale("en");
    }
  });
});

describe("ChromePanels theme inputs", () => {
  it("renders and lazily commits canonical text values", () => {
    const consoleError = vi.spyOn(console, "error").mockImplementation(() => {});
    const commit = vi.fn();
    const row = themeTextInputRow("theme.spacing.compact", "compact", "0.25rem", commit);
    const { getByRole } = render(<>{row.control}</>);
    const input = getByRole("textbox") as HTMLInputElement;
    expect(input.value).toBe("0.25rem");
    fireEvent.change(input, { target: { value: "0.5rem" } });
    fireEvent.blur(input);
    expect(commit).toHaveBeenCalledWith("0.5rem");
    expect(consoleError).not.toHaveBeenCalled();
  });

  it("renders and lazily commits canonical scalar and list numbers", () => {
    const consoleError = vi.spyOn(console, "error").mockImplementation(() => {});
    const commit = vi.fn();
    const row = themeNumberInputRow("theme.metrics.padding", "padding", [1, 2.5], commit);
    const { getByRole } = render(<>{row.control}</>);
    const input = getByRole("textbox") as HTMLInputElement;
    expect(input.value).toBe("1, 2.5");
    fireEvent.change(input, { target: { value: "3, 4.5" } });
    fireEvent.blur(input);
    expect(commit).toHaveBeenCalledWith([3, 4.5]);
    expect(consoleError).not.toHaveBeenCalled();
  });

  it("renders and lazily commits clamped appearance alpha", () => {
    const consoleError = vi.spyOn(console, "error").mockImplementation(() => {});
    const commit = vi.fn();
    const { getByRole } = render(themeAlphaInput("theme.appearance.alpha", 0.25, commit));
    const input = getByRole("textbox") as HTMLInputElement;
    expect(input.value).toBe("0.25");
    fireEvent.change(input, { target: { value: "1.2" } });
    fireEvent.blur(input);
    expect(commit).toHaveBeenCalledWith(1);
    expect(consoleError).not.toHaveBeenCalled();
  });
});

describe("♿️ theme contrast live warning", () => {
  const grade = (value: string) => `grade:${value}`;
  const warning = (options: { readonly ratio: string; readonly minimum: string; readonly counterpart: string }) => `warn ${options.ratio} < ${options.minimum} with ${options.counterpart}`;
  const palette: Record<string, Rgba8> = { base: [255, 255, 255, 255], foreground: [0, 0, 0, 255], mutedForeground: [119, 119, 119, 255], panel: [255, 255, 255, 255], accent: [0, 0, 0, 255], accentForeground: [0, 0, 0, 255], borderNormal: [0, 0, 0, 255] };

  it("prints the measured ratio in the ACTIVE locale's number format — no language is assumed", () => {
    expect(themeContrastRatioFormatter("en")(4.5)).toBe("4.50");
    expect(themeContrastRatioFormatter("de")(4.5)).toBe("4,50");
    expect(themeContrastRatioFormatter("de")(21)).toBe("21,00");
  });

  it("a pair below WCAG AA carries an inline warning naming the other paint of the pair", () => {
    const verdict = themeContrastBadgeText(palette, "mutedForeground", grade, themeContrastRatioFormatter("de"), warning)!;
    expect(verdict.passesBodyText).toBe(false);
    expect(verdict.grade).toBe("aaLarge");
    expect(verdict.counterpart).toBe("base");
    expect(verdict.text).toBe("4,48:1 · grade:aaLarge");
    expect(verdict.warning).toBe("warn 4,48 < 4,50 with base");
  });

  it("measures text against its OWN surface, never text against text, holds a border to its surfaces and says nothing for an unpaired paint", () => {
    const accent = themeContrastBadgeText(palette, "accentForeground", grade, themeContrastRatioFormatter("en"), warning)!;
    expect(accent.counterpart).toBe("accent");
    expect(accent.ratio).toBe(1);
    expect(themeContrastBadgeText(palette, "foreground", grade, themeContrastRatioFormatter("en"), warning)!.counterpart).not.toBe("accentForeground");
    expect(["base", "panel", "muted"]).toContain(themeContrastBadgeText(palette, "borderNormal", grade, themeContrastRatioFormatter("en"), warning)!.counterpart);
    expect(themeContrastBadgeText(palette, "paintInNoPair", grade, themeContrastRatioFormatter("en"), warning)).toBeNull();
  });
});

describe("Inline Tree resolution controls", () => {
  it("keeps both labeled resolution buttons available before selecting the conflict", () => {
    const fixture = JSON.parse(readFileSync(inlineTreeControlsFixtureUrl, "utf8"));
    const resolve = vi.fn();
    const host: ConflictsHostApi = {
      conflicts: [{ id: fixture.conflict.id, kind: { kind: "quarantined", envelopes: [] }, status: "open", messages: [], actors: [], timestamp: { actor: 1, physical_ms: 0, logical: 0 } }],
      locale: "en",
      selectedConflictId: null,
      kindLabel: () => "Quarantined",
      messageText: () => fixture.conflict.message,
      onSelect: vi.fn(),
      onResolve: resolve,
      currentDocumentText: "",
    };
    const panel = createFrameworkSettingsPanelTab(() => null, undefined, () => host);
    const leaf = panel.children.find((child): child is PanelTabLeaf => child.kind === "leaf" && child.id === "framework.settings.conflicts")!;
    const source = leaf.trees[0]!.tree;
    if (!("resolveTree" in source)) throw new Error("the conflicts tab must carry a lazily resolved tree");
    const tree = source.resolveTree() as { sections: { items: { id: string; control: ReactElement; items?: unknown[] }[] }[] };
    const rows = tree.sections[0]!.items;
    expect(rows).toHaveLength(fixture.expected.rowCount);
    expect(rows[0]!.id).toBe(fixture.rowId);
    expect(rows[0]!.items).toBeUndefined();
    const { container } = render(<>{rows[0]!.control}</>);
    const buttons = Array.from(container.querySelectorAll("button"));
    expect(buttons).toHaveLength(fixture.controls.length);
    for (const [index, expected] of fixture.controls.entries()) {
      const button = buttons[index]!;
      expect(button.id).toBe(`${fixture.rowId}.${expected.suffix}`);
      expect(button.textContent).toContain(expected.label);
      fireEvent.click(button);
      expect(resolve).toHaveBeenLastCalledWith(fixture.conflict.id, expected.suffix);
    }
    expect(container.querySelector("[data-shared-border-group]")?.children).toHaveLength(2);
  });
});

describe("Display window taxonomy order", () => {
  it("expands the production bottom-anchored Tree in the neutral top-to-bottom order", () => {
    const engineRoot = join(dirname(fileURLToPath(import.meta.url)), "..", "..", "..", "..");
    const fixture = JSON.parse(readFileSync(join(engineRoot, "🧪️tests/🧫️fixtures", "🪟️window-lifecycle-template-drag", "🔣️.json"), "utf8"));
    const host: DisplayHostApi = {
      dragOwner: {},
      windowKinds: [{ id: fixture.displayResolvedOrder.windowKindId, label: "Puzzle 3D", iconId: "puzzle", surfaceKind: "world-3d" }],
      namedLayouts: [],
      userLayouts: [],
      saveCurrentLayout: vi.fn(),
      applyNamedLayout: vi.fn(),
      deleteUserLayout: vi.fn(),
      layoutSaveLabel: "",
      setLayoutSaveLabel: vi.fn(),
    };
    const leaf = createFrameworkDisplayPanelTabs(() => host).find((tab): tab is PanelTabLeaf => tab.kind === "leaf" && tab.id === "framework.display.windows")!;
    const source = leaf.trees[0]!.tree;
    if (!("resolveTree" in source)) throw new Error("the Display windows tab must resolve its live host lazily");
    const tree = source.resolveTree();
    const mounted = render(<Tree sections={tree.sections} direction={fixture.displayResolvedOrder.direction} />);
    expect(fixture.displayBranchPublication.rules.huggingPanelReflowsBeforePublication).toBe(true);
    const search = mounted.getByRole("searchbox");
    expect(search.closest('[data-slot="tree-search"]')?.hasAttribute("data-shared-border-frame")).toBe(true);
    expect(search.hasAttribute("data-shared-border-cell")).toBe(true);
    fireEvent.change(search, { target: { value: "no-such-display-pane" } });
    expect(mounted.getByRole("status").textContent).not.toBe("");
    fireEvent.keyDown(search, { key: "Escape" });
    fireEvent.keyDown(search, { key: "ArrowDown" });
    expect(document.activeElement).toBe(mounted.getByRole("treeitem", { name: "Puzzle 3D" }));
    for (const label of ["Puzzle 3D", "Parallel", "Axonometric", "Oblique", "Perspective"]) {
      fireEvent.click(mounted.getByRole(label === "Puzzle 3D" ? "treeitem" : "button", { name: label }));
      if (label === "Puzzle 3D") expect(mounted.getByRole("button", { name: "Parallel" })).toBeTruthy();
      if (label === "Parallel") expect(mounted.container.querySelector('[id$=".projection.parallel.orthographic"]')).toBeTruthy();
    }
    const ids = Array.from(mounted.container.querySelectorAll<HTMLElement>('[role="treeitem"]')).map((row) => row.id);
    expect(ids).toEqual([...fixture.displayResolvedOrder.topToBottomIds, tree.sections[0]!.id]);
    expect(ids.filter((id) => !isElementId(id)), "every Display row id is one element id").toEqual([]);
  });
});

/** ⌨️ LAW over `🧫️fixtures/⌨️keybinding-capture/🔣️.json`: a capture waits through the modifiers a chord starts with,
 * records the completed chord in the dispatcher's spelling and ends only on Escape or a chord. Oracle: `user-event`
 * types the same chords on a real focused button, modifiers first, exactly as a hand does (ticket 26/09/23 U5). */
describe("keybinding capture", () => {
  const fixture = JSON.parse(readFileSync(join(dirname(fileURLToPath(import.meta.url)), "../🧫️fixtures/⌨️keybinding-capture/🔣️.json"), "utf8")) as {
    readonly rows: readonly { readonly id: string; readonly keys: readonly Partial<KeybindingCaptureKeyV1>[]; readonly expected: readonly string[] }[];
  };
  const outcome = (step: ReturnType<typeof keybindingCaptureStepV1>): string => (step.kind === "chord" ? `chord:${step.chord}` : step.kind);

  it("waits through every modifier and records the chord the fixture names", () => {
    expect(fixture.rows.length).toBeGreaterThanOrEqual(7);
    for (const row of fixture.rows) {
      const steps = row.keys.map((key) => outcome(keybindingCaptureStepV1({ key: "", ctrlKey: false, metaKey: false, altKey: false, shiftKey: false, ...key })));
      expect(steps, row.id).toEqual(row.expected);
    }
  });

  it("records ⌃⌥K typed by user-event on a focused capture button, modifiers first", async () => {
    const seen: string[] = [];
    const { getByRole } = render(<button type="button" onKeyDown={(event) => seen.push(outcome(keybindingCaptureStepV1(event.nativeEvent)))}>record</button>);
    getByRole("button", { name: "record" }).focus();
    await userEvent.keyboard("{Control>}{Alt>}k{/Alt}{/Control}");
    expect(seen).toEqual(fixture.rows.find((row) => row.id === "ctrl-alt-k")!.expected);
    seen.length = 0;
    await userEvent.keyboard("{Meta>}{Shift>}Z{/Shift}{/Meta}");
    expect(seen).toEqual(fixture.rows.find((row) => row.id === "meta-shift-z")!.expected);
  });
});

/** ⌨️ Settings ▸ Hotkeys names each bound control in the live language: an app action or OS command by the name the host
 * resolves from its manifest label, a shell control by its chrome bundle entry, and only an id nothing names by its
 * humanized segment (the rows used to be humanized ids for everything — "Undo" in a German shell; ticket 26/09/23 U5). */
describe("keybinding row names", () => {
  it("names app actions through the host, shell controls through the chrome bundles, and humanizes only the rest", () => {
    const host = {
      controlKeybindingLabel: (controlId: string) => (controlId === "undo" ? "Rückgängig" : null),
      keybindingCaptureControlId: null,
      shortcuts: { appRows: [{ controlId: "undo", label: { en: "Undo", de: "Undo" }, keys: "mod+z", topic: "edit", scope: "app", yields: false, contexts: [] }], overrides: { "ui.fullscreen.toggle": "mod+ctrl+f", "plugin.frobnicateWidget": "mod+alt+w" }, locale: "en", query: "", setQuery: () => {} },
      setKeybindingCaptureControlId: vi.fn(),
      setKeybindingOverride: vi.fn(),
      resetKeybindingOverride: vi.fn(),
      locks: {},
    } as unknown as SettingsHostApi;
    const panel = createFrameworkSettingsPanelTab(() => host);
    const leaf = panel.children.find((child): child is PanelTabLeaf => child.kind === "leaf" && child.id === "framework.settings.keybindings")!;
    const source = leaf.trees[0]!.tree;
    if (!("resolveTree" in source)) throw new Error("the keybindings tab must carry a lazily resolved tree");
    const rows = (source.resolveTree() as { sections: { items: { id: string; label: string }[] }[] }).sections.slice(1).flatMap((section) => section.items);
    const labels = Object.fromEntries(rows.map((row) => [row.id.slice("framework.settings.keybindings.".length), String(row.label)]));
    expect(labels.undo).toBe("Rückgängig");
    expect(labels["ui.fullscreen.toggle"]).not.toBe("Toggle");
    expect(labels["ui.fullscreen.toggle"]?.length).toBeGreaterThan(0);
    expect(labels["plugin.frobnicateWidget"]).toBe("Frobnicate Widget");
  });
});

const shortcutHost = (query: string, overrides: Record<string, string>, setQuery = vi.fn()) =>
  ({
    controlKeybindingLabel: () => null,
    keybindingCaptureControlId: null,
    shortcuts: {
      appRows: ["group", "ungroup"].map((operation) => ({ controlId: `editSelection:operation=${operation}`, label: { en: `Arrange: ${operation}`, de: `Anordnen: ${operation}` }, keys: operation === "group" ? "mod+g" : "mod+shift+g", topic: "edit" as const, scope: "app" as const, yields: false, contexts: [] })),
      overrides,
      locale: "en",
      query,
      setQuery,
    },
    setKeybindingCaptureControlId: vi.fn(),
    setKeybindingOverride: vi.fn(),
    resetKeybindingOverride: vi.fn(),
    locks: {},
  }) as unknown as SettingsHostApi;

describe("shortcut overview", () => {
  it("lists only what the search matches, under its topic", () => {
    const sections = buildSettingsKeybindingsTree(shortcutHost("ungroup", {})).sections;
    expect(sections.map((section) => section.id)).toEqual(["framework.settings.keybindings.search", "framework.settings.keybindings.edit"]);
    expect(sections[1]!.items!.map((item) => item.id)).toEqual(["framework.settings.keybindings.editSelection:operation=ungroup"]);
  });

  it("reports every keystroke of the search box", () => {
    const setQuery = vi.fn();
    const control = buildSettingsKeybindingsTree(shortcutHost("", {}, setQuery)).sections[0]!.items![0]!.control as ReactElement;
    const { container } = render(control);
    fireEvent.change(container.querySelector("input")!, { target: { value: "gro" } });
    expect(setQuery).toHaveBeenCalledWith("gro");
  });

  it("remaps one argument binding without touching its sibling, and hints follow each binding", () => {
    const rows = settingsShortcutRowsV1(shortcutHost("", { "editSelection:operation=group": "mod+alt+g" }));
    expect(rows.filter((row) => row.scope === "app").map((row) => row.keys)).toEqual(["mod+alt+g", "mod+shift+g"]);
    const hints = buildKeysByActionId([
      { keys: "escape", action: { action: "clearSelection" } },
      { keys: "mod+shift+a", action: { action: "clearSelection" } },
      { keys: "mod+g", action: { action: "editSelection", args: { operation: "group" } } },
    ]);
    expect([hints.get("clearSelection"), hints.get("editSelection:operation=group"), hints.get("editSelection")]).toEqual(["escape,mod+shift+a", "mod+g", undefined]);
  });

  it("opens on ? and stays shut while a text field, the canvas text overlay or an editable element has the key", () => {
    const open = vi.fn();
    const Harness = () => {
      useShortcutOverviewKey(open, {});
      return (
        <>
          <input aria-label="field" />
          <textarea aria-label="overlay" />
          <div role="textbox" aria-label="editable" contentEditable suppressContentEditableWarning tabIndex={0} />
          <div role="application" aria-label="canvas" tabIndex={0} />
        </>
      );
    };
    const { getByRole } = render(<Harness />);
    const press = (name: string, role = "textbox") => fireEvent.keyDown(getByRole(role, { name }), { key: "?", code: "Slash", shiftKey: true });
    for (const name of ["field", "overlay", "editable"]) press(name);
    expect(open).not.toHaveBeenCalled();
    press("canvas", "application");
    expect(open).toHaveBeenCalledTimes(1);
  });
});

describe("Open with… placement", () => {
  const entry = (role: "viewer" | "editor") => (row: (typeof openWithFixture.entries.viewer)[number]) => ({ app: { pluginId: row.pluginId, appId: row.appId }, pluginLabel: row.label, current: row.current, isDefault: row.isDefault, role });
  const hostFor = (focusRole: "viewer" | "editor" | null) => {
    const open = vi.fn();
    const setDefault = vi.fn();
    const clearDefault = vi.fn();
    const host: DefaultAppsHostApi = {
      rows: [],
      locale: "en",
      setDefault,
      clearDefault,
      openWith: { dialect: openWithFixture.dialect, entries: { viewer: openWithFixture.entries.viewer.map(entry("viewer")), editor: openWithFixture.entries.editor.map(entry("editor")) }, focusRole, open },
    };
    return { host, open, setDefault, clearDefault };
  };

  it("labels the viewer and editor palette commands distinctly in every locale", () => {
    for (const [locale, labels] of Object.entries(openWithFixture.commandLabels)) {
      expect(openArtifactWithRoleText("viewer", locale)).toBe(labels.viewer);
      expect(openArtifactWithRoleText("editor", locale)).toBe(labels.editor);
      expect(labels.viewer).not.toBe(labels.editor);
    }
  });

  it("keeps the fallback artifact tab to the artifact tree with its empty hint row", () => {
    const tab = fallbackArtifactPanelTab();
    if (tab.kind !== "leaf") throw new Error("the fallback artifact tab must be a leaf");
    const source = tab.trees[0]!.tree;
    const sections = ("resolveTree" in source ? source.resolveTree() : source).sections;
    expect(tab.id).toBe("framework.panel.artifact");
    expect(sections.map((section) => section.id)).toEqual(["artifact.root"]);
    expect(sections[0]!.items?.map((item) => item.id)).toEqual(["artifact.empty"]);
  });

  it("offers one section per role in the Default apps settings leaf with the focused role expanded", () => {
    for (const fixtureCase of openWithFixture.cases) {
      const { host } = hostFor(fixtureCase.focusRole as "viewer" | "editor" | null);
      const sections = buildSettingsDefaultAppsTree(host).sections;
      expect(sections.map((section) => ({ id: section.id, label: section.label, defaultOpen: section.defaultOpen }))).toEqual(fixtureCase.sections);
    }
  });

  it("opens, pins and unpins from the rows and leaves the current app inert", () => {
    const { host, open, setDefault, clearDefault } = hostFor(null);
    const viewer = buildSettingsDefaultAppsTree(host).sections.find((section) => section.id === "artifact.openWith.viewer")!;
    expect(viewer.items!.map((item) => item.label)).toEqual(openWithFixture.rows);
    expect(viewer.items![0]!.onClick).toBeUndefined();
    (viewer.items![1] as unknown as { onClick: () => void }).onClick();
    expect(open).toHaveBeenCalledWith({ pluginId: "b", appId: "view" }, "viewer");
    const { container } = render(<>{viewer.items!.map((item) => <div key={item.id}>{item.control}</div>)}</>);
    const toggles = Array.from(container.querySelectorAll("button"));
    expect(toggles.map((toggle) => toggle.getAttribute("aria-pressed"))).toEqual(["false", "true"]);
    fireEvent.click(toggles[0]!);
    expect(setDefault).toHaveBeenCalledWith(openWithFixture.dialect, "viewer", { pluginId: "a", appId: "view" });
    fireEvent.click(toggles[1]!);
    expect(clearDefault).toHaveBeenCalledWith(openWithFixture.dialect, "viewer");
  });

  it("reaches every app through the framework settings branch whenever a host is wired", () => {
    const { host } = hostFor(null);
    const settings = createFrameworkSettingsPanelTab(() => null, () => host);
    expect(settings.children.map((child) => child.id)).toContain("framework.settings.default-apps");
  });
});

describe("shortcut overview truth", () => {
  const host = (overrides: Record<string, string>) =>
    ({
      controlKeybindingLabel: () => null,
      keybindingCaptureControlId: null,
      shortcuts: { appRows: shortcutTruth.appRows.map((row) => ({ controlId: row.controlId, label: { en: row.controlId, de: row.controlId }, keys: row.keys, topic: "edit" as const, scope: "app" as const, yields: false, contexts: [] })), overrides, locale: "en", query: "", setQuery: () => {} },
      setKeybindingCaptureControlId: vi.fn(),
      setKeybindingOverride: vi.fn(),
      resetKeybindingOverride: vi.fn(),
      locks: {},
    }) as unknown as SettingsHostApi;

  it("lists for an app only the chords that reach it, so nothing is reported as a conflict that is none", () => {
    const rows = settingsShortcutRowsV1(host({}));
    for (const row of shortcutTruth.appRows) expect(rows.find((entry) => entry.controlId === row.controlId)?.keys).toBe(row.listed);
    const labels = buildSettingsKeybindingsTree(host({})).sections.flatMap((section) => section.items ?? []).map((item) => String(item.label));
    expect(labels.filter((label) => label.includes("(Conflict"))).toEqual([]);
  });

  it("names every shell control by what it does, once, in both languages", () => {
    for (const locale of ["en", "de"] as const) {
      const rows = settingsShortcutRowsV1({ ...host({}), shortcuts: { ...host({}).shortcuts, locale } } as SettingsHostApi);
      const names = shellShortcuts.map((shell) => rows.find((row) => row.controlId === shell.controlId)!.label[locale]);
      expect(new Set(names).size).toBe(shellShortcuts.length);
      for (const name of names) expect(name).not.toMatch(/^(Top|Bottom|Left|Right|Next|Back|Skip|Cancel|Submit|Focus|Close)( (Left|Middle|Right))?$/u);
    }
  });

  it("shows a reset only for a remapped control", () => {
    const { controlId, keys } = shortcutTruth.remapped;
    const item = (overrides: Record<string, string>) => buildSettingsKeybindingsTree(host(overrides)).sections.flatMap((section) => section.items ?? []).find((entry) => entry.id === `framework.settings.keybindings.${controlId}`)!;
    const reset = `[id="framework.settings.keybindings.reset.${controlId}"]`;
    expect(render(item({}).control as ReactElement).container.querySelector(reset)).toBeNull();
    cleanup();
    expect(render(item({ [controlId]: keys }).control as ReactElement).container.querySelector(reset)).not.toBeNull();
  });
});
