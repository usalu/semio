import { expect, test } from "bun:test";
import * as React from "react";
import { renderToStaticMarkup } from "react-dom/server";
import vectors from "./📋️nested-vectors.json";
import { TreeContext, TreeNestedProvider } from "./🟦️.tsx";

test("nested rows retain inherited context and append their own ancestry", () => {
  const observed: unknown[] = [];
  function Probe() { observed.push(React.useContext(TreeContext)); return null; }
  renderToStaticMarkup(<TreeContext.Provider value={{ ...vectors.initial, direction: "up" }}>
    <TreeNestedProvider isLast><Probe /><TreeNestedProvider isLast={false}><Probe /></TreeNestedProvider></TreeNestedProvider>
  </TreeContext.Provider>);
  expect(observed).toEqual(vectors.expected);
  expect(vectors.initial.isLastAtLevel).toEqual([true, false]);
});
