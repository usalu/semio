import {expect, test} from "bun:test";
import {isIP} from "node:net";
import vectors from "./🔣️.json";

test("the bootstrap source choices match the platform URL and IP parsers", () => {
 for (const row of vectors) {
  let target: URL | undefined;
  if (/^[a-z]+:\/\/[^/]/u.test(row.url) && !row.url.includes("\\")) {
   try { target = new URL(row.url); } catch {}
  }
  const host = target?.hostname.replace(/^\[|\]$/gu, "") ?? "";
  const local = host === "localhost" || (isIP(host) === 4 && host.startsWith("127."))
   || host === "::1" || (isIP(host) === 6 && host.startsWith("::ffff:7f"));
  expect(target?.protocol === "https:" || (target?.protocol === "http:" && local), row.url).toBe(row.accepted);
  if (row.accepted) expect(local, row.url).toBe(row.local);
 }
});
