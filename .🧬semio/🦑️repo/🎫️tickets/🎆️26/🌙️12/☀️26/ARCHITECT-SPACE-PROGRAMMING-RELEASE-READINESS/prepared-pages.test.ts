import { expect,test } from "bun:test";
import { createHash } from "node:crypto";
import { mkdir,mkdtemp,rm,writeFile } from "node:fs/promises";
import { join } from "node:path";
import { preparedProgrammingCohortV1, verifyPreparedProgrammingPageV1 } from "./prepared-pages.ts";

const digest = (body: string) => createHash("sha256").update(body).digest("hex");
test("a finished native preparation supplies an exact single Programming export", async () => {
  const generated = join(import.meta.dir, "🗑️generated");
  const directory = await mkdtemp(join(generated, "pr-"));
  const body = "source-free browser artifact";
  try {
    const page = join(directory, "play");
    await mkdir(page);
    const manifest = JSON.stringify({ version: 1, mode: "release", family: "play", files: [
      { path: "index.html", bytes: Buffer.byteLength(body), sha256: digest(body) },
    ] });
    const cohort = JSON.stringify({ version: 1, mode: "release", pages: [{ family: "play", manifestSha256: digest(manifest) }] });
    await writeFile(join(page, "index.html"), body);
    await writeFile(join(page, "🧾️page.json"), manifest);
    await writeFile(join(directory, "🔣️cohort.json"), cohort);
    const command = "repo tools exec --light repo -- ./📜️script.ts site programming prepare " + directory;
    const output = "Play standalone verified cohort " + digest(cohort) + "\nPlay export complete: 1 families in " + directory + "; rules in " + join(directory, "🔣️cdn.json") + "\n";
    expect(preparedProgrammingCohortV1(command.slice(0, 160), output, generated)).toEqual({ directory, cohort: digest(cohort) });
    const funded = "repo capacity run --memory=4864 --cpu=2 --jobs=1 -- " + command;
    expect(preparedProgrammingCohortV1(funded.slice(0, 160), output, generated)).toEqual({ directory, cohort: digest(cohort) });
    expect(() => preparedProgrammingCohortV1(funded.replace("--jobs=1", "--bogus=1"), output, generated)).toThrow();
    expect(preparedProgrammingCohortV1(command + " --small-heap", output, generated)).toEqual({ directory, cohort: digest(cohort) });
    expect(() => preparedProgrammingCohortV1(command + " --unrecognized-profile", output, generated)).toThrow();
    expect(() => preparedProgrammingCohortV1(command, output.replace(directory, join(generated, "..", "foreign")), generated)).toThrow();
    await expect(verifyPreparedProgrammingPageV1(directory, digest(cohort))).resolves.toBe(page);
    await writeFile(join(page, "index.html"), body.toUpperCase());
    await expect(verifyPreparedProgrammingPageV1(directory, digest(cohort))).rejects.toThrow("index.html");
    await writeFile(join(page, "index.html"), body);
    await writeFile(join(page, "unexpected.txt"), "");
    await expect(verifyPreparedProgrammingPageV1(directory, digest(cohort))).rejects.toThrow("unexpected.txt");
  } finally { await rm(directory, { recursive: true, force: true }); }
});
