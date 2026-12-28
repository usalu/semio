import { expect, test } from "bun:test";
import { recoveryFolderV1, reportCancelledOpenV1, reportFailedOpenV1 } from "../../🟦️.ts";

test("recovery selects a real folder and never reports browser folders to HTTP", () => {
  const browser = { kind: "folder" as const, dataClass: "persistedLocalOnly" as const, path: "/@browser/os/doc" };
  const real = { kind: "folder" as const, dataClass: "persistedLocalOnly" as const, path: "/semio/doc" };
  expect(recoveryFolderV1([browser])).toBeUndefined();
  expect(recoveryFolderV1([{ kind: "folder", dataClass: "persistedLocalOnly", path: "/@browser" }])).toBeUndefined();
  expect(recoveryFolderV1([browser, real])).toEqual(real);
  expect(recoveryFolderV1([{ kind: "folder", dataClass: "persistedLocalOnly", path: "/@browser-other" }])?.path).toBe("/@browser-other");
});

test("real folder failure and cancellation retain their distinct reports", async () => {
  const requests: string[] = [];
  const ports = { fetch: async (url: string, init?: RequestInit) => { requests.push(`${init?.method} ${url}`); return new Response(null, { status: 204 }); } };
  await reportFailedOpenV1(ports, "/semio/doc", "one");
  await reportCancelledOpenV1(ports, "/semio/doc", "one");
  expect(requests.map(value => value.split("?")[0])).toEqual(["POST /semio-backbone/failed", "POST /semio-backbone/cancelled"]);
});
