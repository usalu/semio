import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { createScriptProcessEnvelope, createIssuedResourceControlV1, withScriptProcessEnvelope } from "@semio-tech/process/routing";
import cases from "./growth-command.json";
import { observeRepositoryImageHoldersV1, repositoryImageCommandRunnerV1 } from "../../📥️opening/♻️reset/🧰️maintenance/🟦️.ts";
import holderCases from "./holder-census.json";

test("holder census admits only stable complete observations", async () => {
  const oracle = new Database(":memory:");
  try {
    for (const row of holderCases) {
      let reads = 0;
      const observed = await observeRepositoryImageHoldersV1(async () => reads++ === 0 ? row.before : row.after, async () => row).then(() => true, () => false);
      const independent = oracle.query<{ admit: number }, [string, string, string | null, string, number, string]>("select (?1 <> '' and ?1 = ?2 and ?3 is null and ?4 = '' and ((?5 = 0 and ?6 = 'p42'||char(10)||'cworker'||char(10)||'f3'||char(10)) or (?5 = 1 and ?6 = ''))) admit").get(row.before, row.after, row.signal, row.stderr, row.status, row.stdout);
      expect(observed, row.name).toBe(row.admit);
      expect(observed, row.name).toBe(Boolean(independent?.admit));
    }
  } finally { oracle.close(); }
});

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
