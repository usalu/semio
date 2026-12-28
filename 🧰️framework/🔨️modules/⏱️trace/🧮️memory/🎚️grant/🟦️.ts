/** 🎚️ The per-device guest memory grant and the module rewrite that makes the engine enforce it. */
import { packUInt } from "../../../🎁️packs/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with { type: "json" };

export const GUEST_MEMORY_GRANT_V1 = schema.const;

export type GuestMemoryDeviceClassV1 = keyof typeof schema.const.deviceCeilingBytes;
export interface GuestMemoryDeclarationV1 {
  readonly wantedBytes?: number | null;
  readonly minimumBytes?: number | null;
}

/** 📱️ The device class memory is granted by, from the shorter side of the screen, so a phone held sideways stays a
 * phone; the screen, never the window, so a narrow desktop window is none. An unknown screen counts as a desktop. */
export function guestMemoryDeviceClassV1(screenWidth: number, screenHeight: number): GuestMemoryDeviceClassV1 {
  const side = Math.min(screenWidth, screenHeight), { mobile, tablet } = schema.const.shortSideMaximumPx;
  if (!Number.isFinite(side)) return "desktop";
  return side <= mobile ? "mobile" : side <= tablet ? "tablet" : "desktop";
}

/** 🧮️ Bytes granted to a guest: what it wants, or the default, capped by the device and cut to whole pages; refused below its minimum. */
export function guestMemoryGrantBytesV1(declared: GuestMemoryDeclarationV1, device: GuestMemoryDeviceClassV1): number {
  const { pageBytes, defaultBytes, deviceCeilingBytes } = schema.const, wanted = declared.wantedBytes ?? defaultBytes;
  if (!Number.isSafeInteger(wanted) || wanted < pageBytes) throw new Error("guest-memory.declaration-invalid");
  const granted = Math.floor(Math.min(wanted, deviceCeilingBytes[device]) / pageBytes) * pageBytes;
  if (granted < (declared.minimumBytes ?? 0)) throw new Error("guest-memory.minimum-unavailable");
  return granted;
}

/** 🪚️ Rewrites a core memory section without retaining code or data. The shard worker embeds this function. */
export function grantWasmMemoryStreamV1(source: ReadableStream<Uint8Array>, maximumBytes: number): ReadableStream<Uint8Array> {
  const pages = maximumBytes / 65536;
  if (!Number.isSafeInteger(pages) || pages < 1 || pages > 65536) throw new Error("guest-memory.maximum-invalid");
  const reader = source.getReader();
  let chunk: Uint8Array = new Uint8Array(0), offset = 0, closed = false;
  const hasByte = async (): Promise<boolean> => {
    while (offset === chunk.length) {
      const result = await reader.read();
      if (result.done) return false;
      chunk = result.value;
      offset = 0;
    }
    return true;
  };
  const byte = async (): Promise<number> => {
    if (!await hasByte()) throw new Error("guest-memory.module-invalid");
    return chunk[offset++]!;
  };
  const read = async (next: () => Promise<number>, encoding?: number[]): Promise<number> => {
    let value = 0;
    for (let index = 0; index < 5; index++) {
      const part = await next();
      encoding?.push(part);
      if (index === 4 && part > 15) break;
      value += (part & 127) * 128 ** index;
      if (part < 128) return value;
    }
    throw new Error("guest-memory.module-invalid");
  };
  const write = (value: number): number[] => {
    const bytes: number[] = [];
    do {
      const part = value % 128;
      value = Math.floor(value / 128);
      bytes.push(part + (value > 0 ? 128 : 0));
    } while (value > 0);
    return bytes;
  };
  async function* forward(remaining: number): AsyncGenerator<Uint8Array> {
    while (remaining > 0) {
      if (!await hasByte()) {
        if (remaining === Infinity) return;
        throw new Error("guest-memory.module-invalid");
      }
      const size = Math.min(remaining, chunk.length - offset);
      const slice = chunk.subarray(offset, offset + size);
      offset += size;
      remaining -= size;
      yield slice;
    }
  }
  async function* rewrite(): AsyncGenerator<Uint8Array> {
    yield* forward(8);
    while (await hasByte()) {
      const id = chunk[offset++]!;
      const header = [id];
      let remaining = await read(byte, header);
      if (id !== 5) {
        yield Uint8Array.from(header);
        yield* forward(remaining);
        continue;
      }
      const memoryByte = () => {
        if (remaining-- === 0) throw new Error("guest-memory.module-invalid");
        return byte();
      };
      const count = await read(memoryByte);
      const limits = write(count);
      for (let index = 0; index < count; index++) {
        const flags = await memoryByte();
        if (flags !== 0 && flags !== 1) throw new Error("guest-memory.memory-kind-unsupported");
        const minimum = await read(memoryByte);
        const maximum = flags === 1 ? await read(memoryByte) : 65536;
        if (maximum < minimum || maximum > 65536) throw new Error("guest-memory.module-invalid");
        if (minimum > pages) throw new Error("guest-memory.minimum-exceeds-grant");
        limits.push(1, ...write(minimum), ...write(pages));
      }
      if (remaining !== 0) throw new Error("guest-memory.module-invalid");
      yield Uint8Array.from([5, ...write(limits.length)]);
      yield Uint8Array.from(limits);
      yield* forward(Infinity);
      return;
    }
  }
  const output = rewrite();
  const close = async (reason: unknown) => {
    if (closed) return;
    closed = true;
    try { await reader.cancel(reason); } finally { reader.releaseLock(); }
  };
  return new ReadableStream<Uint8Array>({
    async pull(controller) {
      try {
        const next = await output.next();
        if (closed) return;
        if (next.done) {
          closed = true;
          reader.releaseLock();
          controller.close();
        } else controller.enqueue(next.value);
      } catch (error) {
        await close(error).catch(() => undefined);
        throw error;
      }
    },
    cancel: close,
  });
}

/** 🎫️ The `quotas` value `instance-open` carries to the guest. The grant is an exact unsigned integer: a JavaScript number travels as a float, which the guest refuses together with every other quota. */
export const guestMemoryQuotasV1 = (memoryBytes: number | null) => (memoryBytes === null ? {} : { memoryBytes: packUInt(BigInt(memoryBytes)) });
