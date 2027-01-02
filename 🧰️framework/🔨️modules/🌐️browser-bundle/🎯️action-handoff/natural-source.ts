/** 📚️ One crossing of a picked file into a verified browser actor: either one natural source event or up to 16 staged 64 KiB pages, and the guest's receipt. The file never leaves this device. */
import type { ShardCommandPageCursor, ShardEventEnvelope } from "../../🎭️actor/📮️shard-client/📜️wire/🟦️.ts";

export const BROWSER_ACTOR_NATURAL_SOURCE_PAGE_BYTES = 65_536;
export const BROWSER_ACTOR_NATURAL_SOURCE_PAGES = 16;
const EXTENT_MAXIMUM = 512 * 1024 * 1024;
const ARGUMENT_MAXIMUM_BYTES = 64 * 1024;
const KIND = 241;
const MAXIMUM_U64 = (1n << 64n) - 1n;

export type BrowserActorNaturalSourcePageV1 = Readonly<{ cursor: ShardCommandPageCursor; bytes: Uint8Array }>;
export type BrowserActorNaturalSourceStepV1 = Readonly<{ kind: "natural-source"; seq: string; events: readonly ShardEventEnvelope[]; pages: readonly BrowserActorNaturalSourcePageV1[] }>;
export type BrowserActorNaturalSourceReceiptV1 = Readonly<{ ingress?: Readonly<{ tag: "natural-source-ack" | "backpressure"; val?: unknown }> }>;

const record = (value: unknown): Readonly<Record<string, unknown>> => {
  if (value === null || typeof value !== "object" || Array.isArray(value)) throw new Error("browser-actor-natural-source: invalid step");
  return value as Readonly<Record<string, unknown>>;
};
const require = (condition: boolean): void => {
  if (!condition) throw new Error("browser-actor-natural-source: invalid step");
};
const extent = (value: unknown): boolean => typeof value === "number" && Number.isSafeInteger(value) && value > 0 && value <= EXTENT_MAXIMUM;
const name = (value: unknown): boolean => typeof value === "string" && value.length > 0 && value.length <= 256;

function event(value: unknown, seq: bigint): ShardEventEnvelope {
  const { kind, payload } = record(value);
  if (kind === "wake") return { kind, payload: null };
  const body = record(payload);
  require(body.seq === seq && extent(body.extent));
  if (kind === "natural-source-prepare") {
    const declaration = record(body.declaration);
    require(body.instanceId === 0 && name(declaration.formatKind) && name(declaration.extension) && name(declaration.mediaType) && typeof declaration.binary === "boolean");
    const action = record(body.action);
    require(name(action.id) && action.args instanceof Uint8Array && action.args.byteLength <= ARGUMENT_MAXIMUM_BYTES);
    return { kind, payload: body };
  }
  require(kind === "natural-source-control" && body.owner === 0n && body.kind === KIND && (body.control === "begin" || body.control === "complete" || body.control === "cancel") && record(body.loan).instanceId === 0);
  return { kind: "natural-source-control", payload: body };
}

/** 🛂️ Admits only natural source traffic for the actor's own instance, so this lane can carry no other event or command. */
export function parseBrowserActorNaturalSourceStepV1(value: unknown): BrowserActorNaturalSourceStepV1 {
  const step = record(value);
  require(step.kind === "natural-source" && typeof step.seq === "string" && /^[1-9][0-9]{0,19}$/u.test(step.seq) && Array.isArray(step.events) && Array.isArray(step.pages));
  const seq = BigInt(step.seq as string);
  require(seq <= MAXIMUM_U64);
  const events = step.events as readonly unknown[];
  const pages = step.pages as readonly unknown[];
  require(events.length + pages.length > 0 && (events.length === 0 || pages.length === 0) && events.length <= 1 && pages.length <= BROWSER_ACTOR_NATURAL_SOURCE_PAGES);
  let first: ShardCommandPageCursor | undefined;
  return {
    kind: "natural-source",
    seq: step.seq as string,
    events: events.map((entry) => event(entry, seq)),
    pages: pages.map((entry, at) => {
      const { cursor, bytes } = record(entry);
      const address = record(cursor) as unknown as ShardCommandPageCursor;
      first ??= address;
      require(address.kind === KIND && address.instance === 0 && address.owner === 0n && address.seq === seq &&
        address.commandIndex === 0 && address.commandCount === 1 && address.itemCount === 1);
      require(typeof address.generation === "bigint" && address.generation >= 0n && address.generation <= MAXIMUM_U64 &&
        address.generation === first.generation && extent(address.metadata) && address.metadata === first.metadata);
      const pageCount = Math.ceil(address.metadata / BROWSER_ACTOR_NATURAL_SOURCE_PAGE_BYTES);
      const index = address.pageIndex;
      require(Number.isInteger(index) && index >= 0 && index < pageCount && index === first.pageIndex + at &&
        address.pageCount === pageCount);
      const length = Math.min(BROWSER_ACTOR_NATURAL_SOURCE_PAGE_BYTES, address.metadata - index * BROWSER_ACTOR_NATURAL_SOURCE_PAGE_BYTES);
      require(bytes instanceof Uint8Array && bytes.byteLength === length);
      return { cursor: address, bytes: bytes as Uint8Array };
    }),
  };
}

export function parseBrowserActorNaturalSourceReceiptV1(value: unknown): BrowserActorNaturalSourceReceiptV1 {
  const { ingress } = record(value);
  if (ingress === undefined) return {};
  const { tag, val } = record(ingress);
  require(tag === "natural-source-ack" || tag === "backpressure");
  return { ingress: { tag: tag as "natural-source-ack" | "backpressure", val } };
}

type NaturalSourceAckV1 = Readonly<{ seq?: unknown; phase?: unknown; result?: unknown }>;

/** 🎟️ The guest hands a transfer's receipt to whichever turn of its instance polls first, so the receipt of every turn is kept here until the driver takes it: the answer to a completion before the latest one. */
export function createNaturalSourceReceiptsV1(seq: bigint) {
  let held: Readonly<{ tag: "natural-source-ack"; val: NaturalSourceAckV1 }>[] = [];
  return {
    seq,
    keep(ingress: Readonly<{ tag?: string; val?: unknown }> | undefined): void {
      const val = ingress?.val as NaturalSourceAckV1 | undefined;
      if (ingress?.tag === "natural-source-ack" && val?.seq === seq) held.push({ tag: "natural-source-ack", val });
    },
    take(): Readonly<{ tag: "natural-source-ack"; val: unknown }> | undefined {
      const taken = held.find(({ val }) => val.phase === "complete" && (val.result === "accepted" || val.result === "refused")) ?? held.at(-1);
      held = [];
      return taken;
    },
  };
}
export type NaturalSourceReceiptsV1 = ReturnType<typeof createNaturalSourceReceiptsV1>;
