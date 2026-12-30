import { act, cleanup, fireEvent, render } from "@semio-tech/ui-react/test";
import { afterEach, expect, test } from "vitest";
import { UiDocumentStore } from "../../../📃️UiDocumentStore/🟦️.tsx";
import { UiNodeView } from "../../🧱️node-tree/🟦️.tsx";
import fixture from "./composition.json";

afterEach(cleanup);
for (const row of fixture) test(row.name, () => {
  const node = { id: 0, key: "field", component: { type: "input", kind: "number", value: "1", placeholder: null, commit: row.commit, accept: null, min: 0, max: 10, step: 1, precision: null, displayFactor: null, snaps: [], limits: null, unit: null, displayUnit: null }, layout: { kind: "leaf", width: "hug", height: "hug" }, style: { variant: "plain", size: "md", density: "standard", tone: "neutral", emphasis: "regular" }, activity: "idle", disabled: false, transition: null, accessibility: { label: "Value", description: null, live: "off", shortcut: null, hidden: false }, bindings: [{ trigger: "commit", action: "gltfSetProperty", args: null, capability: null }], menu: null, children: [] } as never;
  const store = new UiDocumentStore("composition");
  store.loadSnapshot({ surface: "composition", revision: 0, root: 0, nodes: [node], layoutEpoch: 0n });
  const intents: unknown[] = [];
  const view = render(<UiNodeView store={store} id={0} context={{ store, onAction: () => {}, onIntent: intent => void intents.push(intent) }} />);
  const input = view.container.querySelector<HTMLInputElement>('input[inputmode="decimal"]')!;
  input.focus();
  let accepted = false;
  act(() => { accepted = fireEvent.keyDown(input, { key: row.key, isComposing: row.composing }); });
  expect(accepted).toBe(!row.prevented);
  expect(input.value).toBe(row.expected);
  expect(intents).toEqual([]);
  expect(document.activeElement).toBe(input);
});
