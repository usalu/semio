/** 🧭 Check the real Text view and ARIA props across independent retained document roots. */
const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const parser = require("@babel/parser");
const ts = require("typescript");
const { JSDOM } = require("jsdom");
const { computeAccessibleDescription } = require("dom-accessibility-api");
const dom = new JSDOM("<!doctype html><body></body>");
Object.assign(global, { window: dom.window, document: dom.window.document, HTMLElement: dom.window.HTMLElement, IS_REACT_ACT_ENVIRONMENT: true });
const React = require("react");
const { render, cleanup } = require("@testing-library/react");

const sourceRoot = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter";
function declaration(file, name) {
  const source = fs.readFileSync(path.join(sourceRoot, file), "utf8");
  const ast = parser.parse(source, { sourceType: "module", plugins: ["typescript", "jsx"] });
  const node = ast.program.body.map(node => node.declaration ?? node).find(node => node.type === "FunctionDeclaration" && node.id.name === name);
  assert(node);
  return source.slice(node.start, node.end);
}
const source = [declaration("📐️layout-accessibility/🟦️.tsx", "accessibilityAriaProps"), declaration("🔤️display-views/🟦️.tsx", "TextView")].join("\n");
const js = ts.transpileModule(source, { compilerOptions: { jsx: ts.JsxEmit.React, target: ts.ScriptTarget.ES2020, module: ts.ModuleKind.None } }).outputText;
const cn = (...args) => args.filter(Boolean).join(" ");
const TextView = new Function("React", "useEffect", "useId", "useRef", "cn", "uiHeadingLevelV1", js + "\nreturn TextView;")(
  React, React.useEffect, React.useId, React.useRef, cn, () => null,
);
const renderCell = (value, description) => {
  const record = { id: 1, key: "cell", component: { type: "text", value }, accessibility: { description, live: "off" } };
  return render(React.createElement(React.StrictMode, null, React.createElement(TextView, { record }))).container.querySelector("p");
};
try {
  const first = renderCell("11", "A1");
  const second = renderCell("33", "C3");
  const undescribed = renderCell("72", null);
  const target = element => element.getAttribute("aria-describedby");
  assert.notEqual(target(first), target(second));
  assert.equal(first.querySelector("span").id, target(first));
  assert.equal(second.querySelector("span").id, target(second));
  assert.equal(computeAccessibleDescription(first), "A1");
  assert.equal(computeAccessibleDescription(second), "C3");
  assert.equal(first.lastChild.nodeValue, "11");
  assert.equal(second.lastChild.nodeValue, "33");
  assert.equal(target(undescribed), null);
  assert.equal(undescribed.textContent, "72");
  console.log("read-only values and exact descriptions resolved across separate React roots");
} finally {
  cleanup();
  dom.window.close();
}
