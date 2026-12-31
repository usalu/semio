import {handoffEarlyMcpInputV1,prependEarlyMcpInputV1} from "./⏳️early/🟦️.ts";
import policy from "./🧬️schema/🔣️.json" with {type:"json"};
import serverInstructions from "../../🧭️protocol/🧬️schema/📜️instructions.json" with {type:"json"};
import protocolVersions from "../../🧭️protocol/🧬️schema/🗓️versions.json" with {type:"json"};
import { type MissingMcpModelV1, readMissingMcpModelV1 } from "../📦️component-models/🕳️missing/🟦️.ts";
import { type ChildProcess, spawn } from "node:child_process";
import { closeSync, fstatSync, readSync } from "node:fs";
import { createInterface } from "node:readline";
import type { Readable, Writable } from "node:stream";
import { isDeepStrictEqual } from "node:util";

export type WarmMcpFrame = { readonly jsonrpc?: string; readonly id?: number | string | null; readonly method?: string; readonly params?: unknown; readonly result?: unknown; readonly error?: unknown };

/** 🪪️ The `serverInfo.name` the gateway answers with while the real server is still being staged. */
export const WARM_MCP_SERVER_NAME = policy.definitions.NativePrelude.const.server.name;

/** 🪪️ The id the gateway handshakes with the real server under; it never collides with a client id. */
export const WARM_MCP_HANDSHAKE_ID = "semio-gateway-initialize";

const BUFFERS = policy.definitions.Buffers.const;
const bilingual = (texts: Readonly<Record<"en" | "de", string>>, name: string, value: number): string => `${texts.en} / ${texts.de}`.replaceAll(`{${name}}`, String(value));

const LIST_CHANGED: readonly string[] = ["notifications/tools/list_changed", "notifications/resources/list_changed", "notifications/prompts/list_changed"];

const WARM_DISCOVERY: Readonly<Record<string, unknown>> = policy.definitions.WarmDiscovery.const;
const PRELUDE = policy.definitions.NativePrelude.const;

/** 🌡️ Answers `initialize`, `ping` and discovery with empty lists during staging. Other requests wait for the native server. */
export function warmMcpReply(frame: WarmMcpFrame): WarmMcpFrame | null {
  if (frame.method === undefined || frame.id === undefined) return null;
  const reply = (result: unknown): WarmMcpFrame => ({ jsonrpc: "2.0", id: frame.id, result });
  if (frame.method === "initialize") {
    const requested = (frame.params as { protocolVersion?: unknown } | undefined)?.protocolVersion;
    const listChanged = { listChanged: true };
    return reply({
      protocolVersion: typeof requested === "string" && protocolVersions.includes(requested) ? requested : protocolVersions[0],
      capabilities: { tools: listChanged, resources: { ...listChanged, subscribe: true }, prompts: listChanged },
      serverInfo: PRELUDE.server,
      instructions: `${serverInstructions}\n${PRELUDE.instructionsSuffix}`,
    });
  }
  if (frame.method === "ping") return reply({});
  return Object.hasOwn(WARM_DISCOVERY, frame.method) ? reply(WARM_DISCOVERY[frame.method]) : null;
}

export type WarmMcpServerPort = Readonly<{ send: (frame: WarmMcpFrame) => void; stop: () => void; ready?:Promise<void> }>;

/** 🕳️ Builds and publishes the component model of one plugin; resolves whether the published model set changed (so a swap is due), rejects on failure, and stops when `signal` aborts. */
export type WarmMcpModelBuilder = (model: MissingMcpModelV1, signal: AbortSignal) => Promise<boolean>;

export type WarmMcpPorts = Readonly<{ toClient: (frame: WarmMcpFrame) => void; startServer: () => WarmMcpServerPort; log: (line: string) => void; schedule?: (milliseconds: number, run: () => void) => () => void; prepareModel?: WarmMcpModelBuilder; protocolReady?: (port:WarmMcpServerPort)=>void; stockReady?: (port: WarmMcpServerPort) => void; now?: () => number; abandon?: (reason: string) => void; expecting?: boolean; unansweredIds?: number }>;

type WarmState = "warming" | "handshaking" | "ready" | "failed";

type WarmChild = { port: WarmMcpServerPort; pending: Set<number | string | null>; asked: Set<number | string | null>; generation: number; protocolReady:boolean; discoveryId?:number|string|null };

/** 🧭️ What a native server is to the gateway: serving the client, handshaking to replace the serving one, or finishing the requests it already holds. */
export type WarmMcpRole = "current" | "candidate" | "retiring" | "unknown";

const REFRESH: Readonly<{ failedPrefix: string; droppedFrame: string; replacedExit: string }> = policy.definitions.Refresh.const;

const SUPERVISION: Readonly<{ maximumRestarts: number; windowMilliseconds: number; restartingPrefix: string; exhaustedPrefix: string; recoveredLine: string; message: string; cause: string; summary: { en: string; de: string } }> = policy.definitions.Supervision.const;

const MODELS: Readonly<{ preparingPrefix: string; readyPrefix: string; unchangedPrefix: string; failedPrefix: string; failedCause: string; maximumReasonCharacters: number; unchangedReason: string; invisibleReason: string; failedSummary: { en: string; de: string } }> = policy.definitions.Models.const;

const HANDSHAKE: Readonly<{ candidateMilliseconds: number }> = policy.definitions.Handshake.const;

const DISCOVERY_HOLD: Readonly<{ maximumMilliseconds: number }> = policy.definitions.DiscoveryHold.const;

const REPLAY_PREFIX = "semio-gateway-replay-";

const ESCAPED_CLIENT_REQUEST_PREFIX = `${REPLAY_PREFIX}client-`;

const FORWARD_PREFIX = "semio-gateway-request-";

