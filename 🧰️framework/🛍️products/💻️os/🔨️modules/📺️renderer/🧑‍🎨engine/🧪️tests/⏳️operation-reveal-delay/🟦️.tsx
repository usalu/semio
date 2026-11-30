/** ⏳️ The operation reveal delay is a persisted local-only user preference: the schema declares its default and range, the shell resolves the stored value against them, and `OperationRevealDelayContext` follows the stored preference live — reduced motion changes nothing. Cases: `🎨️ui-preferences/⏳️operation-reveal-delay/🔣️.json` of the config product, shared with the Rust leaf law. */
import { act, cleanup, render } from "@semio-tech/ui-react/test";
import { createMemoryStoragePort } from "@semio-tech/framework";
import { setOperationRevealDelay } from "@semio-tech/framework/config/mutations";
import { createElement as h, type ReactElement } from "react";
import { afterEach, describe, expect, it } from "vitest";
import { UI_OPERATION_REVEAL_DELAY_V1, UI_PREFERENCE_DATA_CLASSES } from "../../../../../🎚️config/🧬️schema/🟦️.ts";
import uiPreferencesSchema from "../../../../../🎚️config/🧬️schema/🎨️ui-preferences/🔣️.json" with { type: "json" };
import fixture from "../../../../../🎚️config/🧪️tests/🧫️fixtures/🎨️ui-preferences/⏳️operation-reveal-delay/🔣️.json" with { type: "json" };
import { OperationRevealDelayContext } from "../../🧱️elements/🗣️Interpreter/🧷️interpreter-context/🟦️.ts";
import { commitUiPreferencesConfigMutation, readUiPreferences, resolveOperationRevealDelayV1, useOperationRevealDelayV1, type OperationRevealDelayBoundsV1 } from "../../🧱️elements/🎚️UiPreferences/🟦️.ts";
import { useContext } from "../../🧱️elements/⚛️react-port/🟦️.ts";

function Probe(): ReactElement {
  return h("output", { "data-testid": "delay" }, String(useContext(OperationRevealDelayContext)));
}

function Shell({ storage, bounds }: Readonly<{ storage: ReturnType<typeof createMemoryStoragePort>; bounds: OperationRevealDelayBoundsV1 | undefined }>): ReactElement {
  return h(OperationRevealDelayContext.Provider, { value: useOperationRevealDelayV1(storage, bounds) }, h(Probe));
}

const shown = (container: HTMLElement): string => container.querySelector("output")?.textContent ?? "";

afterEach(() => {
  cleanup();
  delete (globalThis as { matchMedia?: unknown }).matchMedia;
});

describe("operation reveal delay preference", () => {
  it("declares its default, range and step in the schema, persisted local-only", () => {
    expect(UI_OPERATION_REVEAL_DELAY_V1).toEqual(fixture.bounds);
    expect(uiPreferencesSchema.properties.operationRevealDelay.default).toBe(fixture.bounds.default);
    expect(UI_PREFERENCE_DATA_CLASSES.operationRevealDelay).toBe("persistedLocalOnly");
  });

  it.each(fixture.resolution)("resolves a stored value: $id", ({ stored, delay }) => {
    expect(resolveOperationRevealDelayV1(UI_OPERATION_REVEAL_DELAY_V1, stored)).toBe(delay);
  });

  it("starts at the schema default and follows every stored change of the preference", () => {
    const storage = createMemoryStoragePort();
    const view = render(h(Shell, { storage, bounds: UI_OPERATION_REVEAL_DELAY_V1 }));
    expect(shown(view.container)).toBe(String(fixture.bounds.default));
    act(() => void commitUiPreferencesConfigMutation(storage, setOperationRevealDelay(300)));
    expect(shown(view.container)).toBe("300");
    act(() => void commitUiPreferencesConfigMutation(storage, setOperationRevealDelay(0)));
    expect(shown(view.container)).toBe("0");
    act(() => void commitUiPreferencesConfigMutation(storage, setOperationRevealDelay(null)));
    expect(shown(view.container)).toBe(String(fixture.bounds.default));
    expect(readUiPreferences(storage).operationRevealDelay).toBeNull();
  });

  it("reads a value stored before the shell mounted", () => {
    const storage = createMemoryStoragePort();
    commitUiPreferencesConfigMutation(storage, setOperationRevealDelay(fixture.reducedMotion.stored));
    expect(shown(render(h(Shell, { storage, bounds: UI_OPERATION_REVEAL_DELAY_V1 })).container)).toBe(String(fixture.reducedMotion.stored));
  });

  it("keeps the delay when the user enables reduced motion", () => {
    (globalThis as { matchMedia?: unknown }).matchMedia = (query: string) => ({ matches: fixture.reducedMotion.prefersReducedMotion && query.includes("prefers-reduced-motion"), addEventListener: () => undefined, removeEventListener: () => undefined });
    const storage = createMemoryStoragePort();
    commitUiPreferencesConfigMutation(storage, setOperationRevealDelay(fixture.reducedMotion.stored));
    expect(shown(render(h(Shell, { storage, bounds: UI_OPERATION_REVEAL_DELAY_V1 })).container)).toBe(String(fixture.reducedMotion.delay));
  });

  it("reveals every operation at once while the host supplies no bounds", () => {
    const storage = createMemoryStoragePort();
    commitUiPreferencesConfigMutation(storage, setOperationRevealDelay(300));
    expect(shown(render(h(Shell, { storage, bounds: undefined })).container)).toBe("0");
  });
});
