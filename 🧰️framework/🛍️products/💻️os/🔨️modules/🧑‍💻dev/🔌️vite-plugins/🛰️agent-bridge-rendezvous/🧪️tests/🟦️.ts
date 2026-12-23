import { afterEach, expect, test } from "bun:test";
import { EventEmitter } from "node:events";
import { spawn } from "node:child_process";
import { chmodSync, existsSync, linkSync, mkdirSync, mkdtempSync, renameSync, rmSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import Ajv2020 from "ajv/dist/2020.js";
import { readProcessStartV1 } from "../../../../../../../🔨️modules/🏃️process/🔖️identity/🟦️.ts";
import admission from "../../../../🌉️mcp/🛰️rendezvous/🧫️fixtures/🔐️offer-admission/🔣️.json";
import admissionSchema from "../../../../🌉️mcp/🛰️rendezvous/🧬️schema/🔐️offer-admission/🔣️.json";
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
  for (const [name, body] of Object.entries(files)) writeFileSync(join(root, "offers", name), typeof body === "string" ? body : JSON.stringify(body), { mode: 0o600 });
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
  const root = rendezvous({ [`${dead}.json`]: offer(dead, Date.now() + 1000), [`${process.pid}.json`]: offer(process.pid, Date.now()) });
  expect(liveAgentBridgeOfferFor(null, root)?.pid).toBe(process.pid);
});

test("only dead, malformed, foreign-version or non-json offer files mean no offer at all", async () => {
  const dead = await deadPid();
  const root = rendezvous({ [`${dead}.json`]: offer(dead, 1), "garbage.json": "{not json", "old.json": { ...offer(process.pid, Date.now()), schemaVersion: 1 }, "note.txt": JSON.stringify(offer(process.pid, Date.now())) });
  expect(liveAgentBridgeOfferFor(null, root)).toBeNull();
});

test("a missing rendezvous directory is the ordinary no-offer answer", () => {
  expect(liveAgentBridgeOfferFor(null, join(tmpdir(), "semio-offers-absent-xyz"))).toBeNull();
});

const ownStartedAtMs = (): number => {
  const started = readProcessStartV1(process.pid);
  if (typeof started !== "number") throw new Error(`own process start is ${started}`);
  return started;
};

test("the offer admission fixture matches its schema", () => {
  const validate = new Ajv2020({ strict: true }).compile(admissionSchema);
  expect(validate(admission), JSON.stringify(validate.errors)).toBe(true);
});

test("the dev host admits exactly the fixture offer files", () => {
  const name = `${process.pid}.json`;
  for (const row of admission.files) {
    if (row.posix && process.platform === "win32") continue;
    const record = offer(process.pid, Date.now());
    const body = row.kind === "other-version" ? { ...record, schemaVersion: 1 } : row.kind === "extra-field" ? { ...record, extra: true } : row.kind === "oversized" ? " ".repeat(16385) : record;
    const root = rendezvous({ [row.kind === "wrong-name" ? "1.json" : name]: body });
    const path = join(root, "offers", name);
    if (row.kind === "symlink") {
      renameSync(path, join(root, "target"));
      symlinkSync(join(root, "target"), path);
    }
    if (row.kind === "hardlink") linkSync(path, join(root, "second"));
    if (row.kind === "public") chmodSync(path, 0o640);
    expect(liveAgentBridgeOfferFor(null, root) !== null, row.name).toBe(row.refusal === null);
  }
});

test("an offer older than its publisher process names a reused pid", () => {
  const startedAtMs = ownStartedAtMs();
  for (const row of admission.publication) {
    const root = rendezvous({ [`${process.pid}.json`]: offer(process.pid, startedAtMs + row.publicationOffsetMs) });
    expect(liveAgentBridgeOfferFor(null, root) !== null, String(row.publicationOffsetMs)).toBe(row.offered);
  }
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