/** 🧬️ Names a failure with its whole cause chain (bounded, the tail of each message without progress rows), so a generic outer message never hides the refusal that caused it. */
export const describeMcpFailureV1 = (error: unknown, depth = 6): string => {
  const parts: string[] = [];
  for (let current = error, visited = 0; current !== undefined && current !== null && visited < depth; current = (current as { cause?: unknown }).cause, visited++) {
    const diagnostic = typeof current === "object" && !(current instanceof Error) ? current as Record<string, unknown> : undefined;
    const cargo = diagnostic?.version === 1 && (typeof diagnostic.status === "number" || diagnostic.status === null) && (typeof diagnostic.signal === "string" || diagnostic.signal === null) && typeof diagnostic.stderr === "string" && typeof diagnostic.stdout === "string" && typeof diagnostic.truncated === "boolean";
    const text = current instanceof Error ? current.message : cargo ? `status: ${diagnostic.status}, signal: ${diagnostic.signal}, truncated: ${diagnostic.truncated}\n${diagnostic.stderr}\n${diagnostic.stdout}` : typeof current === "object" ? "[object Object]" : String(current);
    const flat = text.split("\n").map((line) => line.trim()).filter((line) => line !== "" && !line.startsWith("[script] {")).join(" | ").slice(-1500);
    if (parts[parts.length - 1] !== flat) parts.push(flat);
  }
  return parts.join(" <- ");
};

const isResponse = (frame: WarmMcpFrame): frame is WarmMcpFrame & { id: number | string | null } => frame.method === undefined && frame.id !== undefined;

const nativeRequestId = (id: number | string | null): number | string | null =>
  typeof id === "string" && (id === WARM_MCP_HANDSHAKE_ID || id.startsWith(REPLAY_PREFIX)) ? `${ESCAPED_CLIENT_REQUEST_PREFIX}${id}` : id;

const clientRequestId = (id: number | string | null): number | string | null =>
  typeof id === "string" && id.startsWith(ESCAPED_CLIENT_REQUEST_PREFIX) ? id.slice(ESCAPED_CLIENT_REQUEST_PREFIX.length) : id;

/** 🚪️ Answers the initial handshake, pings and discovery, queues tool requests, and relays frames once the native server is ready. A usable previously published server starts before staging ends; a refresh that changed it is swapped in behind the client without dropping in-flight requests. */
export class WarmMcpGateway {
  private state: WarmState = "warming";
  private staged = false;
  private stagingObserved = false;
  private usable = false;
  private expecting = false;
  private swapWanted = false;
  private swapAgain = false;
  private restarting = false;
  private restarts: number[] = [];
  private readonly models = new Set<string>();
  private readonly published = new Map<string, number>();
  private readonly failures = new Map<string, string>();
  private modelQueue: Promise<void> = Promise.resolve();
  private readonly stopping = new AbortController();
  private closed = false;
  private initialize: WarmMcpFrame | null = null;
  private initialized = false;
  private modern = false;
  private modernDiscovery:WarmMcpFrame|null=null;
  private server: WarmChild | null = null;
  private candidate: WarmChild | null = null;
  private readonly retiring: WarmChild[] = [];
  private generations = 0;
  private requests = 0;
  private replays = 0;
  private level: unknown = null;
  private rootsChanged = false;
  private readonly subscriptions = new Set<string>();
  private readonly forwarded = new Map<string, { child: WarmChild; id: number | string | null }>();
  private cancelHandshake: () => void = () => {};
  private failure = "";
  private readonly queue: WarmMcpFrame[] = [];
  private readonly deadlines = new Map<number | string | null, () => void>();
  private readonly late = new Set<number | string | null>();

  private readonly ports: WarmMcpPorts;

  constructor(ports: WarmMcpPorts) {
    this.ports = ports;
    this.expecting = ports.expecting ?? false;
  }

  get phase(): WarmState {
    return this.state;
  }

  role(port: WarmMcpServerPort): WarmMcpRole {
    if (this.server?.port === port) return "current";
    if (this.candidate?.port === port) return "candidate";
    return this.retiring.some(child => child.port === port) ? "retiring" : "unknown";
  }

  fromClient(frame: WarmMcpFrame, nativeReply?: WarmMcpFrame): void {
    if (this.closed) return;
    this.observe(frame);
    this.forgetCancelled(frame);
    if (this.state === "failed") return this.refuse(frame);
    if (this.state === "ready") this.bound(frame);
    if (this.state === "ready" && this.restarting) return this.hold(frame);
    if (this.state === "ready") return this.dispatch(frame);
    if (frame.method === "notifications/cancelled" && frame.id === undefined) {
      const requestId = (frame.params as { requestId?: unknown } | null | undefined)?.requestId;
      if (typeof requestId === "number" || typeof requestId === "string") {
        const index = this.queue.findIndex(queued => queued.method !== undefined && queued.id === requestId);
        if (index !== -1) {
          this.queue.splice(index, 1);
          return;
        }
      }
    }
    if (frame.method === "server/discover" && this.initialize === null) this.modern = true;
    if (frame.method === "initialize" && this.initialize === null) this.initialize = frame;
    if (frame.method === "notifications/initialized") this.initialized = true;
    const held = !this.modern && this.holdsDiscovery(frame);
    const reply = this.modern || held ? null : warmMcpReply(frame);
    const prepared = (this.usable || this.staged) && frame.method === "initialize" ? nativeReply : undefined;
    if (reply !== null) this.ports.toClient(prepared !== undefined && isDeepStrictEqual(prepared, reply) ? prepared : reply);
    else if (frame.method !== "notifications/initialized") this.queue.push(frame);
    if (held || this.modern) this.bound(frame);
    this.begin();
  }

  private discovery(frame: WarmMcpFrame): frame is WarmMcpFrame & { id: number | string | null } {
    return frame.id !== undefined && frame.method !== undefined && Object.hasOwn(WARM_DISCOVERY, frame.method);
  }

