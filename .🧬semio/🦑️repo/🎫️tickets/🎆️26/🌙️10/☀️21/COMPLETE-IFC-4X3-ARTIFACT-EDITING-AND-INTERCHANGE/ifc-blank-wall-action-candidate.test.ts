import { expect, test } from "bun:test";
import { detailsRowId } from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🧪️tests/🎯️artifact-acceptance/🏃️browser/🎯️details/🟦️.ts";
import { insertVisibleIfcTemplateV1, selectVisibleIfcWallV1, createdIfcNameSelectorV1 } from "./ifc-blank-wall-action-candidate";

test("scans contiguous scoped slices through ArrowDown and selects exact label", async () => {
  const calls: string[] = [], prefix = detailsRowId("/entities/0") + "-variant-";
  let offset = 0;
  const ui = {
    observe: async (selector: string) => {
      if (selector.endsWith(' [role="tree"]')) return [{ visible: true, text: "", attributes: { "data-tree-direction": null } }];
      if (selector.includes("-add-template")) return [{ visible: true, text: "", attributes: { "aria-label": "Create valid item" } }];
      if (!selector.includes(" > ")) return [{ visible: true, text: "", attributes: { "data-tree-window-path": "tree/path", "data-tree-window-total": "4", "data-tree-window-offset": String(offset), "data-tree-window-length": "2" } }];
      return [offset, offset + 1].map(n => ({ visible: true, text: n === 3 ? "Switch to IFCWALL" : n === 2 ? "Switch to IFCWALLSTANDARDCASE" : "Other", attributes: { "data-ui-node-key": prefix + n + "-row", "aria-posinset": String(n + 1), "aria-setsize": "4" } }));
    },
    click: async (selector: string) => { calls.push("click:" + selector); },
    press: async (selector: string, key: string) => { calls.push(key + ":" + selector); offset = 2; },
  };
  const context = { spaceId: "s", documentId: "d", locale: "en", signal: new AbortController().signal, a: ui, b: ui } as never;
  await insertVisibleIfcTemplateV1(context, "a", "#details");
  await selectVisibleIfcWallV1(context, "a", "#details");
  expect(calls[0]).toContain(detailsRowId("/entities") + "-add-template");
  expect(calls[1]).toContain('ArrowDown:');
  expect(calls[1]).toContain('aria-posinset="2"');
  expect(calls[2]).toContain(prefix + '3"]');
  expect(createdIfcNameSelectorV1("#details")).toContain(detailsRowId("/entities/0/args/2/value") + "-text");
});

test("rejects malformed or skipped slices without a click", async () => {
  let clicks = 0, offset = 1;
  const ui = {
    observe: async (selector: string) => selector.endsWith(' [role="tree"]') ? [{ visible: true, text: "", attributes: { "data-tree-direction": null } }] : [{ visible: true, text: "", attributes: { "data-tree-window-path": "p", "data-tree-window-total": "4", "data-tree-window-offset": String(offset), "data-tree-window-length": "1" } }],
    click: async () => { clicks++; }, press: async () => {},
  };
  const context = { spaceId: "s", documentId: "d", locale: "en", signal: new AbortController().signal, a: ui, b: ui } as never;
  await expect(selectVisibleIfcWallV1(context, "b", "#details")).rejects.toThrow("first slice");
  expect(clicks).toBe(0);
});

test("stalled window is cancelled without issuing a wall action", async () => {
  let clicks = 0;
  const controller = new AbortController(), prefix = detailsRowId("/entities/0") + "-variant-";
  const ui = {
    observe: async (selector: string) => selector.endsWith(' [role="tree"]') ? [{ visible: true, text: "", attributes: { "data-tree-direction": null } }] : selector.includes(" > ")
      ? [{ visible: true, text: "Other", attributes: { "data-ui-node-key": prefix + "0-row", "aria-posinset": "1", "aria-setsize": "2" } }]
      : [{ visible: true, text: "", attributes: { "data-tree-window-path": "p", "data-tree-window-total": "2", "data-tree-window-offset": "0", "data-tree-window-length": "1" } }],
    click: async () => { clicks++; }, press: async () => { controller.abort(Error("cancelled")); },
  };
  const context = { spaceId: "s", documentId: "d", locale: "en", signal: controller.signal, a: ui, b: ui } as never;
  await expect(selectVisibleIfcWallV1(context, "a", "#details")).rejects.toThrow("cancelled");
  expect(clicks).toBe(0);
});

test("rejects a host slice that skips an ordinal", async () => {
  let offset = 0, clicks = 0;
  const prefix = detailsRowId("/entities/0") + "-variant-";
  const ui = {
    observe: async (selector: string) => {
      if (selector.endsWith(' [role="tree"]')) return [{ visible: true, text: "", attributes: { "data-tree-direction": null } }];
      if (!selector.includes(" > ")) return [{ visible: true, text: "", attributes: { "data-tree-window-path": "p", "data-tree-window-total": "4", "data-tree-window-offset": String(offset), "data-tree-window-length": "1" } }];
      return [{ visible: true, text: "Other", attributes: { "data-ui-node-key": prefix + offset + "-row", "aria-posinset": String(offset + 1), "aria-setsize": "4" } }];
    },
    click: async () => { clicks++; }, press: async () => { offset = 3; },
  };
  const context = { spaceId: "s", documentId: "d", locale: "en", signal: new AbortController().signal, a: ui, b: ui } as never;
  await expect(selectVisibleIfcWallV1(context, "a", "#details")).rejects.toThrow("skipped rows");
  expect(clicks).toBe(0);
});
