import { createHash } from "node:crypto";
import { mkdir, writeFile } from "node:fs/promises";
import { basename, join } from "node:path";
import { expectedGapChecksV1, pagesGapScenariosV1 } from "./bim-acceptance-runner.mjs";

const digest = value => createHash("sha256").update(value).digest("hex");
const png = Buffer.from("iVBORw0KGgoAAAANSUhEUgAAAAIAAAACCAYAAABytg0kAAAAEUlEQVR4AWP8DwQMQMDEAAUAPfgEADYYS7QAAAAASUVORK5CYII=", "base64");

/** 🧪 Creates complete synthetic reports and screenshots for the disposable release-verifier fixtures. */
export async function writeGapReportFixtureV1(root, visuals = []) {
  const given = new Map(visuals.map(row => [row.group + "/" + row.check, row]));
  if (given.size !== visuals.length) throw Error("Duplicate synthetic visual check");
  const reports = [], reviews = new Map();
  for (const scenario of pagesGapScenariosV1) {
    const directory = join(root, scenario.name);
    await mkdir(directory, { recursive: true });
    const checks = [];
    for (const { check, look } of await expectedGapChecksV1(scenario.group, scenario.checks)) {
      if (look === null) {
        checks.push({ check, group: scenario.group, status: "ok", look, screenshot: null });
        continue;
      }
      const key = scenario.group + "/" + check, supplied = given.get(key);
      const screenshot = supplied?.screenshot ?? join(directory, "00-fixture-" + check + ".png");
      if (!supplied) await writeFile(screenshot, png);
      checks.push({ check, group: scenario.group, status: "look", look, screenshot: basename(screenshot) });
      reviews.set(key, { group: scenario.group, check, look, screenshot: scenario.name + "/" + basename(screenshot), sha256: supplied?.sha256 ?? digest(png) });
    }
    const bytes = Buffer.from(JSON.stringify({ url: "http://127.0.0.1:7010", checks }));
    await writeFile(join(directory, "acceptance-gaps.json"), bytes);
    reports.push({ scenario: scenario.name, sha256: digest(bytes) });
  }
  const supplied = [...given.keys()].map(key => {
    const row = reviews.get(key);
    if (!row) throw Error("Synthetic visual check is not in the release scenario matrix");
    return row;
  });
  const { browserSuiteIdentityV1 } = await import("./bim-browser-suite.mjs");
  const suite = await browserSuiteIdentityV1({});
  await writeFile(join(root, "pages-browser-suite.json"), JSON.stringify(suite.manifest, null, 2) + "\n");
  return { reports, suiteSha256: suite.digest, checks: [...supplied, ...[...reviews].filter(([key]) => !given.has(key)).map(([, row]) => row)] };
}
