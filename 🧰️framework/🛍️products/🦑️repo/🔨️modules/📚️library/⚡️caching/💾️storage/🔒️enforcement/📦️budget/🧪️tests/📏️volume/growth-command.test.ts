import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { createScriptProcessEnvelope, createIssuedResourceControlV1, withScriptProcessEnvelope } from "@semio-tech/process/routing";
import cases from "./growth-command.json";
import { repositoryImageCommandRunnerV1 } from "../../📥️opening/♻️reset/🧰️maintenance/🟦️.ts";

test("the image command deadline is issued through the Original capture", async () => {
  const oracle = new Database(":memory:");
  try {
    await withScriptProcessEnvelope(createScriptProcessEnvelope({ version: 1, owner: "cache:image-grow-law", maximumElapsedMilliseconds: 0 }, {}, Date.now()), async original => {
      const control = createIssuedResourceControlV1(original, "cache:image-grow-law", 10_000);
      const runner = repositoryImageCommandRunnerV1(control, process.cwd(), { maximumBytes: 4096, maximumLines: 16 });
      for (const row of cases) {
        const cancellation = new AbortController();
        const reason = new Error("bounded image command canceled");
        if (row.cancelled) cancellation.abort(reason);
        const observed = await runner(process.execPath, ["-e", "console.log("+JSON.stringify(row.output)+")"], cancellation.signal)
          .then(output => output.trim(), error => {
            expect(error).toBe(reason);
            return null;
          });
        const independent = oracle.query<{ value: string | null }, [number, string]>("select case when ?1 then null else ?2 end value").get(Number(row.cancelled), row.output);
        expect(observed).toEqual((independent?.value) as never);
      }
    });
  } finally {
    oracle.close();
  }
}, 15_000);
