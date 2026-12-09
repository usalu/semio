import {createHash,timingSafeEqual} from "node:crypto";
import {validateJsonSchemaSubset} from "@semio-tech/schema-validator-ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import {withArtifactDescriptorSlotV1} from "@semio-tech/process/artifacts/publication/sources";
import {withArtifactDescriptorV1,artifactReadFlagsV1} from "@semio-tech/framework-filesystem/observation/descriptor";
import {open,lstat} from "node:fs/promises";
import { refuseCachingV1 } from "../../../../📖️texts/🟦️.ts";

type ReadAt = (offset: number, target: Uint8Array) => Promise<number>;
const policy = schema.definitions.Protocol.const;

async function exact(read: ReadAt, offset: number, length: number, signal: AbortSignal): Promise<Buffer> {
  const data = Buffer.allocUnsafe(length);
  let done = 0;
  while (done < length) {
    signal.throwIfAborted();
    const count = await read(offset + done, data.subarray(done));
    if (!Number.isSafeInteger(count) || count < 0 || count > length - done) throw refuseCachingV1("invalid","artifacts.invalid-checked-file-read");
    if (!count) throw refuseCachingV1("failed","artifacts.checked-file-short-read");
    done += count;
  }
  signal.throwIfAborted();
  return data;
}

async function end(read: ReadAt, offset: number, signal: AbortSignal): Promise<void> {
  signal.throwIfAborted();
  if (await read(offset, Buffer.alloc(1)) !== 0) throw refuseCachingV1("failed","artifacts.checked-file-extra-bytes");
  signal.throwIfAborted();
}

/** 🔐️ Verifies a bounded complete member before exposing independently rechecked chunks. */
export async function prepareCheckedChunksV1(value: unknown, read: ReadAt, signal: AbortSignal): Promise<Readonly<{bytes: number; read(read: ReadAt, signal: AbortSignal): AsyncIterable<Uint8Array>}>> {
  if (validateJsonSchemaSubset(schema, value).length || typeof read !== "function" || !(signal instanceof AbortSignal)) throw refuseCachingV1("invalid","artifacts.closed-checked-file-request-required");
  const input = value as {bytes: number; sha256: string};
  const count = Math.ceil(input.bytes / policy.chunkBytes);
  if (count > policy.maximumChunks) throw refuseCachingV1("invalid","artifacts.checked-file-chunk-capacity-exceeded");
  const digests = Buffer.alloc(count * 32), whole = createHash("sha256");
  for (let index = 0; index < count; index++) {
    const offset = index * policy.chunkBytes;
    const chunk = await exact(read, offset, Math.min(policy.chunkBytes, input.bytes - offset), signal);
    whole.update(chunk);
    createHash("sha256").update(chunk).digest().copy(digests, index * 32);
  }
  await end(read, input.bytes, signal);
  if (whole.digest("hex") !== input.sha256) throw refuseCachingV1("invalid","artifacts.checked-file-digest-mismatch");
  return Object.freeze({bytes: input.bytes, async *read(read: ReadAt, signal: AbortSignal) {
    if (typeof read !== "function" || !(signal instanceof AbortSignal)) throw refuseCachingV1("invalid","artifacts.actual-checked-file-reader-required");
    await end(read, input.bytes, signal);
    for (let index = 0; index < count; index++) {
      const offset = index * policy.chunkBytes;
      const chunk = await exact(read, offset, Math.min(policy.chunkBytes, input.bytes - offset), signal);
      const digest = createHash("sha256").update(chunk).digest();
      if (!timingSafeEqual(digest, digests.subarray(index * 32, index * 32 + 32))) throw refuseCachingV1("failed","artifacts.checked-file-chunk-changed");
      signal.throwIfAborted();
      yield chunk;
    }
    await end(read, input.bytes, signal);
  }});
}

/** 📥️ Reopens one exact regular file and drains checked responses before releasing its owner. */
export async function withCheckedFileV1<T>(path: string, sha256: string, signal: AbortSignal, check: () => void, body: (file: Readonly<{bytes: number; read(signal: AbortSignal, send: (chunk: Uint8Array) => Promise<void>): Promise<void>}>) => Promise<T>): Promise<T> {
  if (typeof path !== "string" || typeof check !== "function" || typeof body !== "function") throw refuseCachingV1("invalid","artifacts.actual-checked-file-scope-required");
  check();
  signal.throwIfAborted();
  const before = await lstat(path, {bigint: true});
  if (!before.isFile() || before.isSymbolicLink() || before.nlink !== 1n || before.size < 0n || before.size > BigInt(policy.maximumBytes)) throw refuseCachingV1("invalid","artifacts.bounded-regular-checked-file-required");
  const keys = ["dev", "ino", "mode", "nlink", "size", "mtimeNs", "ctimeNs"] as const;
  const same = (facts: typeof before) => keys.every(key => before[key] === facts[key]);
  const descriptor = async <R>(operation: (read: ReadAt) => Promise<R>): Promise<R> => withArtifactDescriptorSlotV1(() => withArtifactDescriptorV1(() => open(path, artifactReadFlagsV1()), async file => {
    check();
    if (!same(await file.stat({bigint: true}))) throw refuseCachingV1("failed","artifacts.checked-file-descriptor-changed");
    const read: ReadAt = async (offset, target) => { check(); return (await file.read(target, 0, target.length, offset)).bytesRead; };
    const result = await operation(read);
    check();
    if (!same(await file.stat({bigint: true})) || !same(await lstat(path, {bigint: true}))) throw refuseCachingV1("failed","artifacts.checked-file-identity-changed");
    return result;
  }));
  const checked = await descriptor(read => prepareCheckedChunksV1({version: 1, bytes: Number(before.size), sha256}, read, signal));
  let accepting = true;
  const pending = new Set<Promise<void>>(), failures: unknown[] = [];
  const file = Object.freeze({bytes: checked.bytes, read(child: AbortSignal, send: (chunk: Uint8Array) => Promise<void>): Promise<void> {
    if (!accepting || !(child instanceof AbortSignal) || typeof send !== "function") return Promise.reject(refuseCachingV1("invalid","artifacts.live-checked-file-consumer-required"));
    const current = AbortSignal.any([signal, child]);
    const work = descriptor(async read => { for await (const chunk of checked.read(read, current)) { check(); await send(chunk); } });
    pending.add(work);
    void work.then(() => pending.delete(work), error => { pending.delete(work); failures.push(error); });
    return work;
  }});
  let result: T | undefined, success = false;
  try { result = await body(file); success = true; } catch (error) { failures.push(error); }
  finally { accepting = false; while (pending.size) await Promise.allSettled([...pending]); }
  const errors = [...new Set(failures)];
  if (errors.length > 1) throw new AggregateError(errors, "Checked file consumer and settlement failed");
  if (errors.length) throw errors[0];
  if (!success) throw refuseCachingV1("invalid","artifacts.checked-file-consumer-did-not-settle");
  return result as T;
}