  /** ⏱️ Arms the discovery bound for a request wherever it is: queued, held by a restart or already forwarded to a native server. Past the bound the empty lists answer it and the real answer, when it comes, is dropped in favour of list_changed. */
  private bound(frame: WarmMcpFrame): void {
    if (!this.discovery(frame) || this.deadlines.has(frame.id) || this.ports.schedule === undefined) return;
    const id = frame.id;
    const cancel = this.ports.schedule(DISCOVERY_HOLD.maximumMilliseconds, () => this.expire(frame, id));
    this.deadlines.set(id, cancel);
  }

  private expire(frame: WarmMcpFrame, id: number | string | null): void {
    if (this.closed || !this.deadlines.delete(id)) return;
    const index = this.queue.indexOf(frame);
    if (index !== -1) this.queue.splice(index, 1);
    else {
      if (this.ports.unansweredIds !== undefined && this.late.size >= this.ports.unansweredIds) {
        const reason = bilingual(BUFFERS.unanswered, "count", this.late.size);
        this.ports.log(reason);
        return void this.ports.abandon?.(reason);
      }
      this.late.add(id);
    }
    const reply = warmMcpReply(frame);
    if (reply !== null) this.ports.toClient(reply);
  }

  private clearDeadline(id: number | string | null): void {
    this.deadlines.get(id)?.();
    this.deadlines.delete(id);
  }

  private answered(id: number | string | null): boolean {
    this.clearDeadline(id);
    if (!this.late.delete(id)) return false;
    this.announce();
    return true;
  }

  private forgetCancelled(frame: WarmMcpFrame): void {
    if (frame.method !== "notifications/cancelled" || frame.id !== undefined) return;
    const requestId = (frame.params as { requestId?: unknown } | null | undefined)?.requestId;
    if (typeof requestId !== "number" && typeof requestId !== "string") return;
    this.clearDeadline(requestId);
    this.late.delete(requestId);
  }

  private holdsDiscovery(frame: WarmMcpFrame): boolean {
    return frame.id !== undefined && frame.method !== undefined && Object.hasOwn(WARM_DISCOVERY, frame.method) && (this.expecting || this.usable || this.staged || this.state === "handshaking");
  }

  /** 🕳️ No published server can serve soon: the held discovery requests are answered with the empty lists at once. */
  discoveryUnavailable(): void {
    this.expecting = false;
    if (this.usable || this.staged || this.state !== "warming") return;
    for (const frame of this.queue.filter((queued) => queued.method !== undefined && Object.hasOwn(WARM_DISCOVERY, queued.method))) this.answerEmpty(frame);
  }

  private answerEmpty(frame: WarmMcpFrame): void {
    const index = this.queue.indexOf(frame);
    if (index === -1 || this.closed) return;
    this.queue.splice(index, 1);
    if (this.discovery(frame)) this.answered(frame.id);
    const reply = warmMcpReply(frame);
    if (reply !== null) this.ports.toClient(reply);
  }

  markUsable(): void {
    if (this.closed) return;
    this.usable = true;
    if (this.server !== null) return this.swap();
    this.begin();
  }

  stagingFinished(status: number, changed = true): void {
    if (this.closed) return;
    if (status !== 0) {
      if (this.usable) return this.ports.log(`${REFRESH.failedPrefix} staging exited with status ${status}`);
      return this.fail(`staging exited with status ${status}`);
    }
    this.staged = true;
    if (this.server === null) return this.begin();
    if (changed) this.swap(true);
    this.observeConfiguredStaging();
  }

  fromServer(frame: WarmMcpFrame, from?: WarmMcpServerPort): void {
    if(this.closed)return;
    const child = from === undefined ? this.candidate ?? this.server : [this.server, this.candidate, ...this.retiring].find(row => row?.port === from) ?? null;
    if (child === null) return this.ports.log(`[semio-os-mcp] dropped a frame received before the handshake finished`);
    if (child === this.candidate) return this.candidateFrame(child, frame);
    if (child !== this.server) return this.retiringFrame(child, frame);
    if (this.state === "ready") {
      if (!isResponse(frame)) return this.relayInitiated(child, frame);
      if (!child.pending.delete(frame.id)) {
        if (typeof frame.id === "string" && frame.id.startsWith(REPLAY_PREFIX)) return;
        return this.ports.log(REFRESH.droppedFrame);
      }
      if(child.discoveryId===frame.id&&frame.error===undefined&&frame.result!==undefined)this.readyChild(child);
      const id = clientRequestId(frame.id);
      if (this.answered(id)) return;
      if (id !== frame.id) frame = { ...frame, id };
      const missing = readMissingMcpModelV1(frame);
      if (missing === undefined) return this.ports.toClient(frame);
      const publishedAt = this.published.get(missing.pluginId);
      if (publishedAt !== undefined && child.generation < publishedAt) return this.ports.toClient(frame);
      if (publishedAt !== undefined) {
        this.published.delete(missing.pluginId);
        this.failures.set(missing.pluginId, MODELS.invisibleReason);
      }
      this.ports.toClient(this.truthful(frame, missing));
      return this.noteMissingModel(missing);
    }
    if (this.state !== "handshaking" || !isResponse(frame) || frame.id !== WARM_MCP_HANDSHAKE_ID) return this.ports.log(`[semio-os-mcp] dropped a frame received before the handshake finished`);
    if (frame.error !== undefined) return this.fail(`the server refused the handshake: ${JSON.stringify(frame.error)}`);
    child.port.send({ jsonrpc: "2.0", method: "notifications/initialized" });
    this.readyChild(child);
    this.state = "ready";
    for (const queued of this.queue.splice(0)) this.send(child, queued);
    this.announce();
    if (this.swapWanted) this.swap();
    this.observeConfiguredStaging();
  }

