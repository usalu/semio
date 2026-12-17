/** 📬️ Correlates a signed cold-pair's bounded page effects without consuming unrelated effects. */
import { encodePackValue } from "@semio-tech/framework/packs";
import type { BrowserActorChildValue } from "@semio-tech/framework-plugin/browser-bundle/child";
import { browserActorRecord, browserActorTurnResult, wipeBrowserActorValue } from "../../🧩️actor-wire-helpers/🟦️.ts";
import { COLD_PAIR_BLOB_PLAN_CAPABILITY, COLD_PAIR_BLOB_PLAN_EXTENSION, type beginColdPairBlobCustody } from "./🟦️.ts";

type Custody = ReturnType<typeof beginColdPairBlobCustody>;
const decoder = new TextDecoder("utf-8", { fatal: true });
function bytes(value: BrowserActorChildValue | undefined, maximum: number): Uint8Array {
  if (value instanceof Uint8Array && value.length <= maximum) return value;
  if (Array.isArray(value) && value.length <= maximum && value.every(byte => typeof byte === "number" && Number.isInteger(byte) && byte >= 0 && byte <= 255)) return Uint8Array.from(value as number[]);
  throw new Error("cold-pair.blob-effect.extent");
}

/** 🧭️ Separates recognized effects; caller retains and routes every unrelated effect before releasing the turn. */
export async function collectColdPairBlobEffects(value: BrowserActorChildValue, owner: Custody, signal: AbortSignal) {
  const result = browserActorTurnResult(value), effects = result.effects;
  if (effects !== undefined && !Array.isArray(effects)) throw new Error("cold-pair.blob-effect.shape");
  const events: BrowserActorChildValue[] = [], unrelated: BrowserActorChildValue[] = [];
  try { for (const raw of (effects ?? []) as BrowserActorChildValue[]) {
    const effect = browserActorRecord(raw, "cold-pair.blob-effect.shape");
    if (effect.tag !== "invoke-extension" && effect.tag !== "blob-load") { unrelated.push(raw); continue; }
    const body = browserActorRecord(effect.val, "cold-pair.blob-effect.body");
    const params = browserActorRecord(body.params, "cold-pair.blob-effect.params");
    const plan = effect.tag === "invoke-extension" && params.extensionId === COLD_PAIR_BLOB_PLAN_EXTENSION && params.capability === COLD_PAIR_BLOB_PLAN_CAPABILITY;
    if (!plan && effect.tag !== "blob-load") { unrelated.push(raw); continue; }
    const req = body.req;
    if (typeof req !== "bigint" || req <= 0n || req > 0xffffffffffffffffn) throw new Error("cold-pair.blob-effect.request");
    signal.throwIfAborted();
    let payload: Uint8Array | undefined;
    try {
      if (plan) { owner.accept(decoder.decode(bytes(params.payload, 256))); payload = new Uint8Array(); }
      else { if (typeof params.hash !== "string") throw new Error("cold-pair.blob-effect.hash"); payload = await owner.read(params.hash, signal); }
      signal.throwIfAborted();
      events.push({ tag: "completed", val: { req, outcome: { tag: "ok", val: payload } } } as BrowserActorChildValue);
    } catch (error) {
      payload?.fill(0);
      signal.throwIfAborted();
      const message = (error instanceof Error ? error.message : String(error)).slice(0, 256);
      const fault = encodePackValue({ origin: "os", severity: "error", code: plan ? "cold-pair.blob-plan" : "cold-pair.blob-read", message, retryable: false });
      events.push({ tag: "completed", val: { req, outcome: { tag: "fault", val: fault } } } as BrowserActorChildValue);
    }
  } } catch (error) { for (const event of events) wipeBrowserActorValue(event); throw error; }
  return { events, unrelated };
}
