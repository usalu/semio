import { afterEach, expect, test } from "bun:test";
import { EventEmitter } from "node:events";
import { spawn } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { liveAgentBridgeOfferFor, semioAgentBridgeRendezvousVitePlugin } from "../🟦️.ts";

const roots: string[] = [];
afterEach(() => {
  for (const root of roots.splice(0)) rmSync(root, { recursive: true, force: true });
});

const offer = (pid: number, publishedAtMs: number) => ({ schemaVersion: 2, url: `ws://127.0.0.1:${50000 + pid % 1000}/bridge`, admissionProof: `proof-${pid}`, principal: "agent:local", pid, publishedAtMs, scope: { kind: "local" } });

const rendezvous = (files: Record<string, unknown>): string => {
  const root = mkdtempSync(join(tmpdir(), "semio-offers-"));
  roots.push(root);
  mkdirSync(join(root, "offers"));
  for (const [name, body] of Object.entries(files)) writeFileSync(join(root, "offers", name), typeof body === "string" ? body : JSON.stringify(body));
  return root;
};

const deadPid = async (): Promise<number> => {
  const child = spawn(process.execPath, ["--version"], { stdio: "ignore" });
  const pid = child.pid!;
  await new Promise((done) => child.once("exit", done));
  return pid;
};

test("a shell is only ever offered a gateway whose process is alive, never the newest dead one", async () => {
  const dead = await deadPid();
  const root = rendezvous({ [`${dead}.json`]: offer(dead, 9000), [`${process.pid}.json`]: offer(process.pid, 1000) });
  expect(liveAgentBridgeOfferFor(null, root)?.pid).toBe(process.pid);
});

test("only dead, malformed, foreign-version or non-json offer files mean no offer at all", async () => {
  const dead = await deadPid();
  const root = rendezvous({ [`${dead}.json`]: offer(dead, 1), "garbage.json": "{not json", "old.json": { ...offer(process.pid, 2), schemaVersion: 1 }, "note.txt": JSON.stringify(offer(process.pid, 3)) });
  expect(liveAgentBridgeOfferFor(null, root)).toBeNull();
});

test("a missing rendezvous directory is the ordinary no-offer answer", () => {
  expect(liveAgentBridgeOfferFor(null, join(tmpdir(), "semio-offers-absent-xyz"))).toBeNull();
});

test("closing the superseded server preserves the current rendezvous record", () => {
  const root = rendezvous({});
  const file = join(root, "sessions", `${process.pid}.json`);
  const start = () => {
    const plugin = semioAgentBridgeRendezvousVitePlugin({ shellKind: "react", rendezvousRoot: root, sessionId: "same-session" });
    const httpServer = new EventEmitter();
    plugin.configureServer({ middlewares: { use() {} }, httpServer });
    return { close: () => { httpServer.emit("close"); plugin.closeBundle(); } };
  };
  const initialExitListeners = process.listenerCount("exit");
  const previous = start();
  try {
    const current = start();
    try {
      previous.close();
      expect(existsSync(file)).toBe(true);
      expect(process.listenerCount("exit")).toBe(initialExitListeners + 1);
    } finally { current.close(); }
    expect(existsSync(file)).toBe(false);
    expect(process.listenerCount("exit")).toBe(initialExitListeners);
  } finally { previous.close(); }
});
