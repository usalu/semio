import {expect, test} from "bun:test";
import {catalogControl, newCatalogControl, sameCatalogControl, type CatalogNode} from "./e2e-wgpu-catalog.ts";

const name = "Budget.xlsx";
const node: CatalogNode = {window: "shell.chrome", key: "s-local-file.ready", role: "button", name};

test("reads only native shell catalog buttons with an exact identity", () => {
  expect(catalogControl(node)).toEqual({id: "ready", name});
  for (const mismatch of [{window: "view.office"}, {role: "dialog"}, {key: "s-local-file."}, {key: "other"}, {name: null}]) {
    expect(catalogControl({...node, ...mismatch})).toBeNull();
  }
});

test("identifies a unique new document with a duplicate-capable filename", () => {
  const before = [{id: "old", name}];
  const expected = {id: "new", name};
  expect(newCatalogControl(before, [...before, expected], name)).toEqual(expected);
  expect(newCatalogControl(before, before, name)).toBeNull();
  expect(newCatalogControl(before, [...before, expected, {id: "another-new", name}], name)).toBeNull();
});

test("checks identity after reload independently from the filename", () => {
  const expected = {id: "new", name};
  expect(sameCatalogControl([{id: "old", name}, expected], expected)).toEqual(expected);
  expect(sameCatalogControl([{id: "old", name}], expected)).toBeNull();
  expect(sameCatalogControl([{id: "new", name: "Other.xlsx"}], expected)).toBeNull();
  expect(sameCatalogControl([expected, expected], expected)).toBeNull();
});
