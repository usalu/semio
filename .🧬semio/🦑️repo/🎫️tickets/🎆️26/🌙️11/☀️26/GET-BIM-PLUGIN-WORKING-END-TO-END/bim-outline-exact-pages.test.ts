import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { JSDOM } from "jsdom";
import { exactOutlinePagesAcceptanceV1 } from "./bim-outline-exact-pages.ts";

const pageSize = 64;
const candidateIds = Array.from({ length: 131 }, (_, i) => `authored-${String(i + 1).padStart(3, "0")}`);
const selection = new Set([candidateIds[1]!, candidateIds[70]!]);

function mountedFixture(damage?: (list: HTMLElement, offset: number) => void, windowName = "section", label = "Section") {
  const { window } = new JSDOM('<div role="listbox" aria-label="Section" tabindex="0"></div>');
  const list = window.document.querySelector<HTMLElement>('[role="listbox"]')!;
  list.setAttribute("aria-label", label);
  let offset = 0;
  let pending: number | null = null;
  let settled = 0;
  const keys: string[] = [];
  const render = () => {
    list.replaceChildren();
    list.removeAttribute("aria-busy");
    for (const [index, target] of candidateIds.slice(offset, offset + pageSize).entries()) {
      const row = window.document.createElement("div");
      row.id = "outline-" + target;
      row.setAttribute("role", "option");
      row.setAttribute("data-outline-target", target);
      row.setAttribute("aria-posinset", String(offset + index + 1));
      row.setAttribute("aria-setsize", String(candidateIds.length));
      row.setAttribute("aria-selected", String(selection.has(target)));
      list.append(row);
    }
    list.setAttribute("aria-activedescendant", list.firstElementChild!.id);
    damage?.(list, offset);
  };
  render();
  list.focus();
  const driver = {
    surface: (requestedWindow: string) => {
      expect(requestedWindow).toBe(windowName);
      return { getByRole: (role: string, query: { name: string; exact: boolean }) => {
        expect([role, query.name, query.exact]).toEqual(["listbox", label, true]);
        return { evaluate: async (project: (list: HTMLElement) => unknown) => project(list), waitFor: async () => {} };
      } };
    },
    press: async (key: string) => {
      if (pending !== null) throw new Error("Page command interrupted a pending page");
      keys.push(key);
      list.setAttribute("aria-busy", "true");
      pending = offset + (key === "PageDown" ? pageSize : -pageSize);
    },
    settle: async () => {
      settled++;
      if (pending === null) return;
      offset = pending;
      pending = null;
      render();
    },
  };
  return { driver: driver as never, keys, settled: () => settled, close: () => window.close() };
}

test("Section paging compares all displayed IDs and preserves selection in both directions", async () => {
  using db = new Database(":memory:");
  db.exec("CREATE TABLE expected(ordinal INTEGER PRIMARY KEY, target TEXT NOT NULL UNIQUE)");
  const insert = db.query("INSERT INTO expected VALUES (?, ?)");
  for (const [i, id] of [...candidateIds].reverse().entries()) insert.run(candidateIds.length - i, id);
  const orderedIds = (db.query("SELECT target FROM expected ORDER BY ordinal").all() as { target: string }[]).map(row => row.target);
  const fixture = mountedFixture();
  try {
    await exactOutlinePagesAcceptanceV1(fixture.driver, "section", "Section", { orderedIds, selectedIds: selection, pageSize });
    expect(fixture.keys).toEqual(["PageDown", "PageDown", "PageUp", "PageUp"]);
    expect(fixture.settled()).toBe(4);
  } finally { fixture.close(); }
});

for (const [label, attr, value] of [
  ["wrong visible target", "data-outline-target", "stale-authored-001"],
  ["duplicate DOM identity", "id", "outline-authored-065"],
  ["incorrect extent", "aria-setsize", "130"],
  ["incorrect position", "aria-posinset", "67"],
  ["lost selection", "aria-selected", "true"],
] as const) test("exact page rejects " + label, async () => {
  const fixture = mountedFixture((list, offset) => {
    if (offset === pageSize) list.children[1]!.setAttribute(attr, value);
  });
  try {
    await expect(exactOutlinePagesAcceptanceV1(fixture.driver, "section", "Section", {
      orderedIds: candidateIds, selectedIds: selection, pageSize,
    })).rejects.toThrow("Outline row differs");
    expect(fixture.keys).toEqual(["PageDown"]);
  } finally { fixture.close(); }
});

test("fixture cannot silently skip missing pages or accept duplicate fixture IDs", async () => {
  const fixture = mountedFixture();
  try {
    for (const orderedIds of [candidateIds.slice(0, pageSize), [...candidateIds, candidateIds[0]!]]) {
      await expect(exactOutlinePagesAcceptanceV1(fixture.driver, "section", "Section", {
        orderedIds, selectedIds: new Set(), pageSize,
      })).rejects.toThrow("more than one page");
    }
    expect(fixture.keys).toEqual([]);
  } finally { fixture.close(); }
});

test("Sheet pagination targets the localized Sheet surface and preserves selection", async () => {
  const fixture = mountedFixture(undefined, "sheet", "Blatt");
  try {
    await exactOutlinePagesAcceptanceV1(fixture.driver, "sheet", "Blatt", {
      orderedIds:candidateIds,selectedIds:selection,pageSize,
    });
    expect(fixture.keys).toEqual(["PageDown", "PageDown", "PageUp", "PageUp"]);
    expect(fixture.settled()).toBe(4);
  } finally { fixture.close(); }
});
