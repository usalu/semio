/** 🌐️ Checks the natural import cancellation fixture using browser File and AbortController. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { pathToFileURL } from "node:url";
import { test } from "node:test";
import { chromium, webkit } from "playwright";

const [bundlePath, fixturePath] = process.argv.slice(2);
const bundle = await readFile(pathToFileURL(bundlePath), "utf8");
const fixtures = JSON.parse(await readFile(fixturePath, "utf8"));
const fixture = fixtures.find(row => row.abortAfterCommit);
const unavailable = fixtures.find(row => row.publicationUnavailable);

for (const engine of [chromium, webkit]) {
  test(`${engine.name()} preserves the committed import and stops the remaining batch`, { timeout: 25000 }, async () => {
    const browser = await engine.launch({ timeout: 12000, ...(engine === chromium ? { channel: "chrome" } : {}) });
    try {
      const page = await browser.newPage();
      const actual = await page.evaluate(async ({ bundle, fixture, unavailable }) => {
        const moduleUrl = URL.createObjectURL(new Blob([bundle], { type: "text/javascript" }));
        try {
          const { invokeNaturalFileActionV1, sendNaturalFilesToActionV1 } = await import(moduleUrl);
          const abort = new AbortController();
          const events = [];
          const committed = [];
          const fileContents = [];
          const importedNotice = Uint8Array.from(fixture.noticeHex.match(/../gu), byte => Number.parseInt(byte, 16));
          await sendNaturalFilesToActionV1({
            spec: { accept: [".png"], mediaType: "image/png", maximumBytes: 64 },
            actionId: "importImage", args: new Uint8Array(), instanceId: 1,
            files: fixture.files.map(name => new File([name], name, { type: "image/png" })),
            current: () => true,
            track: name => {
              events.push("track:" + name);
              return { signal: abort.signal, progress: () => {}, finish: () => events.push("finish:" + name) };
            },
            send: async (_instance, _declaration, _action, file, control) => {
              fileContents.push(await file.text());
              committed.push(file.name);
              abort.abort();
              control.notice(importedNotice);
            },
            notify: (notice, name) => events.push(notice + ":" + name),
            word: told => ({ code: told.code, kind: "info", text: told.code }),
            show: word => events.push("show:" + word.code),
          });
          const hostedAbort = new AbortController();
          const phases = [];
          let extent;
          let publications = 0;
          const app = {
            id: "draw", windowKinds: [],
            actions: [{ id: "importImage", args: [{ id: "fileAccept", default: ".png" }, { id: "fileMediaType", default: "image/png" }, { id: "fileMaximumBytes", default: 64 }] }],
          };
          const effectOwner = { session: { app }, browserActor: {
            current: () => true,
            crossNaturalSource: async ({ seq, events, pages }) => {
              const event = events[0];
              extent = event?.payload?.extent ?? extent;
              const phase = event?.kind === "natural-source-prepare" ? "prepare" : event?.payload?.control ?? "page";
              phases.push(phase);
              if (phase === "complete") hostedAbort.abort();
              return {
                mutationCount: phase === "complete" ? 1 : 0, hostEffects: [], historyPatches: [],
                naturalSourceReceipt: { ingress: { tag: "natural-source-ack", val: {
                  loan: { operationId: "0000000000000001", generation: "0000000000000002", instanceId: 0 },
                  owner: 0n, seq: BigInt(seq), kind: 241, extent, phase, result: "accepted", pageIndex: pages.at(-1)?.cursor.pageIndex,
                } } },
              };
            },
          } };
          const core = {
            directBrowserActorForSession: () => ({}), isCurrentEffectOwner: () => true,
            publishBrowserActorResult: async () => { publications++; return "unavailable"; },
          };
          const publication = await invokeNaturalFileActionV1({
            core, effectOwner, app, file: new File(["content"], unavailable.files[0]), actionId: "importImage", args: {},
            task: { signal: hostedAbort.signal, progress: () => {} },
          }).then(() => "applied", error => error.reason);
          return { events, committed, fileContents, phases, publications, publication };
        } finally { URL.revokeObjectURL(moduleUrl); }
      }, { bundle, fixture, unavailable });
      assert.deepEqual(actual, {
        events: fixture.events, committed: fixture.files.slice(0, 1), fileContents: fixture.files.slice(0, 1),
        phases: ["prepare", "begin", "page", "complete"], publications: 1, publication: "unconfirmed-publication",
      });
    } finally { await browser.close(); }
  });
}
