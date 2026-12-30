import { afterEach, expect, it } from "vitest";
import { cleanup, render } from "@testing-library/react";
import { historyActionVerbV1, HistoryBodyScopeContext, HistoryShortcutSettingsContext, useHistoryShortcutV1 } from "../../🧱️elements/🛠️ShellHelpers/🌳️tree-windows/history-shortcuts";
import rows from "./history.json";

afterEach(cleanup);

function Button({ scope, action }: { scope: string; action: string }) {
  const record: Parameters<typeof useHistoryShortcutV1>[0] = { bindings: [{ trigger: "activate", action: { scope, name: action, version: 1 }, args: null, capability: null }] };
  const keys = useHistoryShortcutV1(record);
  return <button data-verb={historyActionVerbV1(record, "drawing")} aria-keyshortcuts={keys === undefined ? "authored" : keys ?? undefined} />;
}

it("updates the history shortcut only inside the owning program's history panel", () => {
  const view = render(<div />);
  for (const row of rows) {
    view.rerender(<HistoryShortcutSettingsContext.Provider value={{ controllerId: "drawing", overrides: { [row.action]: row.keys } }}>
      <HistoryBodyScopeContext.Provider value={row.panel}>
        <Button scope={row.scope} action={row.action} />
      </HistoryBodyScopeContext.Provider>
    </HistoryShortcutSettingsContext.Provider>);
    expect(view.getByRole("button").getAttribute("data-verb")).toBe(row.verb);
    expect(view.getByRole("button").getAttribute("aria-keyshortcuts")).toBe(row.expected);
  }
});
