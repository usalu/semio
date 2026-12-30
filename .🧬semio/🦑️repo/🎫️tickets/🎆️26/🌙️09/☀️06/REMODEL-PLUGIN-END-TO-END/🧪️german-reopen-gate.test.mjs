import { test } from "node:test";
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { shellSteps } from "./🧪️remodel-live-journey/📜️shell-steps.mjs";

test("German saved-document gate pins locale and requires reload plus list", async () => {
  const step = shellSteps({ must: (condition, message) => { if (!condition) throw Error(message); } }).find(row => row.id === "shell-reopen-finished-german");
  assert.ok(step);
  const key = "SEMIO_REMODEL_OPEN_ROUTE", old = process.env[key];
  try {
    delete process.env[key];
    let options;
    await assert.rejects(step.run({browser: {newContext: async value => { options = value; throw Error("observed-context"); }}}), /observed-context/);
    assert.equal(options.locale, "de-DE");
    process.env[key] = "list";
    await assert.rejects(step.run({browser: {newContext: async () => { throw Error("unexpected-context"); }}}), /requires reload and saved-list reopen/);
  } finally { if (old === undefined) delete process.env[key]; else process.env[key] = old; }
  const authored = await readFile(new URL("📜️verify-remodel-local-site.mjs", import.meta.url), "utf8");
  for (const group of ["reopen", "webkit-reopen"]) {
    const row = authored.split("\n").find(line => line.includes(`["${group}",`));
    assert.match(row ?? "", /shell-reopen-finished-german/);
  }
  for (const name of ["🐍️release-verify-1226.sh", "🐍️site-journey.sh"]) {
    const script = await readFile(new URL(name, import.meta.url), "utf8");
    assert.match(script, /^\s*(?:verify reopen|go proof) [^\n]*\bshell-reopen-finished-german\b/mu);
  }
});
