import { expect, test } from "bun:test";
import Ajv from "ajv";

const read = (path: string) => Bun.file(new URL(path, import.meta.url)).json();

test("every refusal a turn phase reports is the job verdict's code and has a sentence in both languages", async () => {
  const law = await read("../🧫️fixtures/🔣️.json");
  expect(new Ajv({ strict: true, allowUnionTypes: true }).compile(await read("../🧬️schema/🔣️.json"))(law)).toBe(true);
  const verdict = await read("../../../../../../../../🔨️modules/🧵️job/🚧️turn-verdict/🧫️fixtures/🔣️.json");
  const sentences = await read("../../../../../📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🏷️labels/🚧️turn-refusal/🔣️.json");
  for (const row of law.phases) {
    const oracle = verdict.containment.find((entry: { cause: string }) => entry.cause === row.cause);
    if (oracle) expect(row.code).toBe(oracle.code);
    if (row.code?.startsWith("turn.")) for (const language of ["en", "de"]) expect(sentences[row.code][language].length).toBeGreaterThan(0);
  }
});
