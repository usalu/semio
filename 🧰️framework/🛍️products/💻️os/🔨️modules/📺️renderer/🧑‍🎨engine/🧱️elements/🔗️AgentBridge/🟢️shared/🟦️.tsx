/** 🟢️ The shared declarations of useAgentBridge. */
import { readPublishedPageOrigins } from "@semio-tech/framework/assets/published-page";
import { AGENT_BRIDGE_OFFER_ENDPOINT, BRIDGE_DISCOVERY_MIN_INTERVAL_MS, agentBridgeOfferDeclaredV1, probeAgentBridgeOffer, nextBridgeDiscoveryIntervalMs, sameAgentBridgeOffer, type AgentBridgeConfig, type AgentBridgeOfferScopeV1, type BridgeOfferFetch } from "../🛰️offer/🟦️.ts";
import { useEffect, useRef, useState } from "../../⚛️react-port/🟦️.ts";
import { defaultShellState, reduce, type ShellCommand, type ShellState } from "@semio-tech/framework/shell";
import { type ApprovalDecision, type ApprovalWithdrawal, type BridgeFlags, type BridgeInstanceRef, type ShellKind, type ShellToGateway } from "@semio-tech/framework/mcp/bridge";
import { encodeShellAppFrame, shellAppFault, type ShellAppCommandV1, type ShellAppFrameV1 } from "@semio-tech/framework/mcp/channel";

export type UseDiscoveredAgentBridgeConfigOptions = {
  readonly enabled?: boolean;
  /** 📣️ Whether the build declares a supervisor endpoint; defaults to {@link agentBridgeOfferDeclaredV1}. */
  readonly declared?: boolean;
  readonly endpoint?: string;
  readonly fetchImpl?: BridgeOfferFetch;
  /** 🎯️ Who this shell is right now, re-read before every poll — its hub origin, open space and the agents its human
   * delegated there (`AgentBridgeOfferScopeV1`); omitted, the shell is in no hub space and dials only local offers. */
  readonly offerScope?: (signal: AbortSignal) => Promise<AgentBridgeOfferScopeV1>;
};

/** 🛰️ The live supervisor offer, re-asked on a backoff. The returned object identity changes **only**
 * when `url` or `admissionProof` actually change, so an unchanged offer polled a hundred times never
 * re-runs {@link useAgentBridge}'s socket effect — the redial storm U1 already had to fix once. */
export function useDiscoveredAgentBridgeConfig(options: UseDiscoveredAgentBridgeConfigOptions = {}): AgentBridgeConfig | null {
  const { enabled = true, declared = agentBridgeOfferDeclaredV1(), endpoint = AGENT_BRIDGE_OFFER_ENDPOINT, fetchImpl, offerScope } = options;
  const [config, setConfig] = useState<AgentBridgeConfig | null>(null);
  const fetchImplRef = useRef(fetchImpl);
  fetchImplRef.current = fetchImpl;
  const offerScopeRef = useRef(offerScope);
  offerScopeRef.current = offerScope;

  useEffect(() => {
    if (!enabled || !declared || Object.keys(readPublishedPageOrigins()).length > 0) {
      setConfig(null);
      return;
    }
    let disposed = false;
    let timer: ReturnType<typeof setTimeout> | null = null;
    let interval = BRIDGE_DISCOVERY_MIN_INTERVAL_MS;
    const abort = new AbortController();

    const poll = async (): Promise<void> => {
      const scope = await (offerScopeRef.current?.(abort.signal) ?? Promise.resolve(null)).catch(() => null);
      if (disposed) return;
      const { offer: discovered, absent } = await probeAgentBridgeOffer(endpoint, fetchImplRef.current, abort.signal, scope);
      if (disposed) return;
      setConfig((current) => (sameAgentBridgeOffer(current, discovered) ? current : discovered));
      if (absent) return;
      interval = nextBridgeDiscoveryIntervalMs(interval, discovered);
      if (!disposed) timer = setTimeout(() => void poll(), interval);
    };

    void poll();
    return () => {
      disposed = true;
      abort.abort();
      if (timer !== null) clearTimeout(timer);
    };
  }, [enabled, declared, endpoint]);

  return config;
}

