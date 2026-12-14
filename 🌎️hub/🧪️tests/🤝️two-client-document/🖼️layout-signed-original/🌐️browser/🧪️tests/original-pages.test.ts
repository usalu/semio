import { Database } from "bun:sqlite";
import { expect, test } from "bun:test";
import fixture from "./🔣️original-pages.json" with {type:"json"};
import { exactOriginalPages, socketFrames } from "../socket.mjs";

test("accepted pages agree with an independent SQLite comparison", () => {
  const store = new Database(":memory:");
  try {
    const check = store.query(`WITH pages AS (
      SELECT key AS ordinal, json_extract(value, '$[0]') AS offset, json_extract(value, '$[1]') AS bytes FROM json_each($pages)
    ), ranges AS (SELECT *, coalesce(sum(length(bytes) / 2) OVER (ORDER BY ordinal ROWS BETWEEN UNBOUNDED PRECEDING AND 1 PRECEDING), 0) AS expected_offset FROM pages)
    SELECT coalesce(sum(length(bytes)), 0) = length($bytes) AND
      coalesce(min(offset = expected_offset AND length(bytes) BETWEEN 2 AND $max * 2 AND bytes = substr($bytes, offset * 2 + 1, length(bytes))), 0) AS accepted FROM ranges
    `);
    for (const row of fixture.cases) {
      expect(Boolean(check.get({ $pages: JSON.stringify(row.pages), $bytes: fixture.hex, $max: fixture.pageBytes }).accepted)).toBe(row.valid);
      const selectedSocket = {}, unrelatedSocket = {};
      const selected = row.pages.map(([offset, data]) => ({ socket: selectedSocket, frame: { OriginalPage: { request_id: 7, offset, bytes: Buffer.from(data, "hex") } } }));
      const unrelated = { socket: unrelatedSocket, frame: { OriginalPage: { request_id: 7, offset: 0, bytes: Buffer.from(fixture.hex, "hex") } } };
      const pages = socketFrames([unrelated, ...selected], selectedSocket, "OriginalPage");
      const verify = () => exactOriginalPages(pages, 7, Buffer.from(fixture.hex, "hex"), { maximumPageBytes: fixture.pageBytes });
      if (row.valid) expect(verify()).toEqual({ ranges: [{offset:0,length:2},{offset:2,length:2},{offset:4,length:1}], passes: 1 });
      else expect(verify).toThrow();
    }
  } finally { store.close(); }
});

test("accepted replay ranges agree with SQLite's per-source offset and two-pass ceiling", () => {
  const store = new Database(":memory:");
  try {
    const check = store.query(`WITH pages AS (
      SELECT key AS ordinal, json_extract(value, '$[0]') AS offset, json_extract(value, '$[1]') AS bytes FROM json_each($pages)
    ), ranges AS (SELECT *, coalesce(sum(length(bytes) / 2) OVER (ORDER BY ordinal ROWS BETWEEN UNBOUNDED PRECEDING AND 1 PRECEDING), 0) % (length($bytes) / 2) AS expected_offset FROM pages)
    SELECT CASE WHEN sum(length(bytes)) <= 2 * length($bytes) AND
      min(offset = expected_offset AND length(bytes) BETWEEN 2 AND $max * 2 AND bytes = substr($bytes, offset * 2 + 1, length(bytes)))
      THEN sum(length(bytes)) / length($bytes) END AS passes FROM ranges
    `);
    for (const row of fixture.replays) {
      expect(check.get({ $pages: JSON.stringify(row.pages), $bytes: fixture.hex, $max: fixture.pageBytes }).passes).toBe(row.passes);
      const pages = row.pages.map(([offset, data]) => ({ request_id: 7, offset, bytes: Buffer.from(data, "hex") }));
      const verify = () => exactOriginalPages(pages, 7, Buffer.from(fixture.hex, "hex"), { maximumPageBytes: fixture.pageBytes, readLoan: true });
      if (row.passes === null) expect(verify).toThrow();
      else expect(verify().passes).toBe(row.passes);
    }
  } finally { store.close(); }
});
