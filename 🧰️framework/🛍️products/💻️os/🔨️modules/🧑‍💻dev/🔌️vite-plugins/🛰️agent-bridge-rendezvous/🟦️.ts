/** 🛰️ The agent bridge rendezvous of the dev server: the rendezvous directory, the live offer lookup and the Vite plugin that answers offers. */
import { randomUUID } from "node:crypto";
import { closeSync, constants, existsSync, fstatSync, lstatSync, mkdirSync, openSync, readSync, readdirSync, renameSync, rmSync, writeFileSync } from "node:fs";
import { assertOwnerOnly } from "../../../../../🦑️repo/🔨️modules/📚️library/🏃️process/🔐️owner-only/🟦️.ts";
import { readProcessStartV1 } from "../../../../../../🔨️modules/🏃️process/🔖️identity/🟦️.ts";
import { join } from "node:path";
import { AGENT_BRIDGE_OFFER_ENDPOINT, AGENT_BRIDGE_RENDEZVOUS_SCHEMA_VERSION, agentBridgeOfferAnswerV1, parseAgentBridgeOfferRecordV2, parseAgentBridgeOfferScopeV1, selectAgentBridgeOfferV1, type AgentBridgeOfferRecordV2, type AgentBridgeOfferScopeV1 } from "@semio-tech/framework-os/modules/renderer/engine/elements/AgentBridge/offer";

//#region 🛰️AgentBridgeRendezvous
/** 🏷️ The carrier that points this dev session and one `semio-os-mcp` gateway at a rendezvous
 * of their own instead of the per-user default — the exact twin of the gateway's own
 * `🛰️rendezvous::RENDEZVOUS_DIR_ENV`. It is a directory path, never a credential (the admission proof
 * stays in the owner-only offer file the supervisor reads), and it is spelled with the `S_` prefix
 * the gateway's process-entry seal admits. Without it, `liveAgentBridgeOfferFor` hands a shell
 * whichever local gateway published last, so two local agents running at once cross-wire (a hub gateway's offer
 * only ever reaches its own human's shell). */
export const AGENT_BRIDGE_RENDEZVOUS_DIR_ENV = "S_AGENT_BRIDGE_DIR";

function agentBridgeRendezvousDir(): string {
  const pinned = process.env[AGENT_BRIDGE_RENDEZVOUS_DIR_ENV];
  if (pinned) return pinned;
  const home = process.env.HOME ?? process.env.USERPROFILE ?? ".";
  return join(home, ".semio", "agent", "bridge");
}

/** 📨️ The live gateway offer a shell of `scope` may dial (`selectAgentBridgeOfferV1`: a hub gateway's offer only
 * for its human's shell open on its hub and space, a local gateway's offer for any shell). `null` means no MCP gateway is
 * offering this shell a bridge, which is an ordinary state (nobody launched one), never an error. */
export function liveAgentBridgeOfferFor(scope: AgentBridgeOfferScopeV1, root: string = agentBridgeRendezvousDir()): AgentBridgeOfferRecordV2 | null {
  const directory = join(root, "offers");
  if (!existsSync(directory)) return null;
  const live = readdirSync(directory)
    .filter((name) => name.endsWith(".json"))
    .flatMap((name) => {
      try {
        const path = join(directory, name);
        const before = lstatSync(path, { bigint: true });
        if (!before.isFile() || before.isSymbolicLink() || before.nlink !== 1n || before.size > 16384n) return [];
        assertOwnerOnly(path);
        const fd = openSync(path, constants.O_RDONLY | (constants.O_NOFOLLOW ?? 0));
        let body: string;
        try {
          const opened = fstatSync(fd, { bigint: true });
          const after = lstatSync(path, { bigint: true });
          if (!opened.isFile() || opened.nlink !== 1n || opened.dev !== before.dev || opened.ino !== before.ino || after.dev !== opened.dev || after.ino !== opened.ino || opened.size > 16384n || (process.platform !== "win32" && (opened.mode & 0o077n) !== 0n) || (typeof process.getuid === "function" && opened.uid !== BigInt(process.getuid()))) return [];
          const bytes = Buffer.alloc(16385);
          let length = 0;
          for (;;) { const count = readSync(fd, bytes, length, bytes.length - length, null); if (!count) break; length += count; if (length === bytes.length) return []; }
          const final = fstatSync(fd, { bigint: true });
          const current = lstatSync(path, { bigint: true });
          if (final.nlink !== 1n || final.size !== opened.size || final.mtimeNs !== opened.mtimeNs || final.ctimeNs !== opened.ctimeNs || current.dev !== opened.dev || current.ino !== opened.ino) return [];
          body = bytes.toString("utf8", 0, length);
        } finally { closeSync(fd); }
        const offer = parseAgentBridgeOfferRecordV2(JSON.parse(body));
        if (offer === null) return [];
        if (name !== `${offer.pid}.json`) return [];
        const startedAtMs = readProcessStartV1(offer.pid);
        return typeof startedAtMs === "number" && startedAtMs <= offer.publishedAtMs ? [offer] : [];
      } catch {
        return [];
      }
    });
  return selectAgentBridgeOfferV1(live, scope);
}

