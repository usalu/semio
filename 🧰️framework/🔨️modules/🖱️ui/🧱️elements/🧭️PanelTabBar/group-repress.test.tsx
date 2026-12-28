import * as React from "react";
import { afterEach, describe, expect, it } from "vitest";
import { cleanup, fireEvent, render } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import keys from "./group-keys.json";
import { Panel } from "../🖼️Panel/🟦️.tsx";
import { singleTreeLeaf, type PanelTabNode } from "./🟦️.tsx";

HTMLElement.prototype.scrollIntoView = () => {};
afterEach(cleanup);

const Stub = (): null => null;
const leaf = (id: string, name: string, label: string) => singleTreeLeaf({ id, icon: Stub, name, tree: { sections: [{ id: `${id}-s`, label, defaultOpen: true, items: [{ id: `${id}-i`, label }] }] } });
const tabs: PanelTabNode[] = [{ kind: "branch", id: "command", icon: Stub, name: "Command", children: [leaf("document", "Document", "Save Drawing"), leaf("transfer", "Transfer", "Export Drawing")] }];

const Host: React.FC<{ closed?: boolean }> = ({ closed = false }) => {
  const [visible, setVisible] = React.useState(!closed);
  const [path, setPath] = React.useState<readonly string[]>(closed ? [] : ["command", "document"]);
  const [memory, setMemory] = React.useState<Readonly<Record<string, string>>>(closed ? {} : { command: "document" });
  return <div className="semio-scope"><Panel anchor="bottom-left" visible={visible} onVisibleChange={setVisible} tabs={tabs} activeTabPath={path} onActiveTabPathChange={setPath} pathMemory={memory} onPathMemoryChange={setMemory} /></div>;
};

const selected = (root: HTMLElement) => [...root.querySelectorAll<HTMLElement>('[role="tab"]')].filter((tab) => tab.getAttribute("aria-selected") === "true").map((tab) => tab.textContent);
const body = (root: HTMLElement) => root.querySelector('[data-slot="panel-content"]')?.textContent ?? "";

describe("🗂️ Panel group tab press", () => {
  it.each(keys)("navigates from $start with $key without folding the selected group", async ({ start, key, target, body: label }) => {
    const user = userEvent.setup();
    const { container, getByRole } = render(<Host />);
    const initial = getByRole("tab", { name: start });
    if (initial.getAttribute("aria-selected") !== "true") await user.click(initial);
    initial.focus();
    await user.keyboard(`{${key}}`);
    const destination = getByRole("tab", { name: target });
    expect(document.activeElement === destination).toBe(true);
    expect(selected(container)).toEqual([target]);
    expect(body(container)).toContain(label);
    expect([...container.querySelectorAll('[role="tab"][tabindex="0"]')]).toEqual([destination]);
  });

  it("keeps a single entry after folding and never submits the surrounding editor form", async () => {
    const user = userEvent.setup();
    let submits = 0;
    const { container, getByRole } = render(<form onSubmit={event => { event.preventDefault(); submits++; }}><Host /></form>);
    await user.click(getByRole("tab", { name: "Transfer" }));
    await user.keyboard("{Enter}");
    expect(submits).toBe(0);
    expect(selected(container)).toEqual([]);
    expect(container.querySelectorAll('[role="tab"][tabindex="0"]')).toHaveLength(1);
    expect(getByRole("button", { name: "Command" }).tabIndex).toBe(0);
  });

  it("keeps the highlighted group and the body in agreement after each press", () => {
    const { container } = render(<Host />);
    const tab = (name: string) => [...container.querySelectorAll<HTMLElement>('[role="tab"]')].find((candidate) => candidate.textContent === name) as HTMLElement;
    expect(selected(container)).toEqual(["Document"]);
    expect(body(container)).toContain("Save Drawing");
    fireEvent.click(tab("Transfer"));
    expect(selected(container)).toEqual(["Transfer"]);
    expect(body(container)).toContain("Export Drawing");
    fireEvent.click(tab("Transfer"));
    expect(selected(container)).toEqual([]);
    expect(body(container)).not.toContain("Export Drawing");
  });

  it("opens a closed branch onto its first leaf, collapses on leaf re-press, and closes on the branch press", () => {
    const { container } = render(<Host closed />);
    const root = () => container.querySelector('button[id="command"]') as HTMLElement;
    expect(container.querySelector('[data-slot="panel-content"]')).toBeNull();
    fireEvent.click(root());
    expect(selected(container)).toEqual(["Document"]);
    expect(body(container)).toContain("Save Drawing");
    const transfer = [...container.querySelectorAll<HTMLElement>('[role="tab"]')].find((tab) => tab.textContent === "Transfer") as HTMLElement;
    fireEvent.click(transfer);
    fireEvent.click(transfer);
    expect(selected(container)).toEqual([]);
    expect(body(container)).toBe("");
    fireEvent.click(root());
    expect(container.querySelector('[data-slot="panel-content"]')).toBeNull();
    fireEvent.click(root());
    expect(selected(container)).toEqual(["Transfer"]);
    expect(body(container)).toContain("Export Drawing");
  });
});
