/** ⌨️ The interpreted input kinds, the file answer field and the unselected segmented choice, driven through the real
 * document store: the DOM the person gets and the intents the guest receives, with `@testing-library/user-event` as the
 * third-party oracle of what typing and arrow keys do, over the shared `🧫️input-constraints` fixture. */
import userEvent from "@testing-library/user-event";
import coordinates from "./coordinate-commit.json" with { type: "json" };
import { hexColourV1 } from "../../🎨️hex-field/🟦️.tsx";
import hexColours from "../../🎨️hex-field/🧪️tests/🧫️fixtures/🔣️.json" with { type: "json" };
import fixture from "../../../../../../../../../🔨️modules/🖱️ui/🧬️contract/🧪️tests/🧫️fixtures/🧫️input-constraints/🔣️.json" with { type: "json" };

type TestSource = { readonly url: string };

export async function registerInputKindTests(vitest: NonNullable<ImportMeta["vitest"]>, dependencies: Pick<typeof import("../../../📃️UiDocumentStore/🟦️.tsx"), "UiDocumentStore"> & Pick<typeof import("../../🧱️node-tree/🟦️.tsx"), "UiNodeView">, _source: TestSource): Promise<void> {
  const { UiDocumentStore, UiNodeView } = dependencies;
  type UiIntent = import("@semio-tech/framework-manifest/ui-contract-and-canvas-types").UiIntent;
  type UiNodeRecord = import("@semio-tech/framework-manifest/ui-contract-and-canvas-types").UiNodeRecord;

  const { describe, expect, it } = vitest;
  const BASE = { layout: { kind: "leaf", width: "hug", height: "hug" }, style: { variant: "plain", size: "md", density: "standard", tone: "neutral", emphasis: "regular" }, activity: "idle", disabled: false, transition: null, menu: null, children: [] };

  const record = (component: object, trigger: "change" | "commit"): UiNodeRecord =>
    ({ ...BASE, id: 0, key: "field", component, accessibility: { label: "Answer", description: null, live: "off", shortcut: null, hidden: false }, bindings: [{ trigger, action: "setValue", args: null, capability: null }] }) as unknown as UiNodeRecord;
  const input = (kind: string, extra: object = {}, trigger: "change" | "commit" = "commit") => record({ type: "input", kind, value: "", placeholder: null, commit: trigger === "commit" ? "blur" : null, accept: null, min: null, max: null, step: null, precision: null, snaps: [], ...extra }, trigger);

  async function mount(node: UiNodeRecord) {
    const { render } = await import("@semio-tech/ui-react/test");
    const store = new UiDocumentStore("input-kind-law");
    store.loadSnapshot({ surface: "input-kind-law", revision: 0, root: 0, nodes: [node], layoutEpoch: 0n });
    const intents: UiIntent[] = [];
    const view = render(<UiNodeView store={store} id={0} context={{ store, onAction: () => {}, onIntent: (intent) => void intents.push(intent) }} />);
    return { view, received: () => intents.map((intent) => intent.input) };
  }

  describe("⌨️ interpreted input kinds", () => {
    it("moves focus to a text the guest marks, once per token", async () => {
      const title = (token: string, value: string) => ({ ...BASE, id: 0, key: "title", component: { type: "text", value, emphasize: true, dataAttributes: { focusToken: token } }, accessibility: { label: null, description: null, live: "off", shortcut: null, hidden: false }, bindings: [] }) as unknown as UiNodeRecord;
      const { view } = await mount(title("step-1", "Page one"));
      const node = view.getByText("Page one");
      expect(document.activeElement).toBe(node);
      expect(node.getAttribute("tabindex")).toBe("-1");
    });
    it("renders each input kind with its matching control", async () => {
      const types: Record<string, string> = { text: "text", number: "text", date: "date", color: "text", file: "file", email: "email", url: "url", tel: "tel", time: "time", dateTime: "datetime-local" };
      for (const kind of fixture.kinds) {
        const { view } = await mount(input(kind));
        if (kind === "color") expect(view.container.querySelector('[data-slot="colour-picker"][aria-haspopup="dialog"]')).not.toBeNull();
        const element = view.container.querySelector<HTMLInputElement>("input, textarea")!;
        expect([kind, element.tagName === "TEXTAREA" ? "longText" : element.type]).toEqual([kind, kind === "longText" ? "longText" : types[kind]]);
        view.unmount();
      }
    });

    it("sends a typed colour although swatches beside the field run the same command", async () => {
      const { render, fireEvent } = await import("@semio-tech/ui-react/test");
      const colour = (id: number, value: string, commit: string) => ({ ...input("color", { value, commit }), id, key: `colour-${id}`, accessibility: { ...input("color").accessibility, label: `Fill ${value}` } });
      const store = new UiDocumentStore("swatch-draft-law");
      store.loadSnapshot({ surface: "swatch-draft-law", revision: 0, root: 0, nodes: [colour(0, "#33b3a6", "blur"), colour(1, "#1a2633", "swatch")], layoutEpoch: 0n });
      const intents: UiIntent[] = [];
      const context = { store, onAction: () => {}, onIntent: (intent: UiIntent) => void intents.push(intent) };
      const view = render(<><UiNodeView store={store} id={0} context={context} /><UiNodeView store={store} id={1} context={context} /></>);
      const field = view.container.querySelector<HTMLInputElement>("input")!;
      expect(field.value).toBe("#33b3a6");
      fireEvent.focus(field);
      fireEvent.change(field, { target: { value: "#1f77e0" } });
      fireEvent.blur(field);
      expect(intents.map((intent) => intent.input)).toEqual(["#1f77e0"]);
      expect(view.container.querySelector('[role="alert"]')).toBeNull();
      view.unmount();
    });

    it("reads typed hex colours as the fixture says, like the platform reads the same digits", async () => {
      for (const row of hexColours) {
        expect([row.typed, hexColourV1(row.typed)]).toEqual([row.typed, row.colour]);
        if (row.colour === null) continue;
        const platform = document.createElement("span");
        platform.style.color = `#${row.typed.trim().replace("#", "")}`;
        const own = document.createElement("span");
        own.style.color = row.colour;
        expect(own.style.color).toBe(platform.style.color);
      }
    });

    it("commits a typed hex colour once on Enter and leaving, restores on Escape, and keeps the colour when the text is none", async () => {
      const { render, fireEvent } = await import("@semio-tech/ui-react/test");
      const store = new UiDocumentStore("hex-field-law");
      store.loadSnapshot({ surface: "hex-field-law", revision: 0, root: 0, nodes: [input("color", { value: "#33b3a6" })], layoutEpoch: 0n });
      const intents: UiIntent[] = [];
      const view = render(<UiNodeView store={store} id={0} context={{ store, onAction: () => {}, onIntent: (intent: UiIntent) => void intents.push(intent) }} />);
      const hex = view.container.querySelector<HTMLInputElement>('input[type="text"]')!;
      const type = (value: string) => fireEvent.change(hex, { target: { value } });
      type("nonsense");
      fireEvent.keyDown(hex, { key: "Enter" });
      expect(view.container.querySelector('[role="alert"]')).not.toBeNull();
      fireEvent.keyDown(hex, { key: "Escape" });
      expect([hex.value, view.container.querySelector('[role="alert"]')]).toEqual(["#33b3a6", null]);
      type("  1F77E0 ");
      fireEvent.keyDown(hex, { key: "Enter" });
      fireEvent.blur(hex);
      expect(intents.map((intent) => intent.input)).toEqual(["#1f77e0"]);
      view.unmount();
    });

    it("keeps exact authored number text while preserving the number input", async () => {
      const { fireEvent, waitFor } = await import("@semio-tech/ui-react/test");
      const { view, received } = await mount(input("number", { commit: "numberText" }, "change"));
      const field = view.container.querySelector<HTMLInputElement>('input[inputmode="decimal"]')!;
      fireEvent.input(field, { target: { value: "9007199254740993" } });
      expect(field.value).toBe("9007199254740993");
      fireEvent.blur(field);
      await waitFor(() => expect(received().at(-1)).toMatchObject({ value: "9007199254740993" }));
      view.unmount();
      const normal = await mount(input("number", {}, "change"));
      const standard = normal.view.container.querySelector<HTMLInputElement>('input[inputmode="decimal"]')!;
      fireEvent.input(standard, { target: { value: "42" } });
      fireEvent.blur(standard);
      await waitFor(() => expect(normal.received().at(-1)).toMatchObject({ value: 42 }));
      normal.view.unmount();
    });

    it("restores exact number text when a control mounts again", async () => {
      const restored = await mount(input("number", { commit: "numberText", value: "9007199254740993" }, "change"));
      const field = restored.view.container.querySelector<HTMLInputElement>('input[inputmode="decimal"]')!;
      expect(field.value).toBe("9007199254740993");
      restored.view.unmount();
      const reopened = await mount(input("number", { commit: "numberText", value: "9007199254740993" }, "change"));
      expect(reopened.view.container.querySelector<HTMLInputElement>('input[inputmode="decimal"]')!.value).toBe("9007199254740993");
      reopened.view.unmount();
    });

    it("sends an empty numeric text when a filled field is cleared", async () => {
      const { fireEvent, waitFor } = await import("@semio-tech/ui-react/test");
      const { view, received } = await mount(input("number", { commit: "numberText", value: "42" }, "change"));
      const field = view.container.querySelector<HTMLInputElement>('input[inputmode="decimal"]')!;
      fireEvent.input(field, { target: { value: "" } });
      fireEvent.blur(field);
      await waitFor(() => expect(received().at(-1)).toMatchObject({ value: "" }));
      view.unmount();
      const normal = await mount(input("number", { value: "42" }, "change"));
      const standard = normal.view.container.querySelector<HTMLInputElement>('input[inputmode="decimal"]')!;
      fireEvent.input(standard, { target: { value: "" } });
      fireEvent.blur(standard);
      expect(normal.received()).toEqual([]);
      normal.view.unmount();
    });

    it("writes a number with the decimal mark of the app language and reads either mark", async () => {
      const { fireEvent, waitFor } = await import("@semio-tech/ui-react/test");
      const { setUiLocale } = await import("@semio-tech/ui-react");
      try {
        for (const [language, shown] of [["en", "0.373"], ["de", "0,373"]] as const) {
          await setUiLocale(language);
          const { view, received } = await mount(input("number", { value: "0.373" }));
          const field = view.getByRole("spinbutton") as HTMLInputElement;
          expect([language, field.value]).toEqual([language, new Intl.NumberFormat(language, { maximumFractionDigits: 3 }).format(0.373)]);
          expect(field.value).toBe(shown);
          fireEvent.change(field, { target: { value: "0,5" } });
          fireEvent.keyDown(field, { key: "Enter" });
          await waitFor(() => expect(received().at(-1)).toBe(0.5));
          view.unmount();
        }
      } finally {
        await setUiLocale("en");
      }
    });

    it("keeps a bounded field within its length of Unicode scalar values", async () => {
      const user = userEvent.setup();
      const { view, received } = await mount(input("text", { maxLength: 2 }));
      const field = view.container.querySelector("input")!;
      await user.type(field, "🧊🧊🧊");
      expect(field.value).toBe("🧊🧊");
      await user.tab();
      expect(received()).toEqual(["🧊🧊"]);
      view.unmount();
    });

    it("shows a long number rounded at rest and whole on focus, and sends nothing when nothing was changed", async () => {
      const user = userEvent.setup();
      const { view, received } = await mount(input("number", { value: "89.62300812743823" }));
      const field = view.container.querySelector("input")!;
      expect(field.value).toBe("89.623");
      await user.click(field);
      expect(field.value).toBe("89.62300812743823");
      await user.tab();
      expect(received()).toEqual([]);
      expect(field.value).toBe("89.623");
      view.unmount();
    });

    it("preserves precise camera and cut coordinates when an unscaled number commits on blur", async () => {
      const { waitFor } = await import("@semio-tech/ui-react/test");
      const user = userEvent.setup();
      for (const row of coordinates.cases) {
        const { view, received } = await mount(input("number", { value: row.initial }));
        const field = view.getByRole("spinbutton") as HTMLInputElement;
        await user.click(field);
        expect(field.value).toBe(row.initial);
        await user.clear(field);
        await user.type(field, row.edit);
        expect(field.value).toBe(row.edit);
        await user.tab();
        await waitFor(() => expect(received()).toEqual([Number(row.published)]));
        view.unmount();

        const published = await mount(input("number", { value: String(received()[0]) }));
        const reopened = published.view.getByRole("spinbutton") as HTMLInputElement;
        expect(reopened.getAttribute("aria-valuenow")).toBe(row.published);
        expect(reopened.value).toBe(row.idle);
        await user.click(reopened);
        expect(reopened.value).toBe(row.published);
        published.view.unmount();
      }
    });

    it("sends a picked file as its envelope, shows the bound, and refuses an oversized one visibly", async () => {
      const user = userEvent.setup();
      const { waitFor } = await import("@semio-tech/ui-react/test");
      const { view, received } = await mount(input("file", { maxBytes: 4 }, "change"));
      const picker = view.container.querySelector<HTMLInputElement>('input[type="file"]')!;
      const hint = view.container.querySelector(`[id="${picker.getAttribute("aria-describedby")!.split(" ")[0]!}"]`);
      expect(hint?.textContent).toContain("KiB");
      await user.upload(picker, new File(["abcd"], "a.txt", { type: "text/plain" }));
      await waitFor(() => expect(received()).toHaveLength(1));
      expect(received()[0]).toEqual({ payload: btoa("abcd"), name: "a.txt", chunk: 0, chunkCount: 1, mediaType: "text/plain", size: 4 });
      await user.upload(picker, new File(["abcde"], "big.txt", { type: "text/plain" }));
      await waitFor(() => expect(view.container.querySelector('[role="alert"]')?.textContent).toContain("big.txt"));
      expect(received()).toHaveLength(1);
      expect(picker.getAttribute("aria-invalid")).toBe("true");
      view.unmount();
    });

    it("starts a segmented choice unselected, names its options and moves the choice with both arrow axes", async () => {
      const user = userEvent.setup();
      const { view, received } = await mount(record({ type: "select", value: "", items: ["1", "2", "3"].map((value) => ({ value, label: `Star ${value}` })), placeholder: null, appearance: "segmented" }, "change"));
      const radios = [...view.container.querySelectorAll<HTMLElement>('[role="radio"]')];
      expect(view.container.querySelector('[role="radiogroup"]')?.getAttribute("aria-label")).toBe("Answer");
      expect(radios.map((radio) => radio.getAttribute("aria-checked"))).toEqual(["false", "false", "false"]);
      expect(radios.map((radio) => radio.getAttribute("aria-label") ?? radio.textContent)).toEqual(["Star 1", "Star 2", "Star 3"]);
      expect(radios.map((radio) => radio.tabIndex)).toEqual([0, -1, -1]);
      await user.tab();
      await user.keyboard("{ArrowDown}");
      await user.keyboard("{ArrowRight}");
      expect(received()).toEqual(["2", "3"]);
      view.unmount();
    });
  });
}
