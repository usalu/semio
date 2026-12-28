import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { JSDOM } from "jsdom";

const fixture = JSON.parse(readFileSync(new URL("./🔣️interaction-selection-scopes.json", import.meta.url), "utf8"));
const dom = new JSDOM("<main id='root'></main>");
for (const name of ["window", "document", "navigator"]) {
  Object.defineProperty(globalThis, name, { configurable: true, value: name === "window" ? dom.window : dom.window[name] });
}
globalThis.IS_REACT_ACT_ENVIRONMENT = true;

const { act, createElement } = await import("react");
const { createRoot } = await import("react-dom/client");
const renderer = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements";
const registry = pathToFileURL(resolve(renderer, "🗣️Interpreter/🗺️element-host-registry/🟦️.ts"));
const { InteractionSelectionContextV1, useInteractionSelectionV1 } = await import(registry.href);

function source(initial) {
  let ids = initial;
  const listeners = new Set();
  return {
    port: {
      selection: domain => domain === fixture.domain ? ids : null,
      subscribe: listener => {
        listeners.add(listener);
        return () => listeners.delete(listener);
      },
    },
    update: next => {
      ids = next;
      for (const listener of listeners) listener();
    },
    registrations: () => listeners.size,
  };
}

function View({ id, domain }) {
  const active = useInteractionSelectionV1(domain);
  return createElement("output", { id }, active?.join(",") ?? "");
}

const left = source(fixture.initial.left);
const right = source(fixture.initial.right);
const root = createRoot(document.getElementById("root"));
const context = InteractionSelectionContextV1.Provider;
const scoped = (port, id, domain = fixture.domain) =>
  createElement(context, { value: port }, createElement(View, { id, domain }));
const read = id => document.getElementById(id).textContent.split(",").filter(Boolean);

try {
  await act(() => root.render(createElement("section", null,
    scoped(left.port, "left"),
    scoped(right.port, "right"),
    scoped(right.port, "decorative", null),
  )));
  assert.deepEqual(read("left"), fixture.initial.left);
  assert.deepEqual(read("right"), fixture.initial.right);
  assert.deepEqual(read("decorative"), []);
  assert.equal(left.registrations(), 1);
  assert.equal(right.registrations(), 1);

  await act(() => left.update(fixture.changes.left));
  assert.deepEqual(read("left"), fixture.changes.left);
  assert.deepEqual(read("right"), fixture.initial.right);

  await act(() => right.update(fixture.changes.right));
  assert.deepEqual(read("left"), fixture.changes.left);
  assert.deepEqual(read("right"), fixture.changes.right);
} finally {
  await act(() => root.unmount());
  dom.window.close();
}
assert.deepEqual([left.registrations(), right.registrations()], [0, 0]);
console.log("Independent React DOM test passed isolated interaction selection and listener retirement");