  /** Tells whether the gateway keeps the session alive by restarting the serving server; `false` leaves the end of the session to the caller. */
  serverExited(code: number | null, from?: WarmMcpServerPort, signal?: string | null): boolean {
    if (from !== undefined && this.candidate?.port === from) {
      this.refreshFailed(`the new server exited with ${code}`);
      return false;
    }
    const retired = from === undefined ? undefined : this.retiring.find(child => child.port === from);
    if (retired !== undefined) {
      this.retiring.splice(this.retiring.indexOf(retired), 1);
      this.failRequests(retired, { code: -32603, message: `${REFRESH.replacedExit} ${code}` });
      this.forget(retired);
      return false;
    }
    if (from !== undefined && this.server?.port === from && !this.closed && this.state === "ready" && !this.restarting && (code !== 0 || signal)) return this.crashed(this.server, code, signal ?? null);
    if (!this.closed && this.state === "handshaking") this.fail(`the server exited with ${code}`);
    return false;
  }

  private withinBudget(): boolean {
    const now = this.ports.now?.() ?? Date.now();
    this.restarts = this.restarts.filter(at => at > now - SUPERVISION.windowMilliseconds);
    if (this.restarts.length >= SUPERVISION.maximumRestarts) return false;
    this.restarts.push(now);
    return true;
  }

  private crashed(child: WarmChild, code: number | null, signal: string | null): boolean {
    const exit = signal ? `signal ${signal}` : `status ${code}`;
    if (!this.withinBudget()) {
      this.ports.log(`${SUPERVISION.exhaustedPrefix} ${exit}`);
      return false;
    }
    const text = (template: string): string => template.replace("{exit}", exit);
    const error = { code: -32603, message: text(SUPERVISION.message), data: { cause: SUPERVISION.cause, retryable: true, exit: { code, signal }, summary: { en: text(SUPERVISION.summary.en), de: text(SUPERVISION.summary.de) } } };
    this.failRequests(child, error);
    child.asked.clear();
    this.forget(child);
    this.restarting = true;
    this.ports.log(`${SUPERVISION.restartingPrefix} ${exit}`);
    if (this.candidate === null) this.swap();
    return true;
  }

  private failRequests(child: WarmChild, error: { code: number; message: string }): void {
    for (const wireId of child.pending) {
      const id = clientRequestId(wireId);
      this.clearDeadline(id);
      if (!this.late.delete(id)) this.ports.toClient({ jsonrpc: "2.0", id, error });
    }
    child.pending.clear();
  }

  private recover(reason: string): void {
    if (this.closed || !this.restarting) return;
    if (this.withinBudget()) return this.swap();
    this.ports.log(`${SUPERVISION.exhaustedPrefix} ${reason}`);
    this.restarting = false;
    this.fail(reason);
    this.ports.abandon?.(reason);
  }

  private hold(frame: WarmMcpFrame): void {
    if (isResponse(frame)) return;
    if (frame.method === "notifications/cancelled" && frame.id === undefined) {
      const requestId = (frame.params as { requestId?: unknown } | null | undefined)?.requestId;
      const index = this.queue.findIndex(queued => queued.method !== undefined && queued.id === requestId);
      if (index !== -1) {
        this.queue.splice(index, 1);
        return;
      }
    }
    this.queue.push(frame);
  }

  portFailed(port: WarmMcpServerPort, reason: string): void {
    const role = this.role(port);
    if (role === "candidate") this.refreshFailed(reason);
    else if (role === "retiring") {
      this.ports.log(`${REFRESH.failedPrefix} ${reason}`);
      this.serverExited(null, port);
      port.stop();
    }
  }

  clientClosed(): void {
    this.closed = true;
    this.stopping.abort();
    this.queue.length = 0;
    for (const cancel of this.deadlines.values()) cancel();
    this.deadlines.clear();
    for (const child of [this.server, this.candidate, ...this.retiring]) child?.port.stop();
  }

  private begin(): void {
    if (this.state !== "warming" || this.closed || !this.staged && !this.usable || !this.modern && (!this.initialized || this.initialize === null)) return;
    this.state = this.modern ? "ready" : "handshaking";
    try {
      const child = this.startWarm();
      this.server = child;
      if (this.modern) for (const queued of this.queue.splice(0)) this.send(child, queued);
      else child.port.send(this.handshake());
    } catch (error) {
      this.fail(error instanceof Error ? error.message : String(error));
    }
  }

  private startWarm(): WarmChild {
    return { port: this.ports.startServer(), pending: new Set(), asked: new Set(), generation: this.generations++,protocolReady:false };
  }

  private readyChild(child:WarmChild):void{if(this.closed||child.protocolReady)return;child.protocolReady=true;if(child===this.server){this.ports.protocolReady?.(child.port);this.observeConfiguredStaging();}}

  /** 🏁 Emits once after the configured stages and the selected current child's protocol admission. */
  private observeConfiguredStaging(): void {
    if (this.closed || !this.staged || this.stagingObserved || this.state !== "ready" || !this.server?.protocolReady || this.candidate || this.swapWanted || this.restarting) return;
    this.stagingObserved = true;
    this.ports.stockReady?.(this.server.port);
  }

  private handshake(): WarmMcpFrame {
    return { jsonrpc: "2.0", id: WARM_MCP_HANDSHAKE_ID, method: "initialize", params: this.initialize!.params };
  }

  /** 🩺 Replaces the promise that the launcher is preparing a model by the failure of its last build, so a client never waits for a build that already failed. */
  private truthful(frame: WarmMcpFrame, missing: MissingMcpModelV1): WarmMcpFrame {
    const failure = this.failures.get(missing.pluginId);
    if (failure === undefined) return frame;
    const reason = failure.length > MODELS.maximumReasonCharacters ? `${failure.slice(0, MODELS.maximumReasonCharacters)}...` : failure;
    const fill = (text: string): string => text.replaceAll("{pluginId}", missing.pluginId).replaceAll("{reason}", () => reason);
    const summary = { en: fill(MODELS.failedSummary.en), de: fill(MODELS.failedSummary.de) };
    const amend = (details: object): object => ({ ...details, cause: MODELS.failedCause, summary, reason });
    const result = frame.result as { isError?: unknown; content?: { text?: unknown }[]; structuredContent?: { code?: string; details?: object } } | undefined;
    if (result?.isError === true) {
      const prefixed = typeof result.content?.[0]?.text === "string" && result.content[0].text.startsWith(`${result.structuredContent?.code}: `);
      return { ...frame, result: { ...result, content: [{ type: "text", text: prefixed ? `${result.structuredContent!.code}: ${summary.en}` : summary.en }], structuredContent: { ...result.structuredContent, message: summary.en, details: amend(result.structuredContent?.details ?? {}) } } };
    }
    const error = frame.error as { data?: { details?: object } };
    return { ...frame, error: { ...error, message: summary.en, data: { ...error.data, details: amend(error.data?.details ?? {}) } } };
  }

