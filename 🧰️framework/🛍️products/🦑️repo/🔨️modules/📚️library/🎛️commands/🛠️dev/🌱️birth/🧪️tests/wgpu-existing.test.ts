import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import schema from "../🧬️schema/🔣️.json";
import fixture from "./🧫️fixtures/wgpu-existing.json";
import { rootDevPlaygroundRequestV1 } from "../📨️playground-request/🟦️.ts";

test("retained WGPU renderer supports only the exact Shooting prototype selection", () => {
  const database = new Database(":memory:");
  try {
    const oracle = database.query("select $variant = 'shooting' and $renderer = 'wgpu' and $profile = 'prototype' and length($digest) = 64 and $digest not glob '*[^a-f0-9]*' and $extra is null as accepted");
    const validate = new Ajv({strict: false}).compile(schema.$defs.PlaygroundRequest);
    for (const [variant, renderer, profile, existing, digest, extra, accepted] of fixture.cases) {
      const flags = [...(existing ? ["--serve-existing"] : []), ...(digest ? ["--renderer-source-cut=" + digest] : [])];
      const optional = extra === "publishedEmitter" ? "a".repeat(64) + ":" + "b".repeat(64) + ":" + "c".repeat(64) : true;
      if (extra === "sourceCut") flags.push("--source-cut");
      if (extra === "freshLane") flags.push("--fresh-lane");
      if (typeof optional === "string") flags.push("--published-emitter", optional);
      const request = {variant, renderer, profile, ...(existing ? {serveExisting: true} : {}), ...(digest ? {rendererSourceCutDigest: digest} : {}), ...(typeof extra === "string" ? {[extra]: optional} : {})};
      expect(Boolean((oracle.get({$variant: String(variant), $renderer: String(renderer), $profile: String(profile), $digest: digest === null ? null : String(digest), $extra: extra === null ? null : String(extra)}) as {accepted: number | null}).accepted)).toBe(accepted);
      expect(validate(request)).toBe(accepted);
      const parsed = rootDevPlaygroundRequestV1(["dev", "playground", String(variant), String(renderer), String(profile), ...flags]);
      expect(Boolean(parsed)).toBe(accepted);
      if (parsed) expect(parsed.rendererSourceCutDigest).toBe(digest);
    }
    const cut = "--renderer-source-cut=" + "a".repeat(64);
    expect(rootDevPlaygroundRequestV1(["dev", "playground", "shooting", "wgpu", "prototype", "--serve-existing", cut, cut])).toBeNull();
    expect(rootDevPlaygroundRequestV1(["dev", "playground", "shooting", "react", "prototype", "--serve-existing"])).toMatchObject({serveExisting: true});
  } finally { database.close(); }
});
