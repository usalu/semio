import type { Driver } from "./bim-editor-driver.ts";

type OutlineRow = Readonly<{
  target: string | null;
  id: string;
  ordinal: string | null;
  total: string | null;
  selected: string | null;
}>;
type OutlinePage = Readonly<{
  focused: boolean;
  busy: boolean;
  active: string | null;
  rows: readonly OutlineRow[];
}>;
type ExpectedOutline = Readonly<{
  orderedIds: readonly string[];
  selectedIds: ReadonlySet<string>;
  pageSize: number;
}>;
const pageDeadlineMs = 30_000;

function assertExactOutlinePage(page: OutlinePage, expected: ExpectedOutline, offset: number): void {
  const ids = expected.orderedIds.slice(offset, offset + expected.pageSize);
  if (!page.focused || page.busy || page.rows.length !== ids.length) {
    throw new Error("Outline page was not ready with the expected number of rows");
  }
  const domIds = new Set<string>();
  for (const [index, row] of page.rows.entries()) {
    const target = ids[index]!;
    if (row.target !== target || !row.id || domIds.has(row.id) ||
        row.ordinal !== String(offset + index + 1) || row.total !== String(expected.orderedIds.length) ||
        row.selected !== String(expected.selectedIds.has(target))) {
      throw new Error("Outline row differs from the independent expected page at position " + (offset + index + 1));
    }
    domIds.add(row.id);
  }
  if (!page.active || !domIds.has(page.active)) throw new Error("Outline active descendant is outside the visible page");
}

/** 📑 Checks exact IDs, ordinals and selection in a real focused mounted list across every page. */
export async function exactOutlinePagesAcceptanceV1(
  driver: Pick<Driver, "press" | "settle" | "surface">,
  window: "plan" | "section" | "sheet",
  name: string,
  expected: ExpectedOutline,
): Promise<void> {
  const { orderedIds, selectedIds, pageSize } = expected;
  const ids = new Set(orderedIds);
  if (!Number.isSafeInteger(pageSize) || pageSize < 1 || orderedIds.length <= pageSize ||
      ids.size !== orderedIds.length || ids.has("") || [...selectedIds].some(id => !ids.has(id))) {
    throw new Error("Outline proof requires independent unique IDs for more than one page");
  }
  const list = driver.surface(window).getByRole("listbox", { name, exact: true });
  await list.waitFor({ state: "visible", timeout: pageDeadlineMs });
  const read = () => list.evaluate((element: HTMLElement): OutlinePage => ({
    focused: element.ownerDocument.activeElement === element,
    busy: element.getAttribute("aria-busy") === "true",
    active: element.getAttribute("aria-activedescendant"),
    rows: Array.from(element.querySelectorAll<HTMLElement>('[role="option"]'), row => ({
      target: row.getAttribute("data-outline-target"),
      id: row.id,
      ordinal: row.getAttribute("aria-posinset"),
      total: row.getAttribute("aria-setsize"),
      selected: row.getAttribute("aria-selected"),
    })),
  }));
  const settle = async (offset: number) => {
    const deadline = Date.now() + pageDeadlineMs;
    for (;;) {
      const page = await read();
      if (!page.focused) throw new Error("Outline lost keyboard focus during pagination");
      if (!page.busy && page.rows[0]?.ordinal === String(offset + 1)) {
        assertExactOutlinePage(page, expected, offset);
        return;
      }
      if (Date.now() >= deadline) throw new Error("Outline did not settle at position " + (offset + 1));
      await driver.settle(200);
    }
  };

  assertExactOutlinePage(await read(), expected, 0);
  const last = Math.floor((orderedIds.length - 1) / pageSize) * pageSize;
  for (let offset = pageSize; offset <= last; offset += pageSize) {
    await driver.press("PageDown");
    await settle(offset);
  }
  for (let offset = last - pageSize; offset >= 0; offset -= pageSize) {
    await driver.press("PageUp");
    await settle(offset);
  }
}
