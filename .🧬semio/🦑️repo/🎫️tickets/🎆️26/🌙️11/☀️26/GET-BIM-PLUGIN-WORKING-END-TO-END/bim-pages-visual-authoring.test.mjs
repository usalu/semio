import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { test } from "node:test";
import { scenariosV1, optionalScenariosV1, houseExportPhasesV1, pagesBrowserProofV1 } from "./bim-acceptance-runner.mjs";
import { preparePagesVisualChecklistV1, assemblePagesVisualVerdictV1 } from "./bim-pages-visual-authoring.mjs";
import { writeGapReportFixtureV1 } from "./bim-gap-report-fixture.mjs";

const hash = bytes => createHash("sha256").update(bytes).digest("hex");
const encode = value => Buffer.from(JSON.stringify(value));
const generated = fileURLToPath(new URL("./🗑️generated/", import.meta.url));

test("checklist remains pending and verdict requires exact individual approvals", async () => {
  await mkdir(generated, { recursive: true });
  const evidenceDir = await mkdtemp(join(generated, "authoring-"));
  try {
    const png = Buffer.from("iVBORw0KGgoAAAANSUhEUgAAAAIAAAACCAYAAABytg0kAAAAEUlEQVR4AWP8DwQMQMDEAAUAPfgEADYYS7QAAAAASUVORK5CYII=", "base64");
    await mkdir(join(evidenceDir, "gaps-views"));
    const supplied = ["outliner-open-view", "beam-curtain-handles"].map((check, i) => ({group:"gaps-views", check, look:"Inspect view", screenshot:join(evidenceDir, "gaps-views", `${i + 1}-${check}.png`), sha256:hash(png)}));
    for (const row of supplied) await writeFile(row.screenshot, png);
    const { reports, checks: rows, suiteSha256 } = await writeGapReportFixtureV1(evidenceDir, supplied);
    const manifest = encode({status:"pending", checks:rows, reports});
    await writeFile(join(evidenceDir, "visual-review.json"), manifest);
    const candidateSha256 = "a".repeat(64);
    const scenarios = [...scenariosV1.filter(row => row.name !== "house"), ...houseExportPhasesV1, ...optionalScenariosV1].map(row => row.name);
    const browserProofBytes = encode(pagesBrowserProofV1({candidateSha256, componentSha256:"b".repeat(64), sourceCut:"c".repeat(64), provenanceSha256:"d".repeat(64), releaseSha256:"e".repeat(64), visualManifestSha256:hash(manifest), suiteSha256, scenarios}));
    const args = {evidenceDir, candidateSha256, browserProofBytes};
    const checklist = await preparePagesVisualChecklistV1(args);
    assert.deepEqual(checklist.checks.map(row => row.result), rows.map(() => "pending"));
    const approvals = rows.map(({group, check, screenshot, sha256}) => ({group, check, screenshot, sha256, result:"pass"}));
    const assemble = extra => assemblePagesVisualVerdictV1({...args, reviewer:"Reviewer", ...extra});
    await assert.rejects(assemble({}));
    await assert.rejects(assemble({approvals: approvals.slice(1)}));
    await assert.rejects(assemble({approvals:[approvals[0], {...approvals[1], result:"pending"}, ...approvals.slice(2)]}));
    await assert.rejects(assemble({approvals:[approvals[0], {...approvals[1], sha256:"f".repeat(64)}, ...approvals.slice(2)]}));
    assert.deepEqual((await assemble({approvals})).checks, approvals);
    assert.equal(checklist.checks[0].screenshotPath, join(evidenceDir, rows[0].screenshot));
    await writeFile(join(evidenceDir, rows[0].screenshot), "tampered");
    await assert.rejects(preparePagesVisualChecklistV1(args));
    await assert.rejects(assemble({approvals}));
  } finally { await rm(evidenceDir, {recursive:true, force:true}); }
});
