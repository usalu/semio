/** 🪟️ Unrelated canvas DOM churn does not measure window chrome. */
import { expect, it } from "vitest";
import rows from "./🧫️fixtures/pane-mutation.json";
import { windowPaneMutationRelevantV1 } from "../⏱️pane-sync/🟦️.ts";
it.each(rows)("classifies $name", row => {
  const body = document.createElement("div"), canvas = document.createElement("div"), utility = document.createElement("div");
  utility.dataset.slot = "utility-bar-body"; body.append(canvas, utility);
  const observer = new MutationObserver(() => {}); observer.observe(body, { childList: true, subtree: true });
  ({ body, canvas, utility }[row.target]!).append(document.createElement("span"));
  expect(windowPaneMutationRelevantV1(body, utility, observer.takeRecords())).toBe(row.expected);
  observer.disconnect();
});
it("keeps nested utility installation and removal observable", () => {
  const body = document.createElement("div"), wrapper = document.createElement("div"), utility = document.createElement("div");
  utility.dataset.slot = "utility-bar-overlay"; body.append(wrapper);
  const observer = new MutationObserver(() => {}); observer.observe(body, { childList: true, subtree: true });
  wrapper.append(utility);
  expect(windowPaneMutationRelevantV1(body, null, observer.takeRecords())).toBe(true);
  utility.remove();
  expect(windowPaneMutationRelevantV1(body, null, observer.takeRecords())).toBe(true);
  observer.disconnect();
});

it("recognizes controls created in a detached window", () => {
  const frame = document.createElement("iframe");
  document.body.append(frame);
  try {
    const body = document.createElement("div"), host = document.createElement("div");
    body.append(host);
    const observer = new MutationObserver(() => {});
    observer.observe(body, { childList: true, subtree: true });
    const line = frame.contentDocument!.createElement("div");
    line.dataset.slot = "window-interaction-line";
    host.append(line);
    expect(windowPaneMutationRelevantV1(body, null, observer.takeRecords())).toBe(true);
    observer.disconnect();
  } finally {
    frame.remove();
  }
});
