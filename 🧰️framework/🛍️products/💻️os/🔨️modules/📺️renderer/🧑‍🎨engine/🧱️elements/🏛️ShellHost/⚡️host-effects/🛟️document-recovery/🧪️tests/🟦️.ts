/** 🛟️ A load is confirmed or reported, and each set-aside copy is told to the person once, in English and German. */
import { expect, test } from "bun:test";
import { confirmOpenedV1, reportCancelledOpenV1, reportFailedOpenV1 } from "../🟦️.ts";
import law from "./🔣️.json" with { type: "json" };

test("the person hears once about every copy that was set aside", async () => {
  for (const row of law.notifications) {
    for (const [locale, words] of [["en", "could not be restored"], ["de", "konnte nicht wiederhergestellt werden"]] as const) {
      const calls: string[] = [], told = new Map<string, string>(row.told === null ? [] : [["semio.recovery-told.a/d", row.told]]);
      const fetch = async (input: string, init?: RequestInit) => {
        calls.push(`${init?.method ?? "GET"} ${input.split("?")[0]}`);
        return new Response(JSON.stringify(row.aside), { status: 200 });
      };
      const notice = await confirmOpenedV1({ fetch, storage: { getItem: (key) => told.get(key) ?? null, setItem: (key, value) => void told.set(key, value) }, locale }, "a", "d");
      expect([row.name, notice?.includes(words) ?? false]).toEqual([row.name, row.notice]);
      expect(calls).toEqual(["POST /semio-backbone/opened", "GET /semio-backbone/aside"]);
    }
  }
  const failed: string[] = [];
  await reportFailedOpenV1({ fetch: async (input, init) => (failed.push(`${init?.method} ${input}`), new Response()) }, "a", "d");
  expect(failed).toEqual(["POST /semio-backbone/failed?uri=folder%3A%2F%2Fa&documentId=d"]);
  const cancelled: string[] = [];
  await reportCancelledOpenV1({ fetch: async (input, init) => (cancelled.push(`${init?.method} ${input}`), new Response()) }, "a", "d");
  expect(cancelled).toEqual(["POST /semio-backbone/cancelled?uri=folder%3A%2F%2Fa&documentId=d"]);
});
