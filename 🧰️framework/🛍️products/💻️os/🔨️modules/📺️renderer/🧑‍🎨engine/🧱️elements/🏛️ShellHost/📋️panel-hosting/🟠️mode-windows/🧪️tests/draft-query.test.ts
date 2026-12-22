import { expect, test } from "bun:test";
import type { UiDocumentStore } from "../../../../📃️UiDocumentStore/🟦️.tsx";
import type { UiControlPort } from "../../../../🗣️Interpreter/🎛️control-port/🟦️.ts";
import type { LocalDocumentOwnerV1 } from "../../../../🗣️Interpreter/🧭️local-document-owner/🟦️.ts";
import type { PluginWasmHandle } from "../../../../🔌️PluginRuntime/🧷️handle-contract/🟦️.ts";
import { mountedXlsxDraftQuery } from "../draft-query.ts";

const controller = "s.stdio.xlsx@ecma-376/*#editor";
type DraftControl = NonNullable<UiControlPort["queryDraft"]>;
type QueryInstance = NonNullable<PluginWasmHandle["queryInstance"]>;

function fixture(queryInstance: QueryInstance) {
  const record = {
    id: "input",
    component: { type: "input", completion: "xlsx-formula-en", publicationRevision: "31" },
    bindings: [{ trigger: "commit", action: { scope: controller, name: "set-cell", version: 1 }, args: { sheetName: "Cash", row: 3, column: 1 } }],
  } as unknown as Parameters<DraftControl>[0];
  let current = record;
  const store = { getNodeSnapshot: () => current } as unknown as UiDocumentStore;
  const owner = { id: "document-owner", active: true, identity: { pluginId: "xlsx", sessionInstanceId: 7 } } as LocalDocumentOwnerV1;
  const plugin = { pluginId: "xlsx", queryInstance } as PluginWasmHandle;
  return { record, query: mountedXlsxDraftQuery(store, "main", owner, plugin, 7, controller)!, republish: () => { current = { ...record }; } };
}

test("queries the exact mounted spreadsheet instance", async () => {
  const { query, record } = fixture(async (instance, capability, bytes) => {
    expect(instance).toBe(7);
    expect(capability).toBe("xlsx.formula-preview.v1");
    const { owner, window, revision, sequence, sheet, row, column, formula } = JSON.parse(new TextDecoder().decode(bytes));
    expect({ owner, window, revision, sequence, sheet, row, column, formula }).toEqual({
      owner: "document-owner", window: "main", revision: "31", sequence: 1,
      sheet: "Cash", row: 3, column: 1, formula: "=1+2",
    });
    return new TextEncoder().encode(JSON.stringify({ owner, window, revision, sequence, status: "value", value: "3" }));
  });
  await expect(query(record, "=1+2", new AbortController().signal)).resolves.toBe("3");
});

test("discards a reply after the field is republished", async () => {
  const { query, record, republish } = fixture(async (_, __, bytes) => {
    const { owner, window, revision, sequence } = JSON.parse(new TextDecoder().decode(bytes));
    republish();
    return new TextEncoder().encode(JSON.stringify({ owner, window, revision, sequence, status: "value", value: "3" }));
  });
  await expect(query(record, "=1+2", new AbortController().signal)).resolves.toBeUndefined();
});
