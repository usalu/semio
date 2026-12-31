/** 🧪️ Exercises preview listener lifecycle through real loopback sockets. */
import { expect, test } from "bun:test";
import { get } from "node:http";
import { closeStaticSite, holdStaticSite, serveStaticSite } from "../🟦️.ts";

test("preview reports an occupied port to its caller", async () => {
  const { server, origin } = await serveStaticSite(import.meta.dir);
  try {
    await expect(serveStaticSite(import.meta.dir, Number(new URL(origin).port))).rejects.toMatchObject({ code: "EADDRINUSE" });
    expect(server.listening).toBe(true);
  } finally { await closeStaticSite(server); }
}, 2_000);

test("preview releases its port when readiness fails", async () => {
  const failure = new Error("readiness failed");
  let origin = "";
  await expect(holdStaticSite(import.meta.dir, 0, new AbortController().signal, address => {
    origin = address;
    throw failure;
  })).rejects.toBe(failure);
  expect(origin).not.toBe("");
  const attemptedConnection = new Promise<void>((connected, failed) => {
    get(origin, response => { response.resume(); connected(); }).once("error", failed);
  });
  await expect(attemptedConnection).rejects.toMatchObject({ code: "ECONNREFUSED" });
});
