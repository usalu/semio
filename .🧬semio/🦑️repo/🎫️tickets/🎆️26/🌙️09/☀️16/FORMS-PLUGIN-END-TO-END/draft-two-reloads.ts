import Ajv from "ajv";
import fixture from "./draft-two-reloads.json" with { type: "json" };

const { createPendingInputsV1 } = await import(process.cwd() + "/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/✍️pending-inputs/🟦️.ts");
const data = new Map<string, string>();
const storage = { getItem: (key: string) => data.get(key) ?? null, setItem: (key: string, value: string) => void data.set(key, value), removeItem: (key: string) => void data.delete(key) };
const key = JSON.stringify([fixture.person, fixture.document, fixture.window, fixture.field]);
const first = createPendingInputsV1(storage, null, () => 1_000);
first.note(key, fixture.value, fixture.base);
first.handOver();
const next = createPendingInputsV1(storage, null, () => 1_001);
const firstReload = next.take(key, fixture.base);
const third = createPendingInputsV1(storage, null, () => 1_002);
const secondReload = third.take(key, fixture.base);
const actual = [firstReload, secondReload];
const validate = new Ajv().compile({ type: "array", minItems: 2, maxItems: 2, items: [{ const: fixture.expectedReloads[0] }, { const: fixture.expectedReloads[1] }] });
const preserved = validate(actual);
console.log(JSON.stringify({ case: fixture.name, expected: fixture.expectedReloads, actual, independentSchemaPass: preserved }));
if (!preserved) throw new Error("An interrupted recovery must leave the draft available on the following reload.");