  private noteMissingModel(missing: MissingMcpModelV1): void {
    if (this.ports.prepareModel === undefined || this.closed || this.models.has(missing.pluginId)) return;
    const build = this.ports.prepareModel;
    this.models.add(missing.pluginId);
    this.modelQueue = this.modelQueue.then(async () => {
      if (this.closed) return;
      this.ports.log(`${MODELS.preparingPrefix} ${missing.pluginId}`);
      let changed: boolean;
      try {
        changed = await build(missing, this.stopping.signal);
      } catch (error) {
        this.models.delete(missing.pluginId);
        const reason = describeMcpFailureV1(error);
        this.failures.set(missing.pluginId, reason);
        if (!this.closed) this.ports.log(`${MODELS.failedPrefix} ${missing.pluginId}: ${reason}`);
        return;
      }
      this.models.delete(missing.pluginId);
      if (this.closed) return;
      this.ports.log(`${changed ? MODELS.readyPrefix : MODELS.unchangedPrefix} ${missing.pluginId}`);
      if (!changed) return void this.failures.set(missing.pluginId, MODELS.unchangedReason);
      this.failures.delete(missing.pluginId);
      this.published.set(missing.pluginId, this.generations);
      this.swap(true);
    });
  }

  private swap(again = false): void {
    if (this.closed) return;
    if (this.candidate !== null) {
      this.swapAgain ||= again;
      return;
    }
    if (this.state !== "ready") {
      this.swapWanted = this.state !== "failed";
      return;
    }
    this.swapWanted = false;
    try {
      const child = this.startWarm();
      this.candidate = child;
      if(this.modern){const discovery=this.modernDiscovery;if(!discovery)throw Error("Modern discovery request required");const id=`${REPLAY_PREFIX}${++this.replays}`;child.discoveryId=id;child.port.send({...discovery,id});this.cancelHandshake=this.ports.schedule?.(HANDSHAKE.candidateMilliseconds,()=>{if(this.candidate===child)this.refreshFailed(`the new server did not answer discovery within ${HANDSHAKE.candidateMilliseconds} ms`);})??(()=>{});}
      else {
        child.port.send(this.handshake());
        this.cancelHandshake = this.ports.schedule?.(HANDSHAKE.candidateMilliseconds, () => {
          if (this.candidate === child) this.refreshFailed(`the new server did not answer the handshake within ${HANDSHAKE.candidateMilliseconds} ms`);
        }) ?? (() => {});
      }
    } catch (error) {
      this.refreshFailed(error instanceof Error ? error.message : String(error));
    }
  }

  private candidateFrame(child: WarmChild, frame: WarmMcpFrame): void {
    if(!isResponse(frame))return this.ports.log("[semio-os-mcp] dropped a frame received before the handshake finished");
    if(this.modern&&frame.id===child.discoveryId){if(frame.error!==undefined||frame.result===undefined)return this.refreshFailed("the new server refused discovery");this.readyChild(child);this.promote(child);return;}
    if (typeof frame.id === "string" && frame.id.startsWith(REPLAY_PREFIX)) return;
    if (frame.id !== WARM_MCP_HANDSHAKE_ID) return this.ports.log(`[semio-os-mcp] dropped a frame received before the handshake finished`);
    if (frame.error !== undefined) return this.refreshFailed(`the new server refused the handshake: ${JSON.stringify(frame.error)}`);
    child.port.send({ jsonrpc: "2.0", method: "notifications/initialized" });
    this.replay(child);
    this.readyChild(child);
    this.promote(child);
  }

  private observe(frame: WarmMcpFrame): void {
    if(frame.method==="server/discover"&&frame.id!==undefined)this.modernDiscovery=frame;
    const uri = (frame.params as { uri?: unknown } | null | undefined)?.uri;
    if (frame.method === "logging/setLevel") this.level = frame.params;
    else if (frame.method === "resources/subscribe" && typeof uri === "string") this.subscriptions.add(uri);
    else if (frame.method === "resources/unsubscribe" && typeof uri === "string") this.subscriptions.delete(uri);
    else if (frame.method === "notifications/roots/list_changed") this.rootsChanged = true;
  }

  private replay(child: WarmChild): void {
    const request = (method: string, params: unknown): void => child.port.send({ jsonrpc: "2.0", id: `${REPLAY_PREFIX}${++this.replays}`, method, params });
    if (this.level !== null) request("logging/setLevel", this.level);
    for (const uri of this.subscriptions) request("resources/subscribe", { uri });
    if (this.rootsChanged) child.port.send({ jsonrpc: "2.0", method: "notifications/roots/list_changed" });
  }

  private forget(child: WarmChild): void {
    for (const [id, entry] of this.forwarded) if (entry.child === child) this.forwarded.delete(id);
  }

  private relayInitiated(child: WarmChild, frame: WarmMcpFrame): void {
    if (frame.method === undefined) return;
    const mapped = (id: number | string | null): string | undefined => [...this.forwarded].find(([, entry]) => entry.child === child && entry.id === id)?.[0];
    if (frame.id === undefined) {
      const requestId = (frame.params as { requestId?: unknown } | null | undefined)?.requestId;
      const gateway = frame.method === "notifications/cancelled" && (typeof requestId === "number" || typeof requestId === "string") ? mapped(requestId) : undefined;
      return this.ports.toClient(gateway === undefined ? frame : { ...frame, params: { ...(frame.params as object), requestId: gateway } });
    }
    if (child === this.server && child.generation === 0) {
      child.asked.add(frame.id);
      return this.ports.toClient(frame);
    }
    const id = `${FORWARD_PREFIX}${++this.requests}`;
    this.forwarded.set(id, { child, id: frame.id });
    this.ports.toClient({ ...frame, id });
  }

