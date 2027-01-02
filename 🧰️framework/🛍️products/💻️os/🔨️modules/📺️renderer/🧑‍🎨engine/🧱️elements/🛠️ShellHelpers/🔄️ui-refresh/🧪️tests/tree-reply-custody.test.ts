/** 🔄️ Scroll intent must still belong to its own window when a guest reply becomes visible. */
import assert from "node:assert/strict";
import { test } from "bun:test";
import type { PluginUiRefreshRequest, PluginUiRefreshResponse } from "@semio-tech/framework";
import { applyUiRefreshResponseToCache, filterSupersededWindowPagesV1, treeRefreshRequestsForOwnersV1 } from "../🟦️.ts";
import fixture from "./tree-reply-custody.json";

for (const row of fixture.cases) test(`window page custody handles ${row.id}`, () => {
  const request = {
    viewState: { ...(row.noSubmitted ? {} : { treeWindows: [fixture.view], treeViewportRows: row.screen }) },
    windows: [{ key: "drawing", bodyKey: "gui-alias" }],
  } as PluginUiRefreshRequest;
  const response = {
    windows: [{ key: "drawing", value: { painted: "incoming" }, hash: "next" }, { key: "viewer", value: {}, hash: "unrelated" }],
    panels: [{ key: "inspector", value: { panel: true }, hash: "same" }],
    requestedEffects: [],
  } as PluginUiRefreshResponse;
  const filtered = filterSupersededWindowPagesV1(request, response, (id) => {
    assert.equal(id, "drawing");
    return row.next ? { treeWindows: [row.next], treeViewportRows: row.currentRows } : {};
  });
  assert.equal(filtered.panels, response.panels);
  assert.equal(filtered.requestedEffects, response.requestedEffects);
  if (row.keeps) assert.equal(filtered, response);
  assert.deepEqual(filtered.windows?.map(entry => entry.key), row.keeps ? ["drawing", "viewer"] : ["viewer"]);
  const cache = new Map([["window:drawing", { hash: "previous", value: { painted: "current" } }]]);
  applyUiRefreshResponseToCache(cache, filtered);
  assert.equal(cache.get("window:drawing")?.hash, row.keeps ? "next" : "previous");
});

test("rechecks the same captured viewport after asynchronous host resolution", async () => {
  const request = { viewState: {}, windows: [{ key: "drawing", bodyKey: "gui-alias" }] } as PluginUiRefreshRequest;
  let fields = { treeWindows: [fixture.view], treeViewportRows: 20 };
  const captured = treeRefreshRequestsForOwnersV1(request, () => fields, id => id, id => id)[0]!;
  const response = { windows: [{ key: "drawing", value: { painted: "incoming" }, hash: "next" }] };
  assert.equal(filterSupersededWindowPagesV1(captured, response, () => fields), response);
  await Promise.resolve();
  fields = { ...fields, treeWindows: [{ ...fixture.view, offset: 32 }] };
  assert.deepEqual(filterSupersededWindowPagesV1(captured, response, () => fields).windows, []);
});

for (const row of fixture.boards) test(`board page custody handles ${row.id}`, () => {
  const page = { bodyKey: "board-alias", nodeKey: "board", rows: 1, offset: row.page };
  const pages = row.page === 0 ? [] : [page];
  const generation = { ...page, nodeKey: "framework.board-page-generation.v1" };
  const request = {
    viewState: { treeWindows: [...pages, ...(row.captured === undefined ? [] : [{ ...generation, offset: row.captured }])] },
    windows: [{ key: "board", bodyKey: "board-alias" }],
  } as PluginUiRefreshRequest;
  const response = { windows: [{ key: "board", value: { painted: "candidate" }, hash: "next" }] };
  const current = { treeWindows: [...pages, ...(row.current === undefined ? [] : [{ ...generation, offset: row.current }])] };
  assert.deepEqual(filterSupersededWindowPagesV1(request, response, () => current).windows, row.keeps ? response.windows : []);
});