/** 📦️ Wire payload codec for the `bytes` fields inside `ShellState`/`ShellStatePatch`/
 * `ShellCommand`/`AppCommand` bridge frames. `📋️master.md` §2.2 names these `pack`, but that
 * binary format lives in `semio-framework-actor` — a peer ticket's exclusive, mid-rewrite
 * territory (`📌️important.md`'s collision matrix, packet A4) this packet must not depend on
 * (mirrors P1b's own §7.5 deviation for the frame envelope itself). Plain JSON is what the
 * gateway's own dispatch already expects on the other end (P9 report §8.4:
 * `serde_json::from_value::<ShellCommand>`), so it is used symmetrically here for both
 * directions. */
export function encodeJsonPayload(value: unknown): Uint8Array {
  return new TextEncoder().encode(JSON.stringify(value));
}

export function decodeJsonPayload<T>(bytes: Uint8Array): T {
  return JSON.parse(new TextDecoder("utf-8").decode(bytes)) as T;
}

/** 📤️ Builds the `shellState` frame publishing a full snapshot — sent on `welcome` and whenever
 * a `shellStatePatch`'s `baseRevision` would not match (this packet always sends full snapshots;
 * P11's real adoption packet can add patch diffing without touching this frame shape). */
export function buildShellStateFrame(state: ShellState): ShellToGateway {
  return { variant: "shellState", revision: BigInt(state.revision), state: encodeJsonPayload(state) };
}

/** 🎛️ The host's real chrome as the bridge sees it: `observe` reads its `ShellState` (`null` until mounted) and `execute` moves it for one `ShellCommand`, answering `null` or the fault that refused it, later when the command starts work whose outcome decides that — a command the chrome cannot honour is never acknowledged. */
/** 📣️ Sends a frame nobody asked for about one instance, at any time after a command. */
export type AgentShellNoticeV1 = (instanceId: string, frame: ShellAppFrameV1) => void;
export type AgentShellPortV1 = Readonly<{ observe: () => ShellState | null; execute: (command: ShellCommand, notice?: AgentShellNoticeV1, approved?: boolean) => string | null | Promise<string | null> }>;

/** 🔌️ A port that follows `current`, for a bridge mounted before the chrome it drives. */
export function followAgentShellPortV1(slot: { readonly current: AgentShellPortV1 }): AgentShellPortV1 {
  return { observe: () => slot.current.observe(), execute: (...request) => slot.current.execute(...request) };
}

/** 🧮️ The port of a host with no chrome of its own (an embedder, a harness): the shell schema's reducer over one held state. */
export function createReducerShellPortV1(initial: ShellState = defaultShellState()): AgentShellPortV1 {
  let state = initial;
  return {
    observe: () => state,
    execute: (command) => {
      const result = reduce(state, command, Date.now());
      if (!result.ok) return result.error.kind;
      state = result.state;
      return null;
    },
  };
}

/** 🔢️ Stamps observed states with the published revision: it moves exactly when the content does. */
export function createShellStateStampV1(): (state: ShellState) => { readonly state: ShellState; readonly changed: boolean } {
  let content = "";
  let revision = 0;
  return (observed) => {
    const next = JSON.stringify({ ...observed, revision: 0 });
    const changed = next !== content;
    if (changed) {
      content = next;
      revision += 1;
    }
    return { state: { ...observed, revision }, changed };
  };
}

export type ApplyInboundShellCommandOutcome = {
  /** 🎮️ `null` only when `commandBytes` failed to decode. */
  readonly command: ShellCommand | null;
  readonly resultFrame: Extract<ShellToGateway, { variant: "shellCommandResult" }>;
};