  private settleCandidate(): void {
    if (!this.swapAgain) return;
    this.swapAgain = false;
    this.swap();
  }

  private promote(child: WarmChild): void {
    this.cancelHandshake();
    const previous = this.server!;
    this.candidate = null;
    this.server = child;
    if(child.protocolReady)this.ports.protocolReady?.(child.port);
    this.retiring.push(previous);
    this.release(previous);
    if (this.restarting) {
      this.restarting = false;
      this.ports.log(SUPERVISION.recoveredLine);
      for (const queued of this.queue.splice(0)) this.send(child, queued);
    }
    this.announce();
    this.settleCandidate();
    this.observeConfiguredStaging();
  }

  private release(child: WarmChild): void {
    if (child.pending.size !== 0) return;
    this.retiring.splice(this.retiring.indexOf(child), 1);
    this.forget(child);
    child.port.stop();
  }

  private retiringFrame(child: WarmChild, frame: WarmMcpFrame): void {
    if (!isResponse(frame)) return this.relayInitiated(child, frame);
    if (!child.pending.delete(frame.id)) return this.ports.log(REFRESH.droppedFrame);
    const id = clientRequestId(frame.id);
    if (!this.answered(id)) this.ports.toClient(id === frame.id ? frame : { ...frame, id });
    this.release(child);
  }

  private refreshFailed(reason: string): void {
    this.cancelHandshake();
    this.ports.log(`${REFRESH.failedPrefix} ${reason}`);
    this.candidate?.port.stop();
    this.candidate = null;
    this.recover(reason);
    if (this.staged && !this.stagingObserved && !this.swapAgain && !this.restarting) {
      this.stagingObserved = true;
      this.ports.log(policy.definitions.ConfiguredStaging.const.failedLine);
    }
    this.settleCandidate();
  }

  private announce(): void {
    for (const method of LIST_CHANGED) this.ports.toClient({ jsonrpc: "2.0", method });
  }

  private dispatch(frame: WarmMcpFrame): void {
    const children = [this.server!, ...this.retiring];
    if (isResponse(frame)) {
      const entry = typeof frame.id === "string" ? this.forwarded.get(frame.id) : undefined;
      if (entry !== undefined) {
        this.forwarded.delete(frame.id as string);
        return entry.child.port.send({ ...frame, id: entry.id });
      }
      const asker = children.find(child => child.asked.delete(frame.id));
      return (asker ?? this.server!).port.send(frame);
    }
    const requestId = frame.method === "notifications/cancelled" ? (frame.params as { requestId?: unknown } | null | undefined)?.requestId : undefined;
    if (typeof requestId !== "number" && typeof requestId !== "string") return this.send(this.server!, frame);
    const id = nativeRequestId(requestId);
    const cancellation = id === requestId ? frame : { ...frame, params: { ...(frame.params as object), requestId: id } };
    const owner = children.find(child => child.pending.delete(id));
    if (owner === undefined) return this.send(this.server!, cancellation);
    owner.port.send(cancellation);
    if (owner !== this.server) this.release(owner);
  }

  private send(child: WarmChild, frame: WarmMcpFrame): void {
    if (frame.method === undefined || frame.id === undefined) return child.port.send(frame);
    const id = nativeRequestId(frame.id);
    child.pending.add(id);
    if(frame.method==="server/discover"&&!child.protocolReady)child.discoveryId=id;
    child.port.send(id === frame.id ? frame : { ...frame, id });
  }

  private fail(reason: string): void {
    this.failure = reason;
    this.state = "failed";
    for (const cancel of this.deadlines.values()) cancel();
    this.deadlines.clear();
    this.ports.log(`[semio-os-mcp] unavailable: ${reason}`);
    for (const queued of this.queue.splice(0)) this.refuse(queued);
  }

  private refuse(frame: WarmMcpFrame): void {
    if (frame.method !== undefined && frame.id !== undefined) this.ports.toClient({ jsonrpc: "2.0", id: frame.id, error: { code: -32603, message: `semio-os-mcp is unavailable: ${this.failure}` } });
  }
}

/** 🛰️ How a launch brings the real server up. `stage` runs the refresh and reports the exit status; it may call `serving` as soon as a previously published usable server can already run (`command()` is then valid), so the gateway starts it without waiting. After a successful stage `changed` says whether the published binary, catalog or component model set differ from what is serving; absent means changed. `models` builds and publishes the component model of a plugin the serving server reported missing and says whether the model set changed. */
export type WarmMcpLaunch = Readonly<{ bounds?: Readonly<{ clientBytes: number; diagnosticBytes: number; unansweredIds?: number }>; diagnostics?: Writable; expected?: Promise<boolean>; stage: (progress: (line: string) => void, signal: AbortSignal, serving: () => void) => Promise<number>; changed?: () => boolean; models?: (model: MissingMcpModelV1, progress: (line: string) => void, signal: AbortSignal) => Promise<boolean>; command: (signal: AbortSignal) => string | Promise<string>; args: readonly string[]; cwd: string; env: NodeJS.ProcessEnv; input: Readable; output: Writable; onStop?: () => void; onChildBegin?: (path:string,signal:AbortSignal)=>unknown; onChildSpawn?: (token:unknown,pid:number|undefined)=>void; onChildSettled?: (token:unknown)=>void|Promise<void>; onChildProtocolReady?: (token:unknown,pid?:number)=>void; nativeReply?: WarmMcpFrame }>;

const parseFrame = (line: string): WarmMcpFrame | null => {
  try {
    const value: unknown = JSON.parse(line);
    return value !== null && typeof value === "object" && !Array.isArray(value) ? (value as WarmMcpFrame) : null;
  } catch {
    return null;
  }
};

