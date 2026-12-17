import { decodeAppFrame } from "@semio-tech/framework/app-channel";
import { decodePackValue } from "@semio-tech/framework/packs";
import type { PluginDispatchHintV1 } from "@semio-tech/framework";
import { shellFrameBytes, type WireVariant } from "../🪝️wire-codec/🟦️.ts";

/** 🎟️ Observes one exact accepted command reply without consuming its frame. */
export function createStartedOperationObserverV1(instanceId: number, sequence: number | null, notify: PluginDispatchHintV1["onOperationStarted"], current: () => boolean): (effects: readonly WireVariant[]) => void {
  let observed = false;
  const exact = (value: unknown): value is string => typeof value === "string" && value.length <= 20 && /^(0|[1-9][0-9]*)$/u.test(value) && BigInt(value) <= 0xffffffffffffffffn;
  return effects => {
    if (observed || !notify || sequence === null || !current()) return;
    for (const effect of effects) {
      try {
        const bytes = shellFrameBytes(effect, instanceId);
        if (!bytes) continue;
        const frame = decodeAppFrame(bytes);
        if (("Done" in frame && frame.Done.in_reply_to === sequence) || ("Error" in frame && frame.Error.in_reply_to === sequence)) { observed = true; return; }
        if (!("Invocation" in frame) || frame.Invocation.in_reply_to !== sequence || frame.Invocation.output.length === 0) continue;
        const output = decodePackValue(new Uint8Array(frame.Invocation.output));
        if (typeof output !== "object" || output === null || Array.isArray(output)) continue;
        const value = output as { operationId?: unknown; generation?: unknown };
        if (!exact(value.operationId) || !exact(value.generation) || !current()) continue;
        observed = true;
        notify({ operationId: value.operationId, generation: value.generation });
        return;
      } catch {}
    }
  };
}