/** 🧮️ Runs one inbound `shellCommand` frame's JSON payload on `port` and builds its `shellCommandResult` answer. */
export async function applyInboundShellCommand(port: AgentShellPortV1, seq: bigint, commandBytes: Uint8Array, send: (message: ShellToGateway) => void = () => {}, approved = false): Promise<ApplyInboundShellCommandOutcome> {
  let command: ShellCommand;
  try {
    command = decodeJsonPayload<ShellCommand>(commandBytes);
  } catch (error) {
    const fault = error instanceof Error ? error.message : "malformed ShellCommand payload";
    return { command: null, resultFrame: { variant: "shellCommandResult", inReplyTo: seq, ok: false, fault } };
  }
  let fault: string | null;
  try {
    fault = await port.execute(command, (instanceId, frame) => send({ variant: "appFrames", inReplyTo: 0n, instanceId, frames: [encodeShellAppFrame(frame)] }), approved);
  } catch (error) {
    fault = error instanceof Error ? error.message : "shell command failed";
  }
  return { command, resultFrame: { variant: "shellCommandResult", inReplyTo: seq, ok: fault === null, fault } };
}

/** 🗿️ One inbound `appCommand` frame, decoded, with the correlation id its answer must carry.
 * `instanceId` is the shell's OWN plugin-instance id (the one this shell published in its
 * `instances` frame) — the gateway resolved it from the shell's census, never invented it. */
export type AgentAppCommandRequest = {
  readonly seq: bigint;
  readonly instanceId: string;
  readonly command: ShellAppCommandV1;
};

/** 🧑‍🔧️ What a host (`🏛️ShellHost`) supplies to make this shell the agent's document owner: it
 * executes `request` against the LIVE plugin instance — through the same action-dispatch lane the
 * UI uses, so the human sees the edit and can undo it — and answers the frames. Returning an
 * `error` frame is a first-class outcome; throwing is turned into one, never into silence. */
/** 📣️ `notice` sends a frame nobody asked for, about the same instance, at any time after the request. */
export type AgentAppCommandHandler = (request: AgentAppCommandRequest, notice: (frame: ShellAppFrameV1) => void) => Promise<readonly ShellAppFrameV1[]> | readonly ShellAppFrameV1[];

/** 🚫️ The answer a shell with no artifact route mounted gives. It is a REFUSAL, not a timeout: the
 * agent learns immediately that this shell renders the agent chrome but does not own documents for
 * it, and its session can be re-resolved onto the headless channel instead of burning a wall
 * budget. */
/** 📇️ The stable empty census — a fresh `[]` per render would re-publish an `instances` frame on
 * every render, which is exactly the redial-storm class of defect one level down. */
export const EMPTY_INSTANCES: readonly BridgeInstanceRef[] = [];

export const NO_ARTIFACT_ROUTE_MESSAGE = "this shell has no live artifact route mounted — it renders the agent surface but does not execute artifact commands; resolve a headless context (`--folder`/`--hub`) for mutations";

/** 🔶️ Builds the `appFrames` answer for one request, never throwing: a handler that rejects or
 * throws becomes a single `channel.not-wired` error frame naming the failure. The correlation id
 * and the instance id are echoed verbatim — the gateway refuses a reply addressed elsewhere. */
export async function answerAgentAppCommand(request: AgentAppCommandRequest, handler: AgentAppCommandHandler | undefined, send: (message: ShellToGateway) => void = () => {}): Promise<ShellToGateway> {
  const notice = (frame: ShellAppFrameV1): void => send({ variant: "appFrames", inReplyTo: 0n, instanceId: request.instanceId, frames: [encodeShellAppFrame(frame)] });
  let frames: readonly ShellAppFrameV1[];
  if (handler === undefined) {
    frames = [shellAppFault("plugin.unavailable", NO_ARTIFACT_ROUTE_MESSAGE)];
  } else {
    try {
      frames = await handler(request, notice);
    } catch (error) {
      frames = [shellAppFault("channel.not-wired", error instanceof Error ? error.message : "the shell's artifact route failed without a message")];
    }
  }
  return { variant: "appFrames", inReplyTo: request.seq, instanceId: request.instanceId, frames: frames.map((frame) => encodeShellAppFrame(frame)) };
}