const replayed = new WeakMap<Readable, WarmMcpFrame | undefined>();

/** 🔗️ Replays the already-consumed client bytes from the frontend's anonymous inherited stream, once per input; asked again it answers with the same proposed reply. */
export function takeWarmMcpPreludeV1(input: Readable): WarmMcpFrame | undefined {
  if (replayed.has(input)) return replayed.get(input);
  const descriptor = process.env[PRELUDE.environment];
  delete process.env[PRELUDE.environment];
  if (descriptor === undefined || process.platform === "win32") return undefined;
  if (descriptor.length > 32) throw Error("Invalid native OS MCP prelude");
  const fields = /^(\d+):(\d+):(\d+)$/u.exec(descriptor);
  if (!fields) throw Error("Invalid native OS MCP prelude");
  const fd = Number(fields[1]), size = Number(fields[2]), replySize = Number(fields[3]);
  if (!Number.isSafeInteger(fd) || fd < 3 || size < 1 || size > PRELUDE.maximumBytes || replySize > PRELUDE.maximumBytes || !fstatSync(fd).isSocket()) {
    throw Error("Unowned native OS MCP prelude");
  }
  const bytes = Buffer.alloc(size + replySize);
  try {
    let offset = 0;
    while (offset < bytes.length) {
      const count = readSync(fd, bytes, offset, bytes.length - offset, null);
      if (count === 0) throw Error("Incomplete native OS MCP prelude");
      offset += count;
    }
  } finally { closeSync(fd); }
  if(!prependEarlyMcpInputV1(input,bytes.subarray(0,size)))input.unshift(bytes.subarray(0,size));
  const reply = replySize===0 ? undefined : parseFrame(bytes.toString("utf8",size)) ?? undefined;
  replayed.set(input, reply);
  return reply;
}

/** ⏲️ The timers of one session: a timer that ran or was cancelled is forgotten, the rest end with the session. */
export function createWarmMcpTimersV1() {
  const live = new Set<ReturnType<typeof setTimeout>>();
  return Object.freeze({
    schedule: (milliseconds: number, run: () => void): (() => void) => {
      const timer = setTimeout(() => { live.delete(timer); run(); }, milliseconds);
      live.add(timer);
      return () => { live.delete(timer); clearTimeout(timer); };
    },
    clear: (): void => { for (const timer of live) clearTimeout(timer); live.clear(); },
    size: (): number => live.size,
  });
}

