/** 🎯️ Window selection over the language-agnostic manifest fixture `🧫️fixtures/🎯️window-selection.json`; the Rust twin is the manifest `🔬️window-selection` law. A window kind that declares no interaction domain has no selection and is offered none of the six framework interaction verbs. */
import { readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";
import { resolveWindowActions, windowKindHasSelection } from "@semio-tech/framework";

type Row = { id: string; kind: string };
const shared = JSON.parse(readFileSync(resolve(dirname(fileURLToPath(import.meta.url)), "../../../../../../../🔨️modules/🛂️manifest/🧪️tests/🧫️fixtures/🎯️window-selection.json"), "utf8")) as {
  app: { actions: Row[]; windowKinds: { id: string; interactions: string[]; actions: Row[] }[] };
  offered: Record<string, string[]>;
  hasSelection: Record<string, boolean>;
};

describe("🎯️ window selection", () => {
  const app = { actions: shared.app.actions.map((row) => ({ ...row, inPalette: true })), windowKinds: shared.app.windowKinds.map((kind) => ({ ...kind, actions: kind.actions.map((row) => ({ ...row, inPalette: true })) })) };
  for (const kind of app.windowKinds) {
    it(`offers ${kind.id} exactly the rows of the shared fixture`, () => {
      expect(resolveWindowActions(app as never, kind as never).map((action) => action.id).sort()).toEqual([...shared.offered[kind.id]!].sort());
      expect(windowKindHasSelection(kind)).toBe(shared.hasSelection[kind.id]);
    });
  }
});
