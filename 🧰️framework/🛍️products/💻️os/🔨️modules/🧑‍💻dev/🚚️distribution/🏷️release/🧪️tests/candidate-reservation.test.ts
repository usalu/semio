import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { mkdir, mkdtemp, readFile, readdir, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { PACKED_SITE_POLICY_V1, packedSiteManifestTextV1 } from "../../../../🔌️plugin/🌐️browser-bundle/📦️distribution/🗜️packed/🟦️.ts";
import { prepareReleaseV1, releaseSiteV1 } from "../🟦️.ts";
import fixture from "./candidate-reservation.json" with { type: "json" };

const site = {...releaseSiteV1("draw"), icons: [], social: undefined, readme: undefined};
const digest = (body: string) => createHash("sha256").update(body).digest("hex");

test("two publishers cannot stage into the same empty candidate", async () => {
  const root = await mkdtemp(join(process.env.SEMIO_TICKET_DIR ?? tmpdir(), "draw-candidate-reservation-"));
  const output = join(root, "candidate");
  try {
    const sections = await Promise.all(fixture.distributions.map(async ({ name, entry }) => {
      const source = join(root, name);
      await mkdir(join(source, "assets"), {recursive:true});
      await writeFile(join(source, "index.html"), fixture.html);
      await writeFile(join(source, "assets/draw.js"), entry);
      await writeFile(join(source, PACKED_SITE_POLICY_V1.manifestFile), packedSiteManifestTextV1([]));
      return source;
    }));
    await mkdir(output);
    const results = await Promise.allSettled(sections.map(source => prepareReleaseV1({source, output, site})));
    const winners = results.flatMap((result, index) => result.status === "fulfilled" ? [{candidate: result.value, index}] : []);
    assert.equal(winners.length, 1, "an empty candidate must admit only one publisher");
    for (const result of results) if (result.status === "rejected") assert.match(String(result.reason), /publication already running|release folder/iu);
    const { candidate, index } = winners[0]!;
    const expected = fixture.distributions[index]!.entry;
    assert.equal(await readFile(join(output, "assets/draw.js"), "utf8"), expected);
    assert.equal(candidate.release.files.find(row => row.path === "assets/draw.js")?.sha256, digest(expected));
    await candidate.publishReceipt();
    const installed = await readdir(output);
    assert.ok(installed.includes(".semio-site.json"));
  } finally { await rm(root,{recursive:true,force:true}); }
});

test("rejecting an occupied candidate preserves its existing file tree", async () => {
  const root = await mkdtemp(join(process.env.SEMIO_TICKET_DIR ?? tmpdir(), "draw-candidate-existing-"));
  try {
    const output = join(root,"candidate");
    await mkdir(output);
    const held = join(output, fixture.retained.path);
    await writeFile(held, fixture.retained.content);
    await assert.rejects(prepareReleaseV1({source: join(root,"unused"),output,site}), /release folder must be empty/iu);
    assert.deepEqual(await readdir(output), [fixture.retained.path]);
    assert.equal(await readFile(held,"utf8"), fixture.retained.content);
  } finally { await rm(root,{recursive:true,force:true}); }
});

test("missing input releases the reservation without publishing any files", async () => {
  const root = await mkdtemp(join(process.env.SEMIO_TICKET_DIR ?? tmpdir(), "draw-candidate-failure-"));
  try {
    const output = join(root,"candidate");
    await assert.rejects(prepareReleaseV1({source: join(root,"missing"),output,site}), {code:"ENOENT"});
    assert.deepEqual(await readdir(output), []);
    await assert.rejects(prepareReleaseV1({source: join(root,"missing"),output,site}), {code:"ENOENT"});
  } finally { await rm(root,{recursive:true,force:true}); }
});
