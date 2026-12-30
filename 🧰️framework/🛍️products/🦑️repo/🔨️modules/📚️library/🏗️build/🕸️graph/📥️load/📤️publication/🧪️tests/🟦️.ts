/** 📦️ A staged graph publication retains its compact wire bytes, authority and size limits. */
import { expect, test } from "bun:test";
import { createHash } from "node:crypto";
import { mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import Ajv from "ajv";
import schema from "../../../../🧬️schema/📥️authority.json";
import rows from "../../../../👁️observation/🔢️row-table/🧪️tests/📥️authority.json";
import { decodeAuthorityObservationsV1, encodeAuthorityObservationsV1 } from "../../../../👁️observation/🔢️row-table/🟨️.mjs";
import { stageGraphPublicationV1 } from "../🟦️.ts";

const digest = "a".repeat(64);
const graph = { version: 1, projects: { "🧪️": { label: "日本語", text: "é💡".repeat(65540) } }, dependencies: [] };
const authority = {
  version: schema.properties.version.const, module: { implementation: digest, publication: digest }, membership: digest,
  seal: { version: 1, mode: "quiet", rounds: 0, sealedWithLaterChanges: 0, laterChangedOwners: [], membershipMoved: false, admissionMoved: false, owners: { "🧪️": digest } },
};
const observations = decodeAuthorityObservationsV1([...rows.records, ...rows.roots], schema.definitions.ObservationKind.enum);
const graphText = JSON.stringify(graph);
const graphDigest = createHash("sha256").update(graphText).digest("hex");
const authorityText = JSON.stringify({ version: authority.version, module: authority.module, membership: authority.membership, graph: graphDigest, seal: authority.seal }).slice(0, -1) + ',"observations":' + encodeAuthorityObservationsV1(observations, 100000) + "}";

async function withStaging(run: (paths: { graph: string; authority: string }) => Promise<void>) {
  const directory = await mkdtemp(join(tmpdir(), "semio-graph-seal-"));
  try {
    await run({ graph: join(directory, "graph.json"), authority: join(directory, "authority.json") });
  } finally { await rm(directory, { recursive: true, force: true }); }
}

test("stages the exact compact graph bytes and independently validates the authority", async () => {
  await withStaging(async paths => {
    const maximumBytes = Buffer.byteLength(graphText);
    const result = await stageGraphPublicationV1(paths, { graph, authority, observations, maximumBytes, check: () => {} });
    expect(result).toEqual({ graphBytes: maximumBytes, authorityBytes: Buffer.byteLength(authorityText) });
    expect(await readFile(paths.graph, "utf8")).toBe(graphText);
    const serialized = await readFile(paths.authority, "utf8");
    expect(serialized).toBe(authorityText);
    const validate = new Ajv({ strict: false }).compile(schema);
    expect(validate(JSON.parse(serialized)), JSON.stringify(validate.errors)).toBe(true);
  });
});

test("enforces the UTF-8 byte limit and exclusive file creation", async () => {
  await withStaging(async paths => {
    const input = { graph, authority, observations, maximumBytes: Buffer.byteLength(graphText) - 1, check: () => {} };
    await expect(stageGraphPublicationV1(paths, input)).rejects.toThrow("finite publication limit");
    await expect(readFile(paths.authority)).rejects.toMatchObject({ code: "ENOENT" });
  });
  await withStaging(async paths => {
    const small = { version: 1, projects: {}, dependencies: [] };
    const maximumBytes = Buffer.byteLength(authorityText) - 1;
    await expect(stageGraphPublicationV1(paths, { graph: small, authority, observations, maximumBytes, check: () => {} })).rejects.toThrow();
    expect((await readFile(paths.authority)).length).toBeLessThanOrEqual(maximumBytes);
  });
  await withStaging(async paths => {
    await writeFile(paths.graph, "held");
    await expect(stageGraphPublicationV1(paths, { graph, authority, observations, maximumBytes: 1000000, check: () => {} })).rejects.toMatchObject({ code: "EEXIST" });
    expect(await readFile(paths.graph, "utf8")).toBe("held");
  });
});

test("checks cancellation during graph output before opening the authority", async () => {
  await withStaging(async paths => {
    const controller = new AbortController();
    let checks = 0;
    await expect(stageGraphPublicationV1(paths, {
      graph, authority, observations, maximumBytes: 1000000, signal: controller.signal,
      check: () => { if (++checks === 3) controller.abort(Error("stopped by caller")); },
    })).rejects.toThrow("stopped by caller");
    await expect(readFile(paths.authority)).rejects.toMatchObject({ code: "ENOENT" });
  });
});
