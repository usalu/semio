import assert from "node:assert/strict";
import { test } from "node:test";
import { stageMapFeatureCommand, executeMapFeatureCommand, invokeMapTransferCommand } from "./map-command.mjs";

test("opens the document command and stages its labeled feature", async () => {
  const calls = [];
  const page = { locator: selector => ({ first() { return this; }, getAttribute: async () => "false", click: async () => calls.push(["click", selector]), fill: async value => calls.push(["fill", selector, value]), waitFor: async () => calls.push(["wait", selector]) }) };
  await stageMapFeatureCommand(page, "GIS device smoke");
  assert.deepEqual(calls, [
    ["click", '[data-tab-id="framework.category.command"]:visible'],
    ["click", '[data-tab-id="command.category.document"]:visible'],
    ["click", '[id="command.app.gis.s.gis.gismap@1/*#editor.addFeature"]'],
    ["fill", '[id="command.app.gis.s.gis.gismap@1/*#editor.addFeature.arg.label"] input', "GIS device smoke"],
  ]);
});

test("does not toggle already active tabs and executes the app command", async () => {
  const clicks = [];
  const page = { locator: selector => ({ first() { return this; }, getAttribute: async name => name === "aria-selected" ? "true" : null, click: async () => clicks.push(selector), fill: async () => {} }) };
  await stageMapFeatureCommand(page, "label");
  await executeMapFeatureCommand(page);
  assert.deepEqual(clicks, ['[id="command.app.gis.s.gis.gismap@1/*#editor.addFeature"]', '[id="command-app.gis.s.gis.gismap@1/*#editor.addFeature-execute"]']);
});

test("routes document archive transfers through their app-owned command category", async () => {
  const clicks = [];
  const page = { locator: selector => ({ first() { return this; }, getAttribute: async () => "false", click: async () => clicks.push(selector) }) };
  await invokeMapTransferCommand(page, "exportArtifactDocument");
  await invokeMapTransferCommand(page, "importArtifactDocument");
  assert.deepEqual(clicks, [
    '[data-tab-id="framework.category.command"]:visible', '[data-tab-id="command.category.transfer"]:visible', '[id="command.app.gis.s.gis.gismap@1/*#editor.exportArtifactDocument"]',
    '[data-tab-id="framework.category.command"]:visible', '[data-tab-id="command.category.transfer"]:visible', '[id="command.app.gis.s.gis.gismap@1/*#editor.importArtifactDocument"]',
  ]);
  await assert.rejects(invokeMapTransferCommand(page, "other"), /transfer command/);
});

test("stages the exact archive witness coordinates", async () => {
  const values = [];
  const page = { locator: selector => ({
    first() { return this; }, getAttribute: async () => "true", click: async () => {},
    fill: async value => values.push([selector, value]),
  }) };
  await stageMapFeatureCommand(page, "Archived position", { longitude: 7.375, latitude: 50.625 });
  assert.deepEqual(values, [
    ['[id="command.app.gis.s.gis.gismap@1/*#editor.addFeature.arg.label"] input', "Archived position"],
    ['[id="command.app.gis.s.gis.gismap@1/*#editor.addFeature.arg.lon"] input', "7.375"],
    ['[id="command.app.gis.s.gis.gismap@1/*#editor.addFeature.arg.lat"] input', "50.625"],
  ]);
});
