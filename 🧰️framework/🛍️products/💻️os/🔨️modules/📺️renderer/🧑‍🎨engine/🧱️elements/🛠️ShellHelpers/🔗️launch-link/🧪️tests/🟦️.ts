/** 🧪️ Launch links against shared fixtures, with node:zlib and Ajv as oracles. */
import { describe, expect, test } from "bun:test";
import Ajv from "ajv";
import { deflateRawSync, inflateRawSync } from "node:zlib";
import { LAUNCH_LINK_MAXIMUM_CHARS, LAUNCH_LINK_SCHEMA, copyLaunchLink, launchLinkQuery, parseLaunchEnvelope, readLaunchLink, writeLaunchLink } from "../🟦️.ts";
import cases from "../🧫️fixtures/🔣️.json";
import queries from "../🧫️fixtures/🔣️queries.json";
import schema from "../🧬️schema/🔣️.json";

const page = { origin: "https://example.test", pathname: "/forms/", hash: "#forms&open=old&p.a=1" };
const valid = new Ajv().compile(schema);
const noise = (length: number) => {
  let state = 1;
  return Array.from({ length }, () => String.fromCharCode(33 + ((state = (state * 48271) % 2147483647) % 90))).join("");
};

describe("launch link", () => {
  for (const entry of cases) {
    test(entry.name, async () => {
      expect(await readLaunchLink(entry.hash)).toEqual(entry.expect as never);
    });
  }

  test("a link keeps only the query parameters that select the host or app", async () => {
    for (const entry of queries) {
      expect([entry.search, launchLinkQuery(entry.search)]).toEqual([entry.search, entry.kept]);
      const written = await writeLaunchLink({ ...page, search: entry.search }, { payload: "a" });
      if (written.kind !== "link") throw new Error("refused");
      const url = new URL(written.url);
      expect(url.search).toBe(entry.kept);
      for (const [name, value] of url.searchParams) expect(new URL(`https://oracle.test/${entry.search}`).searchParams.get(name)).toBe(value);
    }
  });

  test("accepted envelopes agree with the schema", () => {
    for (const value of [{ payload: "a" }, { payload: "a", mode: "fill" }, { payload: 1 }, { mode: "fill" }, { payload: "a", x: 1 }, { payload: "a", mode: "A" }, [], null]) {
      expect(parseLaunchEnvelope(JSON.stringify(value)) !== undefined).toBe(valid(value) as boolean);
    }
  });

  test("a written link is a fragment node:zlib reads back, without query", async () => {
    const envelope = { payload: JSON.stringify({ title: "Grüße 👋" }), mode: "fill" };
    const written = await writeLaunchLink(page, envelope);
    if (written.kind !== "link") throw new Error("refused");
    const url = new URL(written.url);
    expect(url.search).toBe("");
    expect(url.hash.startsWith("#forms&open=1.")).toBe(true);
    expect(url.hash).not.toContain("p.a=1");
    expect(JSON.parse(inflateRawSync(Buffer.from(url.hash.split("open=1.")[1]!, "base64url")).toString("utf8"))).toEqual(envelope);
    expect(await readLaunchLink(url.hash)).toEqual({ kind: "launch", envelope, parameters: {} });
    expect(await readLaunchLink(`#open=1.${deflateRawSync(JSON.stringify(envelope)).toString("base64url")}`)).toEqual({ kind: "launch", envelope, parameters: {} });
  });

  test("what does not fit a link is refused with its size", async () => {
    const long = await writeLaunchLink(page, { payload: noise(60_000) });
    expect(long).toMatchObject({ kind: "refused", reason: "too-large", limit: LAUNCH_LINK_MAXIMUM_CHARS });
    expect(await writeLaunchLink(page, { payload: "0".repeat(200_000) })).toMatchObject({ kind: "refused", reason: "too-large" });
    expect(await readLaunchLink(`#open=1.${"A".repeat(LAUNCH_LINK_MAXIMUM_CHARS)}`)).toEqual({ kind: "refused", reason: "too-large" });
  });

  test("the clipboard effect copies a link and leaves other fragments alone", async () => {
    const written: string[] = [];
    const notices: string[] = [];
    let finish!: () => void;
    const done = new Promise<void>((resolve) => (finish = resolve));
    const ports = { page, write: async (text: string) => (written.push(text), true), notify: (notice: string) => (notices.push(notice), finish()) };
    expect(copyLaunchLink({ schema: "other", dslText: "x" }, ports)).toBe(false);
    expect(copyLaunchLink({ schema: LAUNCH_LINK_SCHEMA, dslText: '{"payload":"a"}' }, ports)).toBe(true);
    await done;
    expect(notices).toEqual(["copied"]);
    expect(written[0]).toStartWith("https://example.test/forms/#forms&open=1.");
  });
});
