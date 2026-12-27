/** 🧪️ The guide events against the cases shared with Rust; ajv independently checks every payload. */
import Ajv from "ajv";
import { expect, test } from "bun:test";
import { drawingWordsOf } from "../../../🔢️words/🟦️.ts";
import fixture from "../../../../🧪️tests/🧫️fixtures/🧬️guide-events/🔣️.json";
import type { DrawingGuides } from "../../../📏️guide/🟦️.ts";
import { diff as createDiff } from "../../../../../🏷️metadata/🧬️schema/🧬️mutations/➕️create-guide/🔺️diff/🟦️.ts";
import { inverse as createInverse } from "../../../../../🏷️metadata/🧬️schema/🧬️mutations/➕️create-guide/↩️inverse/🟦️.ts";
import createSchema from "../../../../../🏷️metadata/🧬️schema/🧬️mutations/➕️create-guide/🧬️schema/🔣️.json";
import { diff as moveDiff } from "../../../../../🏷️metadata/🧬️schema/🧬️mutations/↔️move-guide/🔺️diff/🟦️.ts";
import { inverse as moveInverse } from "../../../../../🏷️metadata/🧬️schema/🧬️mutations/↔️move-guide/↩️inverse/🟦️.ts";
import moveSchema from "../../../../../🏷️metadata/🧬️schema/🧬️mutations/↔️move-guide/🧬️schema/🔣️.json";
import { diff as setDiff } from "../../../../../🏷️metadata/🧬️schema/🧬️mutations/🔐️set-guide-locked/🔺️diff/🟦️.ts";
import { inverse as setInverse } from "../../../../../🏷️metadata/🧬️schema/🧬️mutations/🔐️set-guide-locked/↩️inverse/🟦️.ts";
import setSchema from "../../../../../🏷️metadata/🧬️schema/🧬️mutations/🔐️set-guide-locked/🧬️schema/🔣️.json";
import { diff as deleteDiff } from "../../../../../🏷️metadata/🧬️schema/🧬️mutations/🗑️delete-guide/🔺️diff/🟦️.ts";
import { inverse as deleteInverse } from "../../../../../🏷️metadata/🧬️schema/🧬️mutations/🗑️delete-guide/↩️inverse/🟦️.ts";
import deleteSchema from "../../../../../🏷️metadata/🧬️schema/🧬️mutations/🗑️delete-guide/🧬️schema/🔣️.json";

const ajv = new Ajv({ strict: false });
const events = {
  createGuide: { diff: createDiff, inverse: createInverse, valid: ajv.compile(createSchema) },
  moveGuide: { diff: moveDiff, inverse: moveInverse, valid: ajv.compile(moveSchema) },
  setGuideLocked: { diff: setDiff, inverse: setInverse, valid: ajv.compile(setSchema) },
  deleteGuide: { diff: deleteDiff, inverse: deleteInverse, valid: ajv.compile(deleteSchema) },
};
const guides = drawingWordsOf(fixture.guides) as DrawingGuides;

for (const row of fixture.cases) test(row.name, () => {
  const event = events[row.mutation.mutation as keyof typeof events];
  expect(event.valid(row.mutation)).toBe(row.code !== "mutation.invariant");
  const outcome = event.diff(row.mutation as never, guides);
  expect(outcome.code).toBe(row.code);
  expect(outcome.entries).toEqual(drawingWordsOf(row.entries) as never);
  expect(event.inverse(row.mutation as never, guides)).toEqual(row.inverse);
});
