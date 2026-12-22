import { createHash } from "node:crypto";
import { mkdtempSync, readFileSync, rmSync, statSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";

/** 🪶️ Removes DWARF custom sections and optionally core names while preserving executable code and data. @see https://github.com/bytecodealliance/jco */
export function stripWasmDebugSectionsV1(bytes: Uint8Array, stripNames = false): Uint8Array {
  const source = Buffer.from(bytes.buffer, bytes.byteOffset, bytes.byteLength);
  const readVarint = (buffer: Buffer, at: number): readonly [number, number] => { let value = 0, shift = 0, position = at, byte: number; do { byte = buffer[position++]!; value += (byte & 127) * 2 ** shift; shift += 7; } while (byte & 128); return [value, position]; };
  const writeVarint = (value: number): Buffer => { const out: number[] = []; let rest = value; do { let byte = rest % 128; rest = Math.floor(rest / 128); if (rest) byte |= 128; out.push(byte); } while (rest); return Buffer.from(out); };
  const walk = (buffer: Buffer): { parts: Buffer[]; length: number; changed: boolean } => {
    const parts: Buffer[] = [buffer.subarray(0, 8)];
    let outputLength = parts[0]!.length, changed = false;
    const component = buffer[4] === 0x0d;
    for (let at = 8; at < buffer.length;) {
      const id = buffer[at]!, [length, start] = readVarint(buffer, at + 1), end = start + length, body = buffer.subarray(start, end);
      if (component && (id === 1 || id === 4)) {
        const next = walk(body), encoded = writeVarint(next.length);
        if (next.changed || !buffer.subarray(at + 1, start).equals(encoded)) {
          parts.push(Buffer.from([id]), encoded);
          for (const part of next.parts) parts.push(part);
          outputLength += 1 + encoded.length + next.length;
          changed = true;
        } else {
          const original = buffer.subarray(at, end);
          parts.push(original); outputLength += original.length;
        }
      } else {
        if (!component && id === 0) {
          const [size, nameStart] = readVarint(body, 0);
          const name = body.subarray(nameStart, nameStart + size).toString("utf8");
          if (name.startsWith(".debug") || (stripNames && name === "name")) { changed = true; at = end; continue; }
        }
        const original = buffer.subarray(at, end);
        parts.push(original); outputLength += original.length;
      }
      at = end;
    }
    return { parts, length: outputLength, changed };
  };
  const result = walk(source);
  return result.changed ? Buffer.concat(result.parts, result.length) : bytes;
}

/** 🔐️ Identifies the linked component and the exact debug-stripped bytes handed to transpilation. */
export function wasmTranspileInputIdentityV1(raw: Uint8Array): { rawBytes: number; rawSha256: string; strippedSha256: string } {
  const stripped = stripWasmDebugSectionsV1(raw);
  const rawSha256 = createHash("sha256").update(raw).digest("hex");
  const strippedSha256 = stripped === raw ? rawSha256 : createHash("sha256").update(stripped).digest("hex");
  return { rawBytes: raw.byteLength, rawSha256, strippedSha256 };
}

/** 🧳️ Holds the unchanged input or a private debug-stripped file through the transpiler callback. */
export async function withDebugStrippedTranspileInputV1<T>(artifact: string, scratchRoot: string, use: (path: string) => Promise<T>): Promise<T> {
  const source = resolve(artifact);
  const before = statSync(source, { bigint: true });
  const checkSource = () => {
    const now = statSync(source, { bigint: true });
    if (now.dev !== before.dev || now.ino !== before.ino || now.size !== before.size || now.mtimeNs !== before.mtimeNs || now.ctimeNs !== before.ctimeNs) {
      throw new Error("Wasm transpile input changed");
    }
  };
  let scratch: string | undefined;
  const stageInput = () => {
    const raw = readFileSync(source);
    const stripped = stripWasmDebugSectionsV1(raw);
    checkSource();
    if (stripped === raw) return source;
    scratch = mkdtempSync(join(resolve(scratchRoot), ".transpile-"));
    const input = join(scratch, "component.wasm");
    writeFileSync(input, stripped, { flag: "wx" });
    return input;
  };
  try {
    const result = await use(stageInput());
    if (!scratch) checkSource();
    return result;
  } finally {
    if (scratch) rmSync(scratch, { recursive: true, force: true });
  }
}