type RendezvousServerRequest = { url?: string; method?: string };
export type RendezvousServerResponse = { statusCode: number; setHeader: (name: string, value: string) => void; end: (body?: string) => void };

/** 🛰️ Publishes THIS dev session as a live os session the stdio MCP gateway can discover, and
 * serves the browser shell the one offer its request's scope may dial ({@link liveAgentBridgeOfferFor}) on
 * {@link AGENT_BRIDGE_OFFER_ENDPOINT} — always `200`, the offer or the typed "not offered". The admission proof never travels through an environment
 * variable or a build-time define: the dev server reads the owner-only offer file and hands it over
 * loopback, on request, exactly like the local supervisor it is.
 *
 * Both halves are removed when the dev server closes, so a gateway that starts later never believes a
 * dead session. */
export function semioAgentBridgeRendezvousVitePlugin(options: { readonly shellKind: "react" | "wgpu-web"; readonly rendezvousRoot?: string; readonly sessionId?: string }) {
  const root = options.rendezvousRoot ?? agentBridgeRendezvousDir();
  const sessionsDir = join(root, "sessions");
  const recordPath = join(sessionsDir, `${process.pid}.json`);
  const middlewareRecords = new Set<() => void>();
  return {
    name: "semio-agent-bridge-rendezvous",
    apply: "serve" as const,
    configureServer(server: { middlewares: { use: (handler: (req: RendezvousServerRequest, res: RendezvousServerResponse, next: () => void) => void) => void }; httpServer?: { once: (event: string, handler: () => void) => void } | null }) {
      mkdirSync(sessionsDir, { recursive: true });
      const staged = join(sessionsDir, `.${process.pid}.${randomUUID()}.tmp`);
      const registration = JSON.stringify({ schemaVersion: AGENT_BRIDGE_RENDEZVOUS_SCHEMA_VERSION, sessionId: options.sessionId ?? `dev-${process.pid}`, pid: process.pid, shellKind: options.shellKind, startedAtMs: Date.now() }, null, 2);
      const identity = (() => {
        try {
          writeFileSync(staged, registration, { mode: 0o600, flag: "wx" });
          const file = lstatSync(staged, { bigint: true });
          renameSync(staged, recordPath);
          return file;
        } finally { rmSync(staged, { force: true }); }
      })();
      const removeRecord = (): void => {
        middlewareRecords.delete(removeRecord);
        process.removeListener("exit", removeRecord);
        try {
          const current = lstatSync(recordPath, { bigint: true, throwIfNoEntry: false });
          if (current?.dev === identity.dev && current.ino === identity.ino) rmSync(recordPath, { force: true });
        } catch {}
      };
      process.once("exit", removeRecord);
      if (server.httpServer) server.httpServer.once("close", removeRecord);
      else middlewareRecords.add(removeRecord);
      server.middlewares.use((req, res, next) => {
        if (!req.url?.startsWith(AGENT_BRIDGE_OFFER_ENDPOINT)) return next();
        const offer = liveAgentBridgeOfferFor(parseAgentBridgeOfferScopeV1(req.url), root);
        res.statusCode = 200;
        res.setHeader("content-type", "application/json");
        res.setHeader("cache-control", "no-store");
        res.end(JSON.stringify(agentBridgeOfferAnswerV1(offer)));
      });
    },
    closeBundle() { middlewareRecords.values().next().value?.(); },
  };
}
//#endregion 🛰️AgentBridgeRendezvous
