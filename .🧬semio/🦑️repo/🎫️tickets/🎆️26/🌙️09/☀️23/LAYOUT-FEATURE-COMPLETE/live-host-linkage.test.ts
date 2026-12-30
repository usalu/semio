import test from "node:test";
import assert from "node:assert/strict";
import { JSDOM } from "jsdom";
import { editorInputOwner, isEditorControlTarget } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/⌨️editor-input/🟦️.ts";
import { appContributionCommandV1, contributionCommandArgumentsV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🧩️contributions/📨️command/🟦️.ts";
import { useEditorFileReads } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📂️editor-files/🟦️.ts";
import { equalByteArrays } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧮️bytes/🟦️.ts";
import { windowUtilityBarOpensAtStartV1 } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🔨️modules/🪟️window-pane-exclusivity/🟦️.ts";
import fixture from "./live-host-linkage-fixture.json" with { type: "json" };

function editorDom(markup: string) {
  const { window } = new JSDOM(markup, { url: "https://example.test" });
  const globals = { window, document: window.document, Node: window.Node, Element: window.Element, HTMLElement: window.HTMLElement, FileReader: window.FileReader, IS_REACT_ACT_ENVIRONMENT: true };
  const old = Object.keys(globals).map(key => [key, Object.getOwnPropertyDescriptor(globalThis, key)] as const);
  for (const [key, value] of Object.entries(globals)) Object.defineProperty(globalThis, key, { configurable: true, writable: true, value });
  return { window, close() {
    for (const [key, description] of old) if (description) Object.defineProperty(globalThis, key, description); else Reflect.deleteProperty(globalThis, key);
    window.close();
  } };
}

test("held controls stay within their captured window and shell", () => {
  const { window, close } = editorDom(`<main data-shell-id="a">
    <div data-slot="window" id="first"><button id="target"><span></span></button><input id="field"><div role="dialog"><button id="dialog"></button></div></div>
    <div data-slot="window" id="second"><button id="other"></button></div>
  </main><main data-shell-id="b"><div data-slot="window"><button id="outside"></button></div></main>`);
  try {
    const { document } = window;
    const target = document.getElementById("target")!;
    const owner = editorInputOwner(target);
    assert.equal(isEditorControlTarget(target.querySelector("span")), true);
    assert.equal(isEditorControlTarget(document.getElementById("field")), true);
    assert.equal(editorInputOwner(document.getElementById("field")), owner);
    assert.notEqual(editorInputOwner(document.getElementById("other")), owner);
    assert.notEqual(editorInputOwner(document.getElementById("outside")), owner);
    assert.notEqual(editorInputOwner(document.getElementById("dialog")), owner);
    document.getElementById("second")!.append(target);
    assert.notEqual(editorInputOwner(target), owner);
  } finally { close(); }
});

test("store bytes and window utility opening keep their retained predicates", () => {
  for (const row of fixture.bytes) assert.equal(equalByteArrays(Uint8Array.from(row.left), row.right), row.equal);
  assert.equal(windowUtilityBarOpensAtStartV1(200, 100, false), true);
  assert.equal(windowUtilityBarOpensAtStartV1(199, 100, false), false);
  assert.equal(windowUtilityBarOpensAtStartV1(300, 100, true), false);
});

test("contribution dispatch uses the receiver's declared catalogue format", () => {
  const app = commands => ({ commands });
  const [bulk, jsonCommand] = fixture.catalogue;
  const json = JSON.stringify(fixture.entries);
  assert.equal(appContributionCommandV1(app([jsonCommand, bulk])).id, bulk.id);
  assert.equal(appContributionCommandV1(app([{ id: bulk.id }])), undefined);
  assert.deepEqual(contributionCommandArgumentsV1(bulk, json), { entries: fixture.entries });
  assert.deepEqual(contributionCommandArgumentsV1(jsonCommand, json), { json, page: 0, pageCount: 1 });
  assert.throws(() => contributionCommandArgumentsV1(bulk, "{}"));
});

test("cancelled editor file reads cannot paste into a new document", async () => {
  const { window, close } = editorDom("");
  const { cleanup, renderHook } = await import("@testing-library/react/pure");
  try {
    const view = renderHook(() => useEditorFileReads());
    const file = new window.Blob([Uint8Array.from(fixture.file.bytes)], { type: fixture.file.mime });
    const data = [];
    view.result.current.read(file, value => data.push(value));
    view.result.current.cancel();
    view.rerender();
    await new Promise<void>(resolve => view.result.current.read(file, value => { data.push(value); resolve(); }));
    assert.deepEqual(data, [fixture.file.dataUrl]);
  } finally { cleanup(); close(); }
});

