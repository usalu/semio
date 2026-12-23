/** 🔧️ Third-party oracle of `forms-1-mutate`: fast-json-patch derives every applied document and Ajv admits every event; the Rust law replays the same vectors. */
import { expect, test } from "bun:test";
import Ajv from "ajv";
import { applyPatch, compare, type Operation } from "fast-json-patch";
import { artifactReferenceSchema } from "@semio-tech/framework/schema/artifact-reference";
import definitionSchema from "../../../📝️definition/🔣️.json";
import fixture from "../../../../🧪️tests/🧫️fixtures/🧬️mutations/🔧collection-edits/🔣️.json";
import createStepSchema from "../../🌱create-step/🧬️schema/🔣️.json";
import deleteStepSchema from "../../🗑️delete-step/🧬️schema/🔣️.json";
import reorderStepSchema from "../../🔀reorder-step/🧬️schema/🔣️.json";
import renameStepSchema from "../../✏️rename-step/🧬️schema/🔣️.json";
import changeStepDescriptionSchema from "../../📝change-step-description/🧬️schema/🔣️.json";
import createBlockSchema from "../../➕create-block/🧬️schema/🔣️.json";
import deleteBlockSchema from "../../➖delete-block/🧬️schema/🔣️.json";
import moveBlockToStepSchema from "../../📦move-block-to-step/🧬️schema/🔣️.json";
import replaceBlockSchema from "../../🔁replace-block/🧬️schema/🔣️.json";
import changeBlockFieldSchema from "../../🎛️change-block-field/🧬️schema/🔣️.json";
import changeFormTitleSchema from "../../🏷️change-form-title/🧬️schema/🔣️.json";

const schemas: Record<string, object> = { createStep: createStepSchema, deleteStep: deleteStepSchema, reorderStep: reorderStepSchema, renameStep: renameStepSchema, changeStepDescription: changeStepDescriptionSchema, createBlock: createBlockSchema, deleteBlock: deleteBlockSchema, moveBlockToStep: moveBlockToStepSchema, replaceBlock: replaceBlockSchema, changeBlockField: changeBlockFieldSchema, changeFormTitle: changeFormTitleSchema };

test("fast-json-patch reproduces every applied forms-1-mutate vector and Ajv admits its event", () => {
  const ajv = new Ajv({ strict: false }).addSchema(artifactReferenceSchema).addSchema(definitionSchema);
  expect(fixture.cases.map((row) => row.mutation.mutation).sort()).toEqual(Object.keys(schemas).sort());
  for (const row of fixture.cases) {
    expect(ajv.validate(schemas[row.mutation.mutation]!, row.mutation), `${row.name}: ${ajv.errorsText()}`).toBe(true);
    const applied = applyPatch(structuredClone(fixture.before), row.patch as Operation[], true, false).newDocument;
    expect(applied, row.name).toEqual(row.after as typeof applied);
    expect(compare(fixture.before, row.after), row.name).not.toEqual([]);
  }
});
