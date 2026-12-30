import * as React from "react";
import { fireEvent, render, waitFor } from "@testing-library/react";
import { expect, it } from "vitest";
import { Panel } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🖼️Panel/🟦️.tsx";
import { createShellScope, ShellScopeProvider } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🐚️ShellScope/🟦️.tsx";
import { createMemoryStoragePort } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🔨️modules/🗄️storage-port/🟦️.ts";

it("opens a real panel by keyboard and closes it from its registered Escape handler", async () => {
  const root = document.createElement("div"); document.body.append(root);
  const scope = createShellScope({ shellId: "panel-keyboard-test", storage: createMemoryStoragePort(), initialLocale: "en" });
  scope.rootRef.current = root;
  const tabs = [{ kind: "branch", id: "command", icon: "layers", name: "Command", order: 0, children: [{ kind: "leaf", id: "document", icon: "layers", name: "Document", order: 0, trees: [] }] }] as unknown as React.ComponentProps<typeof Panel>["tabs"];
  const Host = () => {
    const [visible, setVisible] = React.useState(false), [path, setPath] = React.useState<string[]>([]);
    return <ShellScopeProvider scope={scope}><Panel anchor="bottom-middle" tabs={tabs} visible={visible} onVisibleChange={setVisible} activeTabPath={path} onActiveTabPathChange={setPath} /></ShellScopeProvider>;
  };
  const scroll = Element.prototype.scrollIntoView; Element.prototype.scrollIntoView = () => {};
  const view = render(<Host />, { container: root });
  try {
    const button = root.querySelector<HTMLButtonElement>('[data-panel-visible="false"] button[data-tab-id="command"]')!;
    expect(button).toBeTruthy(); button.focus(); fireEvent.click(button, { detail: 0 });
    await waitFor(() => expect(root.querySelector('[data-panel-visible="true"]')).toBeTruthy());
    await waitFor(() => expect(root.querySelector('[data-panel-visible="true"]')?.contains(document.activeElement)).toBe(true), { timeout: 2000 });
    fireEvent.keyDown(document.activeElement!, { key: "Escape" });
    await waitFor(() => expect(root.querySelector('[data-panel-visible="false"]')).toBeTruthy());
  } finally { view.unmount(); root.remove(); Element.prototype.scrollIntoView = scroll; }
});
