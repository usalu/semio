import { expect, test } from "vitest";
import type { AppWindowKindDefinition, UtilityDefinition } from "@semio-tech/framework";
import fixture from "../../../../../../../../../🔨️modules/🛂️manifest/🧫️fixtures/🧰️utility-group-label.json";
import { EMPTY_APP_LABELS_OVERLAY } from "../../🏷️labels/🟦️.tsx";
import { resolveUtilityNodes } from "../🟦️.tsx";

const utilities = fixture.utilities as unknown as UtilityDefinition[];
const kind: Pick<AppWindowKindDefinition, "utilities" | "initialUtilityId"> = { utilities: utilities.map(utility => utility.id) };
const app = { controllerId: "draw", utilities, utilityGroups: {} };

for (const language of ["en", "de"] as const) test(`utility collection uses its declared ${language} label`, () => {
  const nodes = resolveUtilityNodes(app, kind, null, "window", undefined, "native", language);
  const group = nodes.find(node => node.id === "group:shapes");
  expect(group && group.kind === "collection" ? group.label : null).toBe(fixture.groupLabel[language]);
  const overlay = { ...EMPTY_APP_LABELS_OVERLAY, groupLabels: { shapes: "Custom" } };
  const customized = resolveUtilityNodes(app, kind, null, "window", overlay, "native", language);
  const renamed = customized.find(node => node.id === "group:shapes");
  expect(renamed && renamed.kind === "collection" ? renamed.label : null).toBe("Custom");
});

test("a declaration in a sibling window names the group without adding the sibling utility", () => {
  const local = { ...utilities[0]!, id: "local" };
  const nodes = resolveUtilityNodes({ ...app, utilities: [...utilities, local] }, { utilities: [utilities[0]!.id, local.id] }, null, "copy", undefined, "native", "de-CH", 4);
  const group = nodes[0];
  expect(group?.kind === "collection" ? group.label : null).toBe(fixture.groupLabel.de);
  expect(group?.kind === "collection" && group.children.map(child => child.id)).toEqual([utilities[0]!.id, local.id]);
});

test("app utility groups label only the domain's window utilities", () => {
  const local = utilities.map(utility => ({...utility, groupLabel:undefined}));
  const utilityGroups = fixture.utilityGroups;
  const nodes = resolveUtilityNodes({...app, utilities:local, utilityGroups}, kind, null, "copy", undefined, "native", "de");
  const collection = nodes.find(node => node.id === "group:shapes");
  expect(collection?.kind).toBe("collection");
  if (collection?.kind !== "collection") return;
  expect(collection.label).toBe(fixture.utilityGroups.shapes.native.de);
  expect(collection.children.map(child => child.id)).toEqual(kind.utilities);
});
