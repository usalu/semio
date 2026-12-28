/** 🚧️ TypeScript twin of the guest's Undo/Redo availability law, driven by the SAME fixture (`🧫️history-availability`):
 * Ajv validates it, lodash answers the expected codes independently, the shell projection names the same codes and the
 * menu bar disables the two rows with the reason in both languages. */
import { describe, expect, it } from "vitest";
import Ajv from "ajv";
import _ from "lodash";
import { historyNotice } from "@semio-tech/framework";
import { uiDataLabel } from "@semio-tech/ui-react";
import fixture from "../../../../../../🔌️plugin/🧪️tests/🧫️fixtures/🧫️history-availability/🔣️.json";
import { EMPTY_SHELL_HISTORY_PROJECTION_V1, historyStepBlockV1, type ShellHistoryProjectionV1 } from "../../🔩️plumbing/🟦️.ts";
import { menuBarRows } from "../../../🍔️MenuBar/🟦️.tsx";

const code = { enum: [null, "history.nothing-to-undo", "history.undo-of-another-author", "history.nothing-to-redo"] };
const validate = new Ajv({ strict: true, allErrors: true }).compile({
  type: "object", additionalProperties: false, required: ["cases"],
  properties: { cases: { type: "array", minItems: 1, items: { type: "object", additionalProperties: false, required: ["name", "canUndo", "canRedo", "rows", "undo", "redo"], properties: {
    name: { type: "string" }, canUndo: { type: "boolean" }, canRedo: { type: "boolean" }, undo: code, redo: code,
    rows: { type: "array", items: { type: "object", additionalProperties: false, required: ["applied", "author", "revertible"], properties: { applied: { type: "boolean" }, author: { type: ["string", "null"] }, revertible: { type: "boolean" } } } },
  } } } },
});

const projection = (row: (typeof fixture.cases)[number]): ShellHistoryProjectionV1 => ({
  ...EMPTY_SHELL_HISTORY_PROJECTION_V1,
  canUndo: row.canUndo,
  canRedo: row.canRedo,
  entries: Object.fromEntries(row.rows.map((entry, index) => [`edit:${index}`, { seq: index + 1, editId: `edit-${index}`, applied: entry.applied, revertible: entry.revertible, ...(entry.author === null ? {} : { author: entry.author }) }])) as never,
});

describe("undo and redo availability", () => {
  it("the fixture satisfies its contract and lodash answers the same codes", () => {
    expect(validate(fixture), JSON.stringify(validate.errors)).toBe(true);
    for (const row of fixture.cases) {
      const others = _.some(row.rows, (entry) => entry.applied && entry.author !== null && !entry.revertible);
      expect(row.undo, row.name).toBe(row.canUndo ? null : others ? "history.undo-of-another-author" : "history.nothing-to-undo");
      expect(row.redo, row.name).toBe(row.canRedo ? null : "history.nothing-to-redo");
    }
  });

  it("the shell names the same codes and leaves an unread history enabled", () => {
    for (const row of fixture.cases) expect([historyStepBlockV1(projection(row), "undo"), historyStepBlockV1(projection(row), "redo")], row.name).toEqual([row.undo, row.redo]);
    expect([historyStepBlockV1(EMPTY_SHELL_HISTORY_PROJECTION_V1, "undo"), historyStepBlockV1(EMPTY_SHELL_HISTORY_PROJECTION_V1, "redo")]).toEqual([null, null]);
  });

  it("a blocked menu row is disabled and says why in English and German", () => {
    for (const locale of ["en", "de"] as const) {
      const reason = historyNotice("history.undo-of-another-author")![locale];
      const entries = new Map([["command.undo", { id: "command.undo", label: "Undo", disabled: true, reason, onSelect: () => {} }]]);
      const [row] = menuBarRows({ id: "edit", label: { en: "Edit", de: "Bearbeiten" }, sections: [["command.undo"]] } as never, entries, new Map());
      expect(row).toMatchObject({ disabled: true, reason: uiDataLabel(reason) });
    }
  });
});
