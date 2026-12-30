
import { createElement } from "react";
import { afterEach, expect, it, vi } from "vitest";
import { cleanup, fireEvent, render } from "@semio-tech/ui-react/test";
import { Tree, createShellScope, ShellScopeProvider, disposeShellI18nInstance } from "@semio-tech/ui-react";
import { createMemoryStoragePort } from "@semio-tech/framework";
import { actionSemanticsForKind } from "@semio-tech/framework";
import { buildActionCategoryTree } from "../../🧱️elements/🛠️ShellHelpers/🪟️window-panes/🟦️.tsx";
import { buildCommandCategoryTree, type ResolvedCommand } from "../../🧱️elements/🛠️ShellHelpers/🎛️command-registry/🟦️.tsx";
import { syncShellLabelLocale, type ResolvedActionDefinition } from "../../🧱️elements/🛠️ShellHelpers/🏷️labels/🟦️.tsx";
import { actionStageKey } from "../../🧱️elements/🐚️Shell/🗃️state-shapes/🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json";

const scopes: ReturnType<typeof createShellScope>[] = [];
const renderTree = (sections: Parameters<typeof Tree>[0]["sections"], locale: "en" | "de") => {
  const scope = createShellScope({ storage: createMemoryStoragePort(), initialLocale: locale });
  scopes.push(scope);
  return render(createElement(ShellScopeProvider, { scope, children: createElement(Tree, { sections, sortableSections: false }) }));
};
afterEach(() => { cleanup(); for (const scope of scopes.splice(0)) disposeShellI18nInstance(scope.i18n); });

for (const row of fixture.utilityCases) {
  it(`utility gate ${row.id} preserves reserved staged execution and argument validation`, () => {
    syncShellLabelLocale("en");
    const execute = vi.fn();
    const args = [{ id: "position", label: "Position", schema: { kind: "number" as const, integer: false }, required: true }];
    const action: ResolvedActionDefinition = { id: row.action, label: row.action, kind: "mutation", semantics: actionSemanticsForKind("mutation"), inPalette: true, category: "actions", args };
    const sections = buildActionCategoryTree("w", "c", [action], row.action, { [actionStageKey("w", row.action)]: row.staged }, true, vi.fn(), vi.fn(), vi.fn(), execute);
    const { container } = renderTree(sections, "en");
    const button = [...container.querySelectorAll("button")].find((entry) => entry.id.endsWith("execute"))!;
    const rowButton = [...container.querySelectorAll("button[data-slot=tree-label]")].find((entry) => entry.textContent?.startsWith(row.action))!;
    const oracle = document.createElement("button");
    if (row.expectedRowDisabled) oracle.setAttribute("aria-disabled", "true");
    expect(rowButton.closest('[role="treeitem"]')?.getAttribute("aria-disabled")).toBe(oracle.getAttribute("aria-disabled"));
    oracle.removeAttribute("aria-disabled");
    oracle.disabled = row.expectedNativeDisabled;
    if (row.expectedDisabled) oracle.setAttribute("aria-disabled", "true");
    expect([button.disabled, button.getAttribute("aria-disabled")]).toEqual([oracle.disabled, oracle.getAttribute("aria-disabled")]);
    fireEvent.click(button);
    if (row.expectedDisabled) expect(execute).not.toHaveBeenCalled();
    else expect(execute).toHaveBeenCalledExactlyOnceWith({ controllerId: "c", action: row.action, args: row.staged });
  });
}

