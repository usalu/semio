import { expect, test } from "vitest";
import { chromeHostedPanelLeadingClearStyle } from "./🟦️.tsx";

test("top left panels clear the navbar leading controls", () => {
  expect(chromeHostedPanelLeadingClearStyle("top-left", 229)).toEqual({ left: 229, maxWidth: "calc(100% - 229px)" });
  expect(chromeHostedPanelLeadingClearStyle("top-right", 229)).toBeUndefined();
  expect(chromeHostedPanelLeadingClearStyle("top-left", 0)).toBeUndefined();
});
