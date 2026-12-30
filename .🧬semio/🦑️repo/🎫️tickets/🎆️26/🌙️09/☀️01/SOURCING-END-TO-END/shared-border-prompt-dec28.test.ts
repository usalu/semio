import { expect, test } from "bun:test";
import { createElement } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import { parseFragment } from "parse5";
import { SharedBorderPrompt } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧱️elements/🪢️SharedBorderRow/🟦️.tsx";
import cases from "./shared-border-prompt-dec28.json";

test.each(cases)("shows the prompt and action with appropriate live semantics", (sample) => {
  const button = createElement("button", { type: "button" }, sample.action);
  const html = renderToStaticMarkup(createElement(SharedBorderPrompt, { message: sample.message, alert: sample.alert }, button));
  const tree = parseFragment(html);
  type Node = { nodeName: string; value?: string; attrs?: { name: string; value: string }[]; childNodes?: Node[] };
  const walk = (node: Node): Node[] => [node, ...(node.childNodes ?? []).flatMap(walk)];
  const nodes = walk(tree);
  const messages = nodes.filter(node => node.value === sample.message);
  expect(messages).toHaveLength(1);
  const actions = nodes.filter(node => node.nodeName === "button");
  expect(actions).toHaveLength(1);
  expect(walk(actions[0]!).some(node => node.value === sample.action)).toBe(true);
  const alerts = nodes.filter(node => node.attrs?.some(attr => attr.name === "role" && attr.value === "alert"));
  expect(alerts).toHaveLength(sample.alert ? 1 : 0);
  if (sample.alert) expect(walk(alerts[0]!).some(node => node.value === sample.message)).toBe(true);
});