/** 🚦️ `unavailable` and `incompatible` are terminal for one offer: the gateway did not answer the
 * handshake within {@link BRIDGE_HANDSHAKE_DEADLINE_MS} {@link BRIDGE_UNANSWERED_ATTEMPTS} times, or
 * refused / welcomed with another bridge version. The shell then stops dialling that offer and waits
 * for a different one (a restarted gateway publishes a new url and proof). */
export type AgentBridgeStatus = "disabled" | "connecting" | "open" | "reconnecting" | "closed" | "unavailable" | "incompatible";

/** 🤝️ The bridge versions an `incompatible` status names, so the notice can say which side is older. */
export type AgentBridgeVersionMismatch = { readonly gateway: number; readonly shell: number };

export type AgentBridgePresence = { readonly active: boolean; readonly label: string; readonly invocationId: string | null };

export const IDLE_PRESENCE: AgentBridgePresence = { active: false, label: "", invocationId: null };

export type PendingAgentApproval = { readonly approvalId: string; readonly summary: string; readonly requestedAtMs: number };

/** 💬️ One entry of the live agent conversation, exactly as the bridge reported it. `userMessage` is
 * a turn this shell itself sent (echoed locally the moment the frame leaves, so the panel is never
 * behind the human's own typing); every other kind is a real `GatewayToShell` frame the gateway
 * emitted from its own `tools/call` dispatch or approval gate. Nothing here is synthesised from a
 * guess: a tool call with no result yet simply has `state: "running"`. */
export type AgentConversationEntry =
  | { readonly kind: "userMessage"; readonly id: string; readonly text: string; readonly atMs: number }
  /** 🛑️ `cancelling` is this shell's own optimistic state between `cancelToolCall` leaving and the
   * gateway's real `agentToolResult` landing: cancellation is cooperative, so the call may still
   * succeed, fail, or settle as cancelled — the panel says "asked to stop", never "stopped". */
  | { readonly kind: "toolCall"; readonly id: string; readonly toolName: string; readonly args: string; readonly state: "running" | "cancelling" | "ok" | "failed"; readonly summary: string | null; readonly atMs: number }
  /** ⛩️ `withdrawn` is the gateway taking the request back before anyone here decided it — the call was
   * cancelled, the countdown ran out, or a newer shell now carries it (`withdrawal` says which). */
  | { readonly kind: "approval"; readonly id: string; readonly summary: string; readonly state: "pending" | "resolved" | "withdrawn"; readonly decision: ApprovalDecision | null; readonly withdrawal: ApprovalWithdrawal | null; readonly atMs: number }
  /** 🗄️ The agent's own words, from a `GatewayToShell.agentReply` frame. `state` is `"streaming"`
   * until the chunk marked `complete` lands, so the panel can say a turn is still arriving without
   * guessing; `text` is the chunks concatenated in arrival order, never re-ordered or re-flowed. */
  | { readonly kind: "agentMessage"; readonly id: string; readonly text: string; readonly state: "streaming" | "complete"; readonly inReplyTo: string | null; readonly atMs: number };

/** ✂️ How many conversation entries the panel retains. The bridge is a live view, not an archive:
 * an agent running for hours must not grow this array without bound, and the oldest entries are the
 * least useful ones to keep. */
export const AGENT_CONVERSATION_MAX_ENTRIES = 200;

/** ➕️ Appends one entry and trims to {@link AGENT_CONVERSATION_MAX_ENTRIES}, oldest first. */
export function appendConversationEntry(current: readonly AgentConversationEntry[], entry: AgentConversationEntry): readonly AgentConversationEntry[] {
  const next = [...current, entry];
  return next.length > AGENT_CONVERSATION_MAX_ENTRIES ? next.slice(next.length - AGENT_CONVERSATION_MAX_ENTRIES) : next;
}

