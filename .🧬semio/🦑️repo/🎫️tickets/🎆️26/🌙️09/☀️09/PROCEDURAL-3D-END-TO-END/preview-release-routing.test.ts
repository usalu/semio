import { expect, test } from "bun:test";
import Ajv from "ajv";
import fixture from "../../../../../../../✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🛑️preview-cancel.json";

test("preview release and bound retries preserve the actor from the reply correlation", () => {
  const capability = { enum: ["evaluateCancel", "tessellateCancel"] };
  const actor = { type: "string", minLength: 1 };
  const optionalActor = { anyOf: [actor, { type: "null" }] };
  const invocation = { type: "array", items: [actor, capability], minItems: 2, maxItems: 2 };
  const validate = new Ajv({ strict: true }).compile({
    type: "object",
    required: ["id", "brepEvaluationParked", "brepTessellationParked", "mathParked", "brep", "math", "invocations", "pendingActor", "retry"],
    additionalProperties: false,
    properties: {
      id: actor, brepEvaluationParked: { type: "boolean" }, brepTessellationParked: { type: "boolean" }, mathParked: { type: "boolean" }, brep: optionalActor, math: optionalActor,
      invocations: { type: "array", items: invocation }, pendingActor: optionalActor,
      retry: { anyOf: [invocation, { type: "null" }] },
    },
  });
  for (const row of fixture.extensionRelease) {
    expect(validate(row), row.id).toBe(true);
    const contributions = new Map([
      [row.brep, [row.brepEvaluationParked && "evaluateCancel", row.brepTessellationParked && "tessellateCancel"].filter(Boolean)],
      [row.math, row.mathParked ? ["evaluateCancel"] : []],
    ]);
    contributions.delete(null);
    const invocations = Array.from(contributions).flatMap(([address, capabilities]) =>
      capabilities.map((capability) => [address, capability]),
    );
    expect(invocations, row.id).toEqual(row.invocations);
    const echoed = JSON.parse(JSON.stringify({ extensionId: row.pendingActor }));
    const retry = contributions.has(echoed.extensionId) ? [echoed.extensionId, "evaluateCancel"] : null;
    expect(retry, row.id).toEqual(row.retry);
  }
});