for (const row of fixture.cases) for (const kind of ["action", "command"] as const) {
  it(`${row.id} ${kind} explains the required arguments without dispatching unavailable execution`, () => {
    syncShellLabelLocale(row.locale as "en" | "de");
    const execute = vi.fn();
    const args = ["depth", "segments"].map((id, index) => ({ id, label: row.labels[index]!, schema: { kind: "number" as const, integer: false }, required: true, ...(row.defaults ? { default: index === 0 ? 3 : 2 } : {}) }));
    const action: ResolvedActionDefinition = { id: "fixture", label: row.locale === "en" ? "Shape" : "Form", iconId: "box", kind: "mutation", semantics: actionSemanticsForKind("mutation"), inPalette: true, category: "actions", args };
    const command: ResolvedCommand = { definition: { ...action, category: "actions", keybindings: [] }, address: { owner: "os", commandId: "fixture" } };
    const sections = kind === "action"
      ? buildActionCategoryTree("w", "c", [action], "fixture", { [actionStageKey("w", "fixture")]: row.staged }, false, vi.fn(), vi.fn(), vi.fn(), execute)
      : buildCommandCategoryTree([command], null, { "os:fixture": row.staged }, execute, vi.fn(), vi.fn(), vi.fn()).sections;
    const { container } = renderTree(sections, row.locale as "en" | "de");
    const button = [...container.querySelectorAll("button")].find((entry) => entry.id.endsWith("execute"))!;
    expect(button).toBeDefined();
    const description = button.getAttribute("aria-describedby");
    expect(description ? document.getElementById(description)?.textContent : null).toBe(row.expectedReason);
    const issue = [...container.querySelectorAll('[role="status"]')].find((item) => item.textContent?.startsWith(row.locale === "de" ? "Diese Felder prüfen:" : "Check these fields:"));
    expect(issue?.textContent.split(": ")[1] ?? null).toBe(row.expectedReason);
    const oracle = document.createElement("button");
    oracle.disabled = false;
    if (row.expectedDisabled) oracle.setAttribute("aria-disabled", "true");
    document.body.append(oracle);
    expect([button.disabled, button.getAttribute("aria-disabled")]).toEqual([oracle.disabled, oracle.getAttribute("aria-disabled")]);
    button.focus();
    expect(document.activeElement).toBe(button);
    fireEvent.click(button);
    expect(execute).toHaveBeenCalledTimes(row.expectedDispatch ? 1 : 0);
    oracle.remove();
  });
}

for (const row of fixture.collectionCases) {
  it(`stages a typed command list for ${row.id}`, () => {
    syncShellLabelLocale("en");
    const execute = vi.fn();
    const command: ResolvedCommand = {
      address: { owner: "os", commandId: "evaluateUnits" },
      definition: {
        id: "evaluateUnits", label: "Evaluate Units", iconId: "box", kind: "view", category: "document",
        semantics: actionSemanticsForKind("view"), keybindings: [], inPalette: true,
        args: [{ id: "units", required: false, label: "Units", schema: { kind: "array", items: { kind: "string", options: [] } },
          ...("defaultUnits" in row ? { default: row.defaultUnits } : {}) }],
      },
    };
    let staged: Record<string, unknown> = {};
    const panel = () => createElement(Tree, {
      sections: buildCommandCategoryTree([command], null, { "os:evaluateUnits": staged }, execute, vi.fn(), (_, id, value) => {
        staged = { ...staged, [id]: value };
      }, vi.fn()).sections,
      sortableSections: false,
    });
    const scope = createShellScope({ storage: createMemoryStoragePort(), initialLocale: "en" });
    scopes.push(scope);
    const scopedPanel = () => createElement(ShellScopeProvider, { scope, children: panel() });
    const { container, rerender } = render(scopedPanel());
    const input = container.querySelector("input")!;
    if (row.text !== "") {
      fireEvent.change(input, { target: { value: row.text } });
      rerender(scopedPanel());
    }
    const button = [...container.querySelectorAll("button")].find((entry) => entry.id.endsWith("execute"))!;
    expect(input.getAttribute("aria-invalid")).toBe(row.invalid ? "true" : null);
    expect(button.getAttribute("aria-disabled")).toBe(row.invalid ? "true" : null);
    fireEvent.click(button);
    if (row.invalid) expect(execute).not.toHaveBeenCalled();
    else {
      expect(execute).toHaveBeenCalledTimes(1);
      expect(execute.mock.calls[0]![0]).toBe(command);
      expect(JSON.parse(JSON.stringify(execute.mock.calls[0]![1]))).toEqual(row.units === undefined ? {} : { units: row.units });
    }
  });
}
