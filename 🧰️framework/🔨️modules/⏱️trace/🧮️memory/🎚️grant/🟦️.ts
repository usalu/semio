/** 🎚️ The per-device guest memory grant and the module rewrite that makes the engine enforce it. */
import { packUInt } from "../../../🎁️packs/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with { type: "json" };

export const GUEST_MEMORY_GRANT_V1 = schema.const;

export type GuestMemoryDeviceClassV1 = keyof typeof schema.const.deviceCeilingBytes;
export interface GuestMemoryDeclarationV1 {
  readonly wantedBytes?: number | null;
  readonly minimumBytes?: number | null;
}

/** 🧮️ Bytes granted to a guest: what it wants, or the default, capped by the device and cut to whole pages; refused below its minimum. */
export function guestMemoryGrantBytesV1(declared: GuestMemoryDeclarationV1, device: GuestMemoryDeviceClassV1): number {
  const { pageBytes, defaultBytes, deviceCeilingBytes } = schema.const, wanted = declared.wantedBytes ?? defaultBytes;
  if (!Number.isSafeInteger(wanted) || wanted < pageBytes) throw new Error("guest-memory.declaration-invalid");
  const granted = Math.floor(Math.min(wanted, deviceCeilingBytes[device]) / pageBytes) * pageBytes;
  if (granted < (declared.minimumBytes ?? 0)) throw new Error("guest-memory.minimum-unavailable");
  return granted;
}

/** 🪚️ Sets the declared maximum of every memory a core module defines to `maximumBytes`, raising or lowering it; a module that already declares it is returned as is. Self-contained: the shard worker embeds its source. */
export function setWasmMemoryMaximumV1(module: Uint8Array, maximumBytes: number): Uint8Array {
  const pages = maximumBytes / 65536;
  if (!Number.isSafeInteger(pages) || pages < 1 || pages > 65536) throw new Error("guest-memory.maximum-invalid");
  const read = (at: number): [number, number] => {
    let value = 0, scale = 1, next = at;
    for (;;) {
      const byte = module[next++];
      if (byte === undefined || next - at > 5) throw new Error("guest-memory.module-invalid");
      value += (byte & 127) * scale;
      if (byte < 128) return [value, next];
      scale *= 128;
    }
  };
  const write = (value: number): number[] => {
    const out: number[] = [];
    do { const byte = value % 128; value = Math.floor(value / 128); out.push(value > 0 ? byte | 128 : byte); } while (value > 0);
    return out;
  };
  for (let at = 8; at < module.length;) {
    const id = module[at], [size, body] = read(at + 1), end = body + size;
    if (id !== 5) { at = end; continue; }
    const [count, first] = read(body), section = write(count);
    let cursor = first, changed = false;
    for (let index = 0; index < count; index += 1) {
      const flags = module[cursor]!, [minimum, afterMinimum] = read(cursor + 1);
      if (flags > 1) throw new Error("guest-memory.memory-kind-unsupported");
      const [maximum, next] = flags === 1 ? read(afterMinimum) : [null, afterMinimum];
      if (minimum > pages) throw new Error("guest-memory.minimum-exceeds-grant");
      changed ||= maximum !== pages;
      section.push(1, ...write(minimum), ...write(pages));
      cursor = next;
    }
    if (!changed) return module;
    const head = [5, ...write(section.length), ...section], rewritten = new Uint8Array(at + head.length + module.length - end);
    rewritten.set(module.subarray(0, at));
    rewritten.set(head, at);
    rewritten.set(module.subarray(end), at + head.length);
    return rewritten;
  }
  return module;
}

/** 🎫️ The `quotas` value `instance-open` carries to the guest. The grant is an exact unsigned integer: a JavaScript number travels as a float, which the guest refuses together with every other quota. */
export const guestMemoryQuotasV1 = (memoryBytes: number | null) => (memoryBytes === null ? {} : { memoryBytes: packUInt(BigInt(memoryBytes)) });
