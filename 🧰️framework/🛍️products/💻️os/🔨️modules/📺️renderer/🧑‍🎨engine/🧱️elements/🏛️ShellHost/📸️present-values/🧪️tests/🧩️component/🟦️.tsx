import { act, fireEvent, render, renderHook } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import { uiI18n } from "@semio-tech/ui-react";
import { createMemoryStoragePort } from "../../../../../../../../../../🔨️modules/🖱️ui/🔨️modules/🗄️storage-port/🟦️.ts";
import { createShellScope, ShellScopeProvider } from "../../../../../../../../../../🔨️modules/🖱️ui/🧱️elements/🐚️ShellScope/🟦️.tsx";
import fixture from "./🔣️.json";
import { buildCommandCategoryTabs, commandAddressKey, type ResolvedCommand } from "../../../../🛠️ShellHelpers/🎛️command-registry/🟦️.tsx";
import { resolveKeybindingIntent } from "../../../../🛠️ShellHelpers/🪟️window-panes/⌨️keyboard-chords/🟦️.ts";
import { presentValueFormsV1, presentValueRequestV1, presentValuesStateV1, useSeededStagedArgsV1, type PresentValueSourceV1 } from "../../🟦️.ts";
import { PresentValuesNoticeV1, PresentValuesProbeV1 } from "../../🪧️notice/🟦️.tsx";

const mount = (source: PresentValueSourceV1, staged: Record<string, Record<string, unknown>> = {}) => {
  const registry = presentValueFormsV1({});
  const view = renderHook(({ typed }) => useSeededStagedArgsV1("command", typed, registry, () => source), { initialProps: { typed: staged } });
  return { registry, view };
};
const answering = (document: () => unknown): PresentValueSourceV1 => ({ owner: "editor", describe: async () => fixture.description, read: async () => document() });

describe("present values of a shown form", () => {
  it("marks the form until the values are there, keeps what was typed and ignores later changes of the document", async () => {
    let document: unknown = fixture.opened;
    const { registry, view } = mount(answering(() => document));
    let hide = () => {};
    act(() => void (hide = registry.show("command", "resize", "resize-output")));
    expect(presentValuesStateV1(view.result.current.resize)).toBe("pending");
    await act(async () => {});
    expect(view.result.current).toEqual({ resize: fixture.opened.output });
    document = fixture.changed;
    view.rerender({ typed: { resize: fixture.typed } });
    await act(async () => {});
    expect(view.result.current).toEqual({ resize: fixture.shown });
    act(() => hide());
    act(() => void registry.show("command", "resize", "resize-output"));
    await act(async () => {});
    expect(view.result.current.resize).toEqual({ ...fixture.changed.output, ...fixture.typed });
  });

  it("leaves a form without sources as it was staged", async () => {
    const staged = {};
    const { registry, view } = mount(answering(() => fixture.opened), staged);
    act(() => void registry.show("command", "solve", "solve"));
    await act(async () => {});
    expect(view.result.current).toBe(staged);
  });

  it("gives up after its patience and takes the declared values only when the person says so", async () => {
    vi.useFakeTimers();
    try {
      const { registry, view } = mount({ owner: "editor", describe: () => new Promise(() => {}), read: async () => undefined });
      act(() => void registry.show("command", "resize", "resize-output"));
      act(() => void vi.advanceTimersByTime(fixture.patienceMs - 1));
      expect(presentValuesStateV1(view.result.current.resize)).toBe("pending");
      act(() => void vi.advanceTimersByTime(1));
      expect(presentValuesStateV1(view.result.current.resize)).toBe("unanswered");
      act(() => registry.declare(presentValueRequestV1(view.result.current.resize)!));
      expect(view.result.current).toEqual({});
    } finally {
      vi.useRealTimers();
    }
  });

  it("holds Execute of a form shown on its own, and its chord, until the values are there", async () => {
    await uiI18n.changeLanguage("en");
    const definition = { id: "resize-output", label: "Resize Output", category: "document", inPalette: true, args: [{ id: "width", label: "Width", schema: { kind: "number" }, required: true, default: 16 }] };
    const lone = { definition, address: { owner: { app: { pluginId: "p", appId: "a" } }, commandId: "resize-output" } } as unknown as ResolvedCommand;
    const key = commandAddressKey(lone.address);
    const executed: unknown[] = [];
    const form = (staged: Record<string, Record<string, unknown>>, owner = "primary") => {
      const tabs = buildCommandCategoryTabs([lone], [{ id: "document", label: "Document" }], { current: null }, { current: staged }, (_address, args) => executed.push(args), () => {}, undefined, owner);
      const leaf = tabs[0] as unknown as { trees: readonly { tree: { resolveTree: () => { sections: readonly { items: readonly { control: { key: string } }[]; actions?: readonly { disabled?: boolean; busy?: boolean; reason?: string; onClick: () => void }[] }[] } } }[] };
      const section = leaf.trees[0]!.tree.resolveTree().sections[0]!;
      return { ...section.actions![0]!, fieldKey: section.items.at(-1)!.control.key };
    };
    const registry = presentValueFormsV1({});
    const view = renderHook(() => useSeededStagedArgsV1("command", {}, registry, () => ({ owner: "editor", describe: () => new Promise(() => {}), read: async () => undefined })));
    act(() => void registry.show("command", key, "resize-output"));
    const waiting = form(view.result.current as Record<string, Record<string, unknown>>);
    expect([waiting.disabled, waiting.busy, waiting.reason]).toEqual([true, true, "Reading the document's values…"]);
    waiting.onClick();
    expect(executed).toEqual([]);
    expect(resolveKeybindingIntent(definition as never, "resize-output", view.result.current[key]!)).toEqual({ kind: "open", actionId: "resize-output" });
    const ready = form({ [key]: { width: 32 } });
    expect(ready.fieldKey).toBe(form({ [key]: { width: 40 } }).fieldKey);
    expect(ready.fieldKey).not.toBe(form({ [key]: { width: 32 } }, "hosted").fieldKey);
    expect([ready.disabled, ready.busy]).toEqual([false, false]);
    ready.onClick();
    expect(executed).toEqual([{ width: 32 }]);
  });

  it.each(["en", "de"] as const)("registers a form that is on screen and speaks %s", async (language) => {
    await uiI18n.changeLanguage(language);
    const scope = createShellScope({ shellId: `present-${language}`, storage: createMemoryStoragePort(), initialLocale: language });
    const view = render(
      <ShellScopeProvider scope={scope}>
        <PresentValuesProbeV1 kind="command" formKey="resize" action="resize-output" />
        <PresentValuesNoticeV1 request={{ serial: 1, owner: "editor", state: "unanswered" }} />
      </ShellScopeProvider>,
    );
    expect(presentValueFormsV1(scope).forms()).toEqual([{ kind: "command", key: "resize", action: "resize-output", serial: 1, count: 1 }]);
    expect(view.getByRole("alert").textContent).toContain(language === "de" ? "Vorgegebene Werte verwenden" : "Use the declared values");
    fireEvent.click(view.getByRole("button"));
    expect(presentValueFormsV1(scope).forms()[0]!.declaredFor).toBe("editor");
    view.unmount();
    expect(presentValueFormsV1(scope).forms()).toEqual([]);
  });
});
