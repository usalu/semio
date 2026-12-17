import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { admitHubChildFrameV1 } from "../../../../../../../🌎️hub/🚀️local-bootstrap/👷️dev-owner/📸️child/🟦️.ts";
import cases from "./hub-child-frame-vectors.json" with { type: "json" };

test("the held Hub child accepts only its exact parent, nonce, roots and digest", () => {
  const expected = { parent: 300, nonce: "a".repeat(64), workspace: "/repo/live", overlay: "/repo/overlay" };
  const digest = "b".repeat(64);
  const args = ["http://127.0.0.1:8789", "--packages", "stdio,gis,sourcing", "--source-cut=" + digest];
  const base = { version: 1, ...expected, digest, args };
  const mutations: Record<string, object> = {
    none: {}, parent: { parent: 301 }, nonce: { nonce: "c".repeat(64) },
    workspace: { workspace: "/repo/other" }, overlay: { overlay: "/repo/live" },
    digest: { digest: "d".repeat(64) }, argument: { args: args.slice(0, -1) },
    extra: { unissued: true },
  };
  using db = new Database(":memory:");
  const oracle = db.query<{ accepted: number }, [string, number, string, string, string]>(`
    select json_extract(?1,'$.parent')=?2 and json_extract(?1,'$.nonce')=?3
      and json_extract(?1,'$.workspace')=?4 and json_extract(?1,'$.overlay')=?5
      and json_extract(?1,'$.args[#-1]')='--source-cut='||json_extract(?1,'$.digest')
      and (select count(*) from json_each(?1))=7 as accepted
  `);
  for (const row of cases) {
    const frame = { ...base, ...mutations[row.mutation] };
    expect(Boolean(oracle.get(JSON.stringify(frame), expected.parent, expected.nonce, expected.workspace, expected.overlay)?.accepted)).toBe(row.accepted);
    const accept = () => admitHubChildFrameV1(frame, expected);
    if (row.accepted) expect(accept()).toEqual(base);
    else expect(accept).toThrow();
  }
});