/** 🚀️ Serves MCP over `launch.input`/`launch.output` at once, stages the real server in the background through `launch.stage` and resolves with the exit status once the client or the real server ends the session. When `stage` reports a usable published server first, that server answers at once and the refresh swaps in behind it. stdout carries protocol frames only. */
export function serveWarmMcpGateway(launch: WarmMcpLaunch): Promise<number> {
  let nativeReply = launch.nativeReply;
  return new Promise((resolve) => {
    const bounds = launch.bounds, diagnostics = launch.diagnostics ?? process.stderr;
    let dropped = 0;
    const log = (line: string): void => {
      if (bounds && diagnostics.writableLength > bounds.diagnosticBytes) return void dropped++;
      if (dropped) { diagnostics.write(`${bilingual(BUFFERS.dropped, "count", dropped)}\n`); dropped = 0; }
      diagnostics.write(`${line}\n`);
    };
    const reply = (line: string): void => {
      const unread = launch.output.writableLength;
      if (bounds && unread > bounds.clientBytes) {
        if (stopping) return;
        log(bilingual(BUFFERS.unread, "bytes", unread));
        return stop(1);
      }
      launch.output.write(line);
    };
    const live = new Set<ChildProcess>(),settlements=new Set<Promise<void>>(),startups=new Set<Promise<void>>(),childClaims=new Map<WarmMcpServerPort,{claim:unknown;pid:number|undefined}>();
    let finished = false, stopping = false,settlementFailed=false;
    let client: ReturnType<typeof createInterface> | undefined;
    let requestedExit: number | undefined;
    const timers = createWarmMcpTimersV1();
    const shutdown = policy.definitions.Shutdown.const;
    const staging = new AbortController();
    const signals = ["SIGINT", "SIGTERM", "SIGHUP"] as const;
    const interrupt = (): void => {
      stop(143);
    };
    for (const signal of signals) process.once(signal, interrupt);
    const finish = (code: number): void => {
      if (finished||live.size||settlements.size||startups.size) return;
      finished = true;
      client?.close();
      for (const signal of signals) process.off(signal, interrupt);
      timers.clear();
      staging.abort();
      resolve(settlementFailed?1:code);
    };
    const stop = (code: number): void => {
      if (finished || stopping) return;
      stopping = true;
      requestedExit = code;
      staging.abort();
      launch.onStop?.();
      gateway.clientClosed();
      if (live.size === 0) return finish(code);
      timers.schedule(shutdown.graceMilliseconds + shutdown.terminationMilliseconds + shutdown.killMilliseconds, () => {requestedExit=1;for(const child of live)child.kill("SIGKILL");if(live.size===0)finish(1);});
    };
    const trackSettlement=(claim:unknown):void=>{const pending=Promise.resolve().then(()=>launch.onChildSettled?.(claim)).then(()=>{},error=>{settlementFailed=true;log(`[semio-os-mcp] child settlement failed: ${describeMcpFailureV1(error)}`);if(!stopping)stop(1);});settlements.add(pending);void pending.then(()=>{settlements.delete(pending);if(stopping&&live.size===0)finish(requestedExit??1);});};
    const gateway = new WarmMcpGateway({
      expecting: launch.expected !== undefined,
      toClient: (frame) => reply(`${JSON.stringify(frame)}\n`),
      log,
      abandon: () => stop(1),
      protocolReady:port=>{const child=childClaims.get(port);launch.onChildProtocolReady?.(child?.claim,child?.pid);},
      stockReady: () => log(policy.definitions.ConfiguredStaging.const.readyLine),
      ...(launch.models === undefined ? {} : { prepareModel: (model: MissingMcpModelV1, signal: AbortSignal) => launch.models!(model, log, signal) }),
      schedule: timers.schedule,
      startServer: () => {
        const startup = new AbortController();
        const open = (command:string, proxy?:WarmMcpServerPort):WarmMcpServerPort => {
        const claim=launch.onChildBegin?.(command,startup.signal);let spawned:ChildProcess;try{spawned=spawn(command,[...launch.args],{windowsHide:true,cwd:launch.cwd,env:launch.env,stdio:["pipe","pipe","inherit"]});}catch(error){trackSettlement(claim);throw error;}launch.onChildSpawn?.(claim,spawned.pid);
        live.add(spawned);
        const ready=new Promise<void>((resolve,reject)=>{spawned.once("spawn",resolve);spawned.once("error",reject);});void ready.catch(()=>{});
        let ended = false,settled = false,claimSettled=false,exitReported=false;
        const reaper: ReturnType<typeof setTimeout>[] = [];
        const childPort: WarmMcpServerPort = {
          ready,
          send: (frame) => void spawned.stdin!.write(`${JSON.stringify(frame)}\n`),
          stop: () => {
            if (ended) return;
            ended = true;
            startup.abort();
            spawned.stdin!.end();
            reaper.push(setTimeout(() => {
              spawned.kill("SIGTERM");
              reaper.push(setTimeout(() => spawned.kill("SIGKILL"), shutdown.terminationMilliseconds));
            }, shutdown.graceMilliseconds));
          },
        };
        const port = proxy ?? childPort;
        if (proxy) attached = childPort;
        childClaims.set(port,{claim,pid:spawned.pid});
        const settle = (): void => {
          if(settled)return;settled=true;
          ended = true;
          live.delete(spawned);
          for (const timer of reaper) clearTimeout(timer);
        };
        createInterface({ input: spawned.stdout! }).on("line", (line) => {
          const frame = parseFrame(line);
          if (frame === null) log(`[semio-os-mcp] non-protocol stdout line ignored: ${line.slice(0, 200)}`);
          else gateway.fromServer(frame, port);
        });
        spawned.on("close", (code, signal) => {
          if(!claimSettled){claimSettled=true;trackSettlement(claim);}
          settle();childClaims.delete(port);
          const role = gateway.role(port);
          const restarted = exitReported?false:gateway.serverExited(code, port, signal);
          if (stopping) return live.size === 0 ? finish(requestedExit ?? 1) : undefined;
          if (role === "current" && !restarted) stop(code === 0 && gateway.phase === "failed" ? 1 : code ?? 1);
        });
        spawned.on("error", (error) => {
          exitReported=true;
          const role = gateway.role(port);
          const restarted=gateway.serverExited(null, port);
          log(`[semio-os-mcp] ${error.message}`);
          if (role === "current"&&!restarted) stop(1);
        });
        spawned.stdin!.on("error", error => {
          if (stopping || ended) return;
          const role = gateway.role(port);
          log(`[semio-os-mcp] ${error.message}`);
          if (role === "current") stop(1);
          else gateway.portFailed(port, error.message);
        });
        return port;
        };
        let attached:WarmMcpServerPort|undefined;
        const command=launch.command(startup.signal);
        if(typeof command === "string") return open(command);
        const frames:WarmMcpFrame[]=[];
        let resolveReady!:()=>void,rejectReady!:(error:unknown)=>void;
        const ready=new Promise<void>((resolve,reject)=>{resolveReady=resolve;rejectReady=reject;});
        void ready.catch(()=>{});
        const proxy:WarmMcpServerPort={ready,send:frame=>{if(attached)attached.send(frame);else frames.push(frame);},stop:()=>{startup.abort();attached?.stop();}};
        const pending=Promise.resolve(command).then(async path=>{
          startup.signal.throwIfAborted();
          open(path,proxy);
          for(const frame of frames)attached!.send(frame);
          await attached!.ready;
          resolveReady();
        }).catch(error=>{
          rejectReady(error);
          if(!attached&&!startup.signal.aborted){log(`[semio-os-mcp] ${describeMcpFailureV1(error)}`);const role=gateway.role(proxy);const restarted=gateway.serverExited(null,proxy);if(role==="current"&&!restarted)stop(1);}
        });
        startups.add(pending);
        void pending.then(()=>{startups.delete(pending);if(stopping&&live.size===0)finish(requestedExit??1);});
        return proxy;
      },
    });
    handoffEarlyMcpInputV1(launch.input);
    client = createInterface({ input: launch.input });
    client.on("line", (line) => {
      const frame = parseFrame(line);
      if(frame!==null&&typeof frame.method==="string"&&typeof frame.jsonrpc!=="string"){
        reply(`${JSON.stringify({jsonrpc:"2.0",id:null,error:{code:-32700,message:"parse error: missing or invalid jsonrpc"}})}\n`);return;
      }
      if(frame!==null&&typeof frame.method==="string"&&frame.jsonrpc!=="2.0"){
        if(frame.id!==undefined)reply(`${JSON.stringify({jsonrpc:"2.0",id:frame.id,error:{code:-32600,message:"jsonrpc must be 2.0"}})}\n`);
        return;
      }
      if (frame !== null) {const prepared=nativeReply;nativeReply=undefined;gateway.fromClient(frame, prepared);}
    }).on("close", () => {
      stop(0);
    });
    void launch.expected?.then((expected) => {
      if (!expected) gateway.discoveryUnavailable();
    });
    void launch.stage(log, staging.signal, () => gateway.markUsable()).then(
      (status) => { if (!finished) gateway.stagingFinished(status, status === 0 ? launch.changed?.() ?? true : true); },
      (error: unknown) => {
        if (!staging.signal.aborted) { log(`[semio-os-mcp] ${describeMcpFailureV1(error)}`); gateway.stagingFinished(1); }
      },
    );
  });
}
