// @vitest-environment jsdom
/** 🧪️ The key intents against the shared table, driven through real keyboard events dispatched by testing-library. */

import { fireEvent } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import fixture from "../🧫️fixtures/🔣️.json";
import { graphKeyIntent, previewToggleArgs } from "../🟦️.ts";

describe("node graph keys", () => {
  it.each(fixture.presses)("$press", ({ press, intent }) => {
    const target = document.createElement("div");
    let seen: unknown = "unheard";
    target.addEventListener("keydown", (event) => (seen = graphKeyIntent(event)));
    fireEvent.keyDown(target, press);
    expect(seen).toEqual(intent);
  });

  it.each(fixture.previewToggles)("$name", ({ off, targets, value }) => {
    const oracle = targets.length === 0 ? null : targets.some((id) => !off.includes(id));
    expect(oracle).toEqual(value);
    expect(previewToggleArgs(JSON.stringify(off), targets)?.value ?? null).toEqual(value);
  });
});
