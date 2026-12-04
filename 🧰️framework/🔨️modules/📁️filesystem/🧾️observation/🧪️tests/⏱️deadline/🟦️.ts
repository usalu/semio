import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { mkdtemp, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { FileObservationErrorV1, observePhysicalFileV1 } from "../../🟦️.ts";
import schema from "../../🧬️schema/🔣️.json";
import fixture from "./🔣️.json";

test("identifies which physical checkpoint expired without replacing the owned error", async () => {
  const output = process.env.SEMIO_TEST_ARTIFACT_DIR;
  if (!output) throw new Error("Owned test artifact directory required");
  using sqlite = new Database(":memory:");
  const checkpoints = sqlite.query<{ check: number; checkpoint: string }, {
    $content: string; $chunk: number; $operations: string;
  }>(`
    WITH RECURSIVE chunk(n) AS (
      SELECT 1
      UNION ALL SELECT n + 1 FROM chunk WHERE n * $chunk < length(CAST($content AS BLOB))
    )
    SELECT row_number() OVER (ORDER BY operation.key, chunk.n, checkpoint.key) AS "check",
      checkpoint.value AS checkpoint
    FROM json_each($operations) AS operation
    JOIN chunk ON chunk.n = 1 OR COALESCE(operation.value ->> 'perChunk', 0) = 1
    JOIN json_each(operation.value -> 'checkpoints') AS checkpoint
    ORDER BY "check"
  `).all({ $content: fixture.content, $chunk: fixture.chunkBytes, $operations: JSON.stringify(fixture.operations) });
  expect(checkpoints.filter(({ check }) => fixture.examples.some(example => example.check === check))).toEqual(fixture.examples);
  const directory = await mkdtemp(join(output, "file-observation-deadline-"));
  const path = join(directory, "input");
  try {
    await writeFile(path, fixture.content);
    for (const { check, checkpoint } of checkpoints) {
      expect(schema.definitions.deadlineCheckpoint.enum).toContain(checkpoint);
      let observed = 0;
      let refused: unknown;
      try {
        await observePhysicalFileV1(path, {
          maxBytes: Buffer.byteLength(fixture.content),
          maxWork: 7,
          chunkBytes: fixture.chunkBytes,
          cancelled: () => false,
          remainingMs: () => ++observed === check ? 0 : 1000,
          onProgress: () => {},
        });
      } catch (error) {
        refused = error;
      }
      if (!(refused instanceof FileObservationErrorV1)) throw refused ?? new Error("Observation did not expire");
      expect({ code: refused.code, path: refused.path, checkpoint: refused.checkpoint }).toEqual({ code: "deadline", path, checkpoint });
      expect((refused as Error).message).toContain("Physical file observation: deadline: " + path);
      expect((refused as Error).message).toContain(checkpoint);
    }
  } finally {
    await rm(directory, { recursive: true, force: true });
  }
});
