/** 🧪️ Exercises the actual browser window-intent callback with a deterministic actor and publication port. */
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import Ajv from "ajv";
import fixture from "./window-publication.json" with { type: "json" };

const root = "./🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost";
const { BrowserActorPublicationUnconfirmedV1, publishAcknowledgedInputV1 } = await import(pathToFileURL(resolve(root, "🛫️spawned-session/🟢️request-service-operation/publication.ts")).href);
const source = readFileSync(root + "/🖱️shell-actions/🟦️.ts", "utf8");
const opening = "const onBrowserActorIntent = useCallback(";
const closing = "}, [directBrowserActorForSession,";
const begin = source.indexOf(opening);
const end = source.indexOf(closing, begin);
if (begin < 0 || end < 0) throw new Error("Cannot locate the live window-intent callback");
const callback = source.slice(begin + opening.length, end + 1);
const javascript = new Bun.Transpiler({ loader: "ts" }).transformSync("const handle = " + callback + ";");

for (const { mode, expected } of fixture) test(`window intent publication ${mode}`, async () => {
  const events: string[] = [];
  const actions = {
    dispatchIntent: async () => { events.push("dispatch"); return { outcome: "applied", commit: null }; },
    acknowledgePublication: (_result: unknown, status: string) => { events.push("ack:" + status); return true; },
    releaseOperationCompletion: () => { events.push("release-completion"); return true; },
  };
  const identity = { instanceId: 1 };
  const captured = {
    actions, identity, scope: "scope", verifiedSurfaceId: "surface", activationGeneration: 1,
    windows: new Map([["window", { getRevisionSnapshot: () => 1 }]]), panels: new Map(),
  };
  const session = { pluginId: "plugin", instanceId: 1 };
  const entry = { session, plugin: "plugin" };
  const actor = { runtimeKey: "key", retained: captured, identity, entry };
  const ports = {
    uiIntentToActionDescriptor: (intent: unknown) => intent,
    inputLedgerRef: { current: { issue: () => ({ provenance: { inputSeq: 1 }, action: "apply" }), settle: () => false } },
    inputAppliedV1: () => ({ kind: "applied" }),
    inputRefusedV1: (_seq: number, reason: string) => ({ kind: "refused", reason }),
    openDocumentSessionsRef: { current: new Map([["key", entry]]) },
    directBrowserActorForSession: () => actor,
    core: {
      sealedInstancesRef: { current: { sealed: () => false } },
      captureBrowserActorEffectOwner: () => ({}),
      sessionWorkRef: { current: { begin: () => () => { events.push("end-session-work"); } } },
      publishBrowserActorResult: async () => {
        events.push("publish");
        if (mode === "throws") throw new Error("publish failed");
        return mode;
      },
      showTransientNotice: () => {},
    },
    BROWSER_ACTOR_ACTION_APP_CHANNEL_VERSION: 1,
    BrowserActorPublicationUnconfirmedV1, publishAcknowledgedInputV1,
    browserActorActionRefusalReasonV1: () => undefined,
    shellLabel: () => "render failure",
    SemioFaultError: class extends Error {},
  };
  const run = Function(...Object.keys(ports), javascript + "\nreturn handle;")(...Object.values(ports));
  const result = await run("key", captured, "window", { action: "apply" });
  const actual = { outcome: result.kind, reason: result.reason ?? null, events };
  expect(actual).toEqual(expected);
  expect(new Ajv().compile({ const: expected })(actual)).toBe(true);
});