/** 🔁️ Replaces the NEWEST entry with `id`, leaving the rest untouched — how a `toolCall` becomes its
 * own result and a `pending` approval becomes a resolved one, in place, rather than as a second row.
 * Gateway ids (`inv_1`, `rep_1`) restart at 1 with every gateway process, so an older settled row can
 * share an id with the live one and must never be rewritten by it. */
export function updateConversationEntry(current: readonly AgentConversationEntry[], id: string, update: (entry: AgentConversationEntry) => AgentConversationEntry): readonly AgentConversationEntry[] {
  const at = current.map((entry) => entry.id).lastIndexOf(id);
  return at < 0 ? current : current.map((entry, index) => (index === at ? update(entry) : entry));
}

/** 🔌️ Settles what a lost connection can no longer settle: running tool calls become `failed`, streaming
 * replies `complete`, so no row keeps a live Cancel button for a gateway that is gone. */
export function interruptConversation(current: readonly AgentConversationEntry[], summary: string): readonly AgentConversationEntry[] {
  const interrupted = (entry: AgentConversationEntry) => (entry.kind === "toolCall" && (entry.state === "running" || entry.state === "cancelling")) || (entry.kind === "agentMessage" && entry.state === "streaming");
  if (!current.some(interrupted)) return current;
  return current.map((entry) => (entry.kind === "toolCall" && interrupted(entry) ? { ...entry, state: "failed" as const, summary } : entry.kind === "agentMessage" && interrupted(entry) ? { ...entry, state: "complete" as const } : entry));
}

export type UseAgentBridgeOptions = {
  /** 🪝️ Omit it (the product case) and the hook discovers the live gateway offer from the local
   * supervisor on {@link AGENT_BRIDGE_OFFER_ENDPOINT}; pass one (including `null`) and discovery is
   * off entirely, which is what every test and every embedder with its own supervisor does. */
  readonly config?: AgentBridgeConfig | null;
  /** 🔎️ Overrides for the discovery seam — the endpoint path and the `fetch` used to ask it. */
  /** 📣️ See {@link UseDiscoveredAgentBridgeConfigOptions.declared}. */
  readonly discoveryDeclared?: boolean;
  readonly discoveryEndpoint?: string;
  readonly discoveryFetch?: BridgeOfferFetch;
  /** 🔷️ See {@link UseDiscoveredAgentBridgeConfigOptions.offerScope}. */
  readonly offerScope?: (signal: AbortSignal) => Promise<AgentBridgeOfferScopeV1>;
  readonly shellKind?: ShellKind;
  readonly shellSessionId?: string;
  readonly principalActor?: string;
  readonly flags?: BridgeFlags;
  /** 🎛️ See {@link AgentShellPortV1}; omit it for a reducer-backed port. */
  readonly shellPort?: AgentShellPortV1;
  /** 🔸️ Makes this shell the agent's document owner. Omit it and every inbound `appCommand` is
   * answered with {@link NO_ARTIFACT_ROUTE_MESSAGE} — the shell still renders the agent surface,
   * it just does not claim to execute mutations. */
  readonly onAppCommand?: AgentAppCommandHandler;
  /** 📣️ The live plugin instances this shell owns, published as `instances` frames whenever the
   * array's identity changes. The gateway resolves an `AppCommand`'s target from this census, so a
   * shell that publishes nothing is a shell no artifact verb can address. */
  readonly instances?: readonly BridgeInstanceRef[];
};

export const RECONNECT_BASE_MS = 1000;

export const RECONNECT_MAX_MS = 30000;

export const PING_INTERVAL_MS = 20000;

/** ⏳️ How long a dialled gateway has to answer `hello` with `welcome` or `refused`. */
export const BRIDGE_HANDSHAKE_DEADLINE_MS = 8000;

/** 🔢️ How many dials in a row may go unanswered before the offer is `unavailable`. */
export const BRIDGE_UNANSWERED_ATTEMPTS = 3;
