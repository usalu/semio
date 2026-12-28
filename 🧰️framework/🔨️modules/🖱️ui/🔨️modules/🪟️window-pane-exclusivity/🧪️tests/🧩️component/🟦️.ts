import { describe, expect, test } from "vitest";
import Ajv from "ajv/dist/2020.js";
import cases from "../../escape-surface.cases.json";
import schema from "../../escape-surface.schema.json";
import { ESCAPE_RANK_PANEL_V1, ESCAPE_RANK_PANE_V1, escapeSurfaceClaimV1, registerEscapeKeeperV1, registerEscapeSurfaceV1 } from "../../🟦️.ts";

import { registerShellActivityRoot } from "../../../../🧱️elements/🐚️ShellScope/🟦️.tsx";
import owners from "../../escape-owners.json";
import ownerSchema from "../../escape-owners.schema.json";

test("the shell ownership matrix conforms to its schema", () => expect(new Ajv().validate(ownerSchema, owners)).toBe(true));

test.each(owners)("$name", ({ target, popup, kind, claimed }) => {
  const left = document.createElement("section");
  const right = document.createElement("section");
  const nested = document.createElement("section");
  document.body.append(left, right);
  left.append(nested);
  const roots: Record<string, HTMLElement> = { left, right, nested, page: document.body };
  const layer = document.createElement("div");
  if (kind === "menu") layer.setAttribute("role", "menu");
  else layer.setAttribute(`data-${kind}-boundary`, "open");
  roots[popup]!.append(layer);
  const releases = [left, right, nested].map(registerShellActivityRoot);
  const close = registerEscapeSurfaceV1(ESCAPE_RANK_PANEL_V1, () => true);
  try {
    const event = new KeyboardEvent("keydown", { key: "Escape", cancelable: true, bubbles: true });
    roots[target]!.dispatchEvent(event);
    expect(event.defaultPrevented).toBe(claimed);
  } finally {
    close();
    releases.forEach(release => release());
    layer.remove();
    left.remove();
    right.remove();
  }
});

const ranks = { pane: ESCAPE_RANK_PANE_V1, panel: ESCAPE_RANK_PANEL_V1 };

describe("escape surface", () => {
  test("neutral escape surface schema", () => expect(new Ajv().validate(schema, cases)).toBe(true));
  for (const entry of cases.cases) test(entry.name, () => {
    const surfaces = entry.surfaces.map((surface) => ({ id: surface.id, rank: ranks[surface.rank as keyof typeof ranks], handle: () => surface.claims }));
    const winner = escapeSurfaceClaimV1(surfaces, new KeyboardEvent("keydown", { key: "Escape" }));
    expect(winner === null ? null : surfaces.find((surface) => surface === winner)!.id).toBe(entry.winner);
  });
  test("the document arbiter claims Escape in the capture phase before any global handler", () => {
    const seen: string[] = [];
    const global = (event: KeyboardEvent) => seen.push(event.key);
    document.addEventListener("keydown", global);
    const unregister = registerEscapeSurfaceV1(ESCAPE_RANK_PANEL_V1, () => true);
    document.body.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape", cancelable: true, bubbles: true }));
    unregister();
    document.removeEventListener("keydown", global);
    expect(seen).toEqual([]);
  });
  test.each(["input", "textarea"] as const)("a dirty %s takes Escape before its panel", (tag) => {
    const field = document.createElement(tag);
    field.dataset.draftDirty = "true";
    document.body.append(field);
    let received = 0;
    field.addEventListener("keydown", (event) => {
      if (event instanceof KeyboardEvent && event.key === "Escape") received += 1;
    });
    let closed = 0;
    const unregister = registerEscapeSurfaceV1(ESCAPE_RANK_PANEL_V1, () => { closed += 1; return true; });
    try {
      field.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape", cancelable: true, bubbles: true }));
      expect([received, closed]).toEqual([1, 0]);
      field.dataset.draftDirty = "false";
      field.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape", cancelable: true, bubbles: true }));
      expect([received, closed]).toEqual([1, 1]);
    } finally {
      unregister();
      field.remove();
    }
  });
  for (const [name, attributes] of [["popover", { "data-popover-boundary": "p1" }], ["select content", { "data-select-boundary": "s1", "data-slot": "select-content" }], ["context menu", { role: "menu" }]] as const) test(`an open ${name} owns Escape: no pane or panel closes behind it`, () => {
    const popup = document.createElement("div");
    for (const [key, value] of Object.entries(attributes)) popup.setAttribute(key, value);
    document.body.append(popup);
    let closed = 0;
    const unregister = registerEscapeSurfaceV1(ESCAPE_RANK_PANEL_V1, () => { closed++; return true; });
    const event = new KeyboardEvent("keydown", { key: "Escape", cancelable: true, bubbles: true });
    popup.dispatchEvent(event);
    popup.remove();
    document.body.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape", cancelable: true, bubbles: true }));
    unregister();
    expect([closed, event.defaultPrevented]).toEqual([1, false]);
  });
  test("content that keeps Escape for itself receives it and no surface closes", () => {
    let closed = 0;
    let received = 0;
    let keeps = true;
    const count = () => { received++; };
    const unregister = registerEscapeSurfaceV1(ESCAPE_RANK_PANE_V1, () => { closed++; return true; });
    const release = registerEscapeKeeperV1(() => keeps);
    document.body.addEventListener("keydown", count);
    const press = () => document.body.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape", cancelable: true, bubbles: true }));
    press();
    keeps = false;
    press();
    document.body.removeEventListener("keydown", count);
    release();
    unregister();
    expect([received, closed]).toEqual([1, 1]);
  });
});
