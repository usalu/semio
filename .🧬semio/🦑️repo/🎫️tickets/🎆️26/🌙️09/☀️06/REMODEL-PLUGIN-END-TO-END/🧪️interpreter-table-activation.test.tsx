import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import { afterEach, describe, expect, it } from "vitest";
import { UiDocumentStore } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📃️UiDocumentStore/🟦️.tsx";
import { UiNodeView } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🧱️node-tree/🟦️.tsx";
const cases = JSON.parse(readFileSync(resolve("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🧪️tests/♿️surface-focus/activation.json"), "utf8"));
const snapshot = JSON.parse(readFileSync(resolve("🧰️framework/🔨️modules/🖱️ui/🧬️contract/🧪️tests/🧫️fixtures/🧪️conformance/🧩️component/📊️table/📸️snapshot.json"), "utf8"));
afterEach(cleanup);
describe("table activation", () => {
 it.each(cases)("honors %j", ({activates,...key}) => {
  const intents: any[] = [];
  const store = new UiDocumentStore(snapshot.surface);
  store.loadSnapshot(snapshot);
  render(<UiNodeView store={store} id={snapshot.root} context={{store,onAction:()=>{},onIntent:(intent: any)=>intents.push(intent)}} />);
  const rows = screen.getByRole("grid", {name:"Spaces"}).querySelectorAll<HTMLElement>("[role='row']");
  expect(fireEvent.keyDown(rows[2]!, key)).toBe(!activates);
  expect(intents.map(intent => intent.action.name)).toEqual(activates ? ["openSpace"] : []);
 });
});
