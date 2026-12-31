/** 🧪️ One keyboard-only journey through the React raster editor: pick a tool, change its size, paint a stroke, select a layer,
 * change its opacity, open the Image tab and undo. The neutral case is `🧫️fixtures/⌨️raster-keyboard-journey/🔣️.json`; keys and
 * focus moves are minted by `@testing-library/user-event`, and no pointer event may occur. */
// @vitest-environment jsdom
import { readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { useEffect, useMemo, useRef, useState } from "react";
import userEvent from "@testing-library/user-event";
import { act, cleanup, render, waitFor } from "@semio-tech/ui-react/test";
import { FlowProvider } from "@semio-tech/ui-react";
import { afterEach, describe, expect, it, vi } from "vitest";
import { PanelTabBar, singleTreeLeaf } from "../../../../../../../🔨️modules/🖱️ui/🧱️elements/🧭️PanelTabBar/🟦️.tsx";
import { PixelEditingOverlay } from "../../🧱️elements/🖌️Paint2dHost/✍️editing/🟦️.tsx";
import { UiNodeView } from "../../🧱️elements/🗣️Interpreter/🧱️node-tree/🟦️.tsx";
import { UiDocumentStore } from "../../🧱️elements/📃️UiDocumentStore/🟦️.tsx";
import { controlOwnsKeyboardEvent, keyboardEventMatchesChord, resolveToolShortcutIdV1, toolShortcutBlockedByFocus } from "../../🧱️elements/🛠️ShellHelpers/🪟️window-panes/⌨️keyboard-chords/🟦️.ts";
import fixture from "../🧫️fixtures/⌨️raster-keyboard-journey/🔣️.json";

const language = vi.hoisted(() => ({ current: "en" }));
vi.mock("@semio-tech/ui-react", async (original) => ({ ...(await original<typeof import("@semio-tech/ui-react")>()), useTranslation: () => ({ i18n: { resolvedLanguage: language.current } }) }));

type Locale = "en" | "de";
type Guest = { tool: string; brushSize: number; selected: string; opacity: Record<string, number>; history: Record<string, number>[]; strokes: unknown[] };

const repository = resolve(dirname(fileURLToPath(import.meta.url)), "../../../../../../../..");
const editor = resolve(repository, "✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor");
const source = (path: string): string => readFileSync(resolve(editor, path), "utf8");
const imagePanel = JSON.parse(source("📌️panels/🔍️inspection/🧪️tests/🧫️fixtures/🎛️selection/image-panel.json")) as { readonly tab: string; readonly label: Record<Locale, string>; readonly sections: readonly ({ readonly key: string } & Record<Locale, string>)[] };

const style = { variant: "plain", size: "md", density: "standard", tone: "neutral", emphasis: "regular" };
const node = (id: number, key: string, component: Record<string, unknown>, children: readonly number[] = [], bindings: readonly unknown[] = []) => ({ id, key, component, children, bindings, layout: { kind: "leaf", width: "hug", height: "hug" }, style, accessibility: { label: component.label ?? null, description: null, role: null }, activity: "idle", disabled: false, menu: null });
const tree = (id: number, key: string, children: readonly number[]) => node(id, key, { type: "tree", interactionDomain: null }, children);
const section = (id: number, key: string, label: string, children: readonly number[]) => node(id, key, { type: "treeSection", label, defaultOpen: true, headerToolbar: null, window: null }, children);
const item = (id: number, key: string, label: string, extra: Record<string, unknown> = {}, children: readonly number[] = []) => node(id, key, { type: "treeItem", label, description: null, icon: null, defaultOpen: true, draggable: null, dragData: null, dimmed: null, selected: null, window: null, granularity: null, rowActions: [], target: null, ...extra }, children);
const number = (id: number, key: string, label: string, value: number) => ({ ...node(id, key, { type: "input", kind: "number", value: String(value), commit: "blur" }, [], [{ trigger: "commit", action: { name: "patchLayers", scope: "raster", version: 1 }, args: {}, capability: null }]), accessibility: { label, description: null, role: null } });

/** 🧾️ The panel bodies the stand-in guest publishes, in the node shapes of the UI contract. */
const bodies = (guest: Guest, locale: Locale) => ({
  layers: [tree(1, "layers", [2]), section(2, "layers.section", fixture.layersLabel[locale], fixture.document.layers.map((_, index) => 3 + index)), ...fixture.document.layers.map((layer, index) => item(3 + index, `layer.${layer.id}`, layer.name, { selected: guest.selected === layer.id, target: { scope: "raster", version: 1, activation: "selectLayer", args: { layerId: layer.id } } }))],
  inspection: [tree(1, "inspector", [2]), section(2, "inspector.properties", fixture.inspection[locale], [3]), item(3, "inspector.opacity", fixture.opacityLabel[locale], {}, [4]), number(4, "inspector.opacity.input", fixture.opacityLabel[locale], guest.opacity[guest.selected]!)],
  image: [tree(1, "image", imagePanel.sections.map((_, index) => 2 + index)), ...imagePanel.sections.map((entry, index) => section(2 + index, `raster-inspector.${entry.key}`, entry[locale], [2 + imagePanel.sections.length + index])), ...imagePanel.sections.map((entry, index) => item(2 + imagePanel.sections.length + index, `${entry.key}.row`, entry[locale], { target: { scope: "raster", version: 1, activation: "noop", args: null } }))],
});

function Body({ surface, nodes, onIntent }: { readonly surface: string; readonly nodes: readonly unknown[]; readonly onIntent: (intent: any) => void }) {
  const store = useMemo(() => new UiDocumentStore(surface), [surface]);
  const revision = useRef(0);
  const published = useMemo(() => {
    revision.current += 1;
    store.loadSnapshot({ surface, revision: revision.current, root: 1, nodes, layoutEpoch: 0n } as any);
    return revision.current;
  }, [store, surface, nodes]);
  return <UiNodeView key={published} store={store} id={1} context={{ store, onAction: () => {}, onIntent }} />;
}

const Glyph = (): null => null;

/** 🐚️ The shipped tab bar, panel interpreter and canvas overlay around a stand-in for the raster guest and for the shell's
 * keydown listener, which applies the shipped focus guards and chord matchers in the listener's order. */
function Journey({ locale, guestRef }: { readonly locale: Locale; readonly guestRef: { current: Guest } }) {
  const [guest, setGuest] = useState<Guest>(() => ({ tool: "selectLayers", brushSize: fixture.brushSize.before, selected: fixture.document.selected, opacity: Object.fromEntries(fixture.document.layers.map((layer) => [layer.id, 1])), history: [], strokes: [] }));
  const [tab, setTab] = useState<readonly string[]>(["inspection"]);
  guestRef.current = guest;
  const camera = useRef({ x: 0, y: 0, zoom: 1 });
  const container = useRef<HTMLDivElement>(null);
  const tools = useMemo(() => [...source("🎭️modes/✏️edit/🦀️.rs").matchAll(/\("(\w+)", \["[^"]+", "[^"]+"\], "[\w-]+", "([^"]+)"\)/gu)].map((match) => ({ id: match[1]!, keys: match[2]! })), []);
  const undoBinding = useMemo(() => /\.keybinding\("([^"]+)", "undo"\)/u.exec(source("🔌️app-assembly/🦀️.rs"))![1]!, []);
  useEffect(() => {
    const keydown = (event: KeyboardEvent) => {
      if (event.defaultPrevented || controlOwnsKeyboardEvent(event)) return;
      const tool = resolveToolShortcutIdV1(tools, event, toolShortcutBlockedByFocus(event));
      if (tool !== null) {
        event.preventDefault();
        setGuest((held) => ({ ...held, tool }));
        return;
      }
      if (keyboardEventMatchesChord(event, undoBinding)) {
        event.preventDefault();
        setGuest((held) => (held.history.length === 0 ? held : { ...held, opacity: held.history.at(-1)!, history: held.history.slice(0, -1) }));
      }
    };
    window.addEventListener("keydown", keydown);
    return () => window.removeEventListener("keydown", keydown);
  }, [tools, undoBinding]);
  const intent = (sent: any) => {
    const args = sent.args ?? {};
    if (args.layerId) setGuest((held) => ({ ...held, selected: String(args.layerId) }));
    else if (sent.nodeKey === "inspector.opacity.input") setGuest((held) => (Number(sent.input) === held.opacity[held.selected] ? held : { ...held, history: [...held.history, held.opacity], opacity: { ...held.opacity, [held.selected]: Number(sent.input) } }));
  };
  const published = useMemo(() => bodies(guest, locale), [guest, locale]);
  const leaf = (id: "inspection" | "image", name: string) => singleTreeLeaf({ id, icon: Glyph, name, tree: { sections: [] } });
  return (
    <FlowProvider inline="ltr">
      <div className="semio-scope">
        <PanelTabBar variant="panel" tabs={[leaf("inspection", fixture.inspection[locale]), leaf("image", imagePanel.label[locale])]} activePath={tab} onActivePathChange={setTab} />
        <Body surface={`panel-${tab[0]}`} nodes={published[tab[0] as "inspection" | "image"]} onIntent={intent} />
        <Body surface="layers" nodes={published.layers} onIntent={intent} />
        <div ref={container}>
          <PixelEditingOverlay
            documentJson={JSON.stringify({ layers: fixture.document.layers.map((layer) => ({ kind: "pixel", id: layer.id, width: fixture.document.width, height: fixture.document.height })) })}
            assetsJson="{}" assetExtentsJson="{}" selectionJson={JSON.stringify([guest.selected])} activeUtility={guest.tool} brushSize={guest.brushSize} brushOpacity={1} brushColor="#000000" paintTarget="pixels" maskValue={255}
            camera={camera} container={container} onWheel={() => {}} onCameraChange={() => {}}
            dispatch={(action, args) => {
              if (action === "setBrushSize") setGuest((held) => ({ ...held, brushSize: Number(args!.value) }));
              if (action === "paintStroke") setGuest((held) => ({ ...held, strokes: [...held.strokes, args] }));
            }}
          />
        </div>
      </div>
    </FlowProvider>
  );
}

afterEach(() => { cleanup(); vi.restoreAllMocks(); vi.unstubAllGlobals(); });

describe("⌨️ raster editor by keyboard alone", () => {
  for (const locale of ["en", "de"] as const) {
    it(`paints, edits a layer, opens the image tab and undoes (${locale})`, async () => {
      language.current = locale;
      vi.stubGlobal("IS_REACT_ACT_ENVIRONMENT", true);
      vi.stubGlobal("ResizeObserver", class { observe() {} unobserve() {} disconnect() {} });
      vi.spyOn(HTMLCanvasElement.prototype, "getContext").mockReturnValue(null);
      HTMLElement.prototype.scrollIntoView = () => {};
      const pointers: string[] = [];
      for (const type of ["pointerdown", "mousedown"]) document.addEventListener(type, () => pointers.push(type), true);
      const user = userEvent.setup();
      const guest = { current: undefined as unknown as Guest };
      const view = render(<Journey locale={locale} guestRef={guest} />);
      const imageNodes = bodies(guest.current, locale).image;
      expect(new Set(imageNodes.map(node => node.id)).size).toBe(imageNodes.length);
      const press = (keys: string) => act(() => user.keyboard(keys));
      const tabTo = async (what: string, found: (element: Element) => boolean) => {
        for (let step = 0; step < 40; step += 1) {
          await act(() => user.tab());
          if (document.activeElement && found(document.activeElement)) return document.activeElement as HTMLElement;
        }
        throw new Error(`Tab never reaches ${what}`);
      };
      const tabButton = (name: string) => (element: Element) => element.tagName === "BUTTON" && element.hasAttribute("data-tab-id") && element.textContent!.includes(name);

      await press(fixture.tool.key);
      expect(guest.current.tool).toBe(fixture.tool.id);

      await tabTo("the canvas", (element) => element.getAttribute("role") === "application");
      await press(fixture.brushSize.key);
      expect(guest.current.brushSize).toBe(fixture.brushSize.after);

      await press(fixture.stroke.keys);
      await waitFor(() => expect(guest.current.strokes).toHaveLength(1));
      expect(guest.current.strokes[0]).toMatchObject({ layerId: fixture.stroke.layerId, tool: fixture.stroke.tool, xs: fixture.stroke.xs, ys: fixture.stroke.ys });

      await tabTo("the layer tree", (element) => element.getAttribute("role") === "treeitem" && element.closest('[role="tree"]')!.textContent!.includes(fixture.layersLabel[locale]));
      for (let step = 0; step < 4 && !document.activeElement!.textContent!.startsWith("Top"); step += 1) await press("{ArrowDown}");
      await press("{Enter}");
      expect(guest.current.selected).toBe(fixture.opacity.layerId);

      const opacity = () => view.getByRole("spinbutton", { name: fixture.opacityLabel[locale] }) as HTMLInputElement;
      await tabTo("the opacity field", (element) => element === opacity());
      await press(`{Control>}a{/Control}${fixture.opacity.typed}{Enter}`);
      await waitFor(() => expect(guest.current.opacity[fixture.opacity.layerId]).toBe(fixture.opacity.value));

      await tabTo("the Image tab", tabButton(imagePanel.label[locale]));
      await press("{Enter}");
      for (const entry of imagePanel.sections) expect(view.container.textContent).toContain(entry[locale]);
      await tabTo("the first row of the image panel", (element) => element.getAttribute("role") === "treeitem" && element.closest('[role="tree"]')!.textContent!.includes(imagePanel.sections[0]![locale]));
      expect(guest.current.selected).toBe(fixture.opacity.layerId);

      await press(fixture.undo.keys);
      await waitFor(() => expect(guest.current.opacity[fixture.opacity.layerId]).toBe(fixture.opacity.before));
      expect(guest.current.strokes).toHaveLength(1);
      expect(pointers).toEqual([]);
    });
  }
});
