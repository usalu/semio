type TestSource = { readonly directory: string; readonly url: string };

/** ♿️ Replays `🖱️ui/🧪️tests/🧫️fixtures/♿️canvas-surface/🔣️.json` against the real {@link WasmCanvas} mounted by React DOM: a labelled canvas is a keyboard focus target (real focus, tab stop, role, accessible name in en and de), an unlabelled one stays out of the tab order. */
export async function registerTests3(vitest: NonNullable<ImportMeta["vitest"]>, dependencies: Pick<typeof import("../../🟦️.tsx"), "WasmCanvas" | "React">, _source: TestSource): Promise<void> {
  const { WasmCanvas, React } = dependencies;
  const { describe, expect, it } = vitest;
  const { createRoot } = await import("react-dom/client");
  const fixture = (await import("../../../../🖱️ui/🧪️tests/🧫️fixtures/♿️canvas-surface/🔣️.json", { with: { type: "json" } })).default as { readonly role: string; readonly tabindex: string; readonly labels: Readonly<Record<string, string>> };
  const session = { attachCanvas: async () => undefined, setSize: () => undefined, renderFrame: () => undefined, syncFromScenePack: () => undefined, setCanvasThemeJson: () => undefined };
  const mount = async (label?: string) => {
    (globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;
    const container = document.createElement("div");
    document.body.appendChild(container);
    const root = createRoot(container);
    await React.act(async () => root.render(React.createElement(WasmCanvas, { sessionFactory: () => session, enablePointer: false, ...(label === undefined ? {} : { label }) })));
    const canvas = container.querySelector("canvas")!;
    return { canvas, dispose: async () => { await React.act(async () => root.unmount()); container.remove(); } };
  };

  describe("WasmCanvas is a keyboard focus target when it carries a label (canvas-surface fixture)", () => {
    for (const [locale, label] of Object.entries(fixture.labels)) {
      it(`${locale}: real focus lands on the canvas and its role and name are announced`, async () => {
        const { canvas, dispose } = await mount(label);
        canvas.focus();
        expect(document.activeElement).toBe(canvas);
        expect(canvas.getAttribute("role")).toBe(fixture.role);
        expect(canvas.getAttribute("tabindex")).toBe(fixture.tabindex);
        expect(canvas.getAttribute("aria-label")).toBe(label);
        expect(canvas.className).toContain("focus-visible:outline-ring");
        await dispose();
      });
    }
    it("an unlabelled canvas is not a tab stop", async () => {
      const { canvas, dispose } = await mount();
      canvas.focus();
      expect(document.activeElement).not.toBe(canvas);
      await dispose();
    });
  });
}
