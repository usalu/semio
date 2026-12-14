import { randomBytes } from "node:crypto";
import { requireIssuedResourceControlInvocationV1, withRequestedIssuedResourceControlV1, type ScriptInvocation } from "@semio-tech/process/routing";
import { writeOwnedCommandOutputV1 } from "@semio-tech/process/owned-execution";
import type { ResourceLeaseControl } from "@semio-tech/process/leases";
import { readPreparedLayoutHubOriginV1 } from "../../../../📸️cut/📨️layout-ready/🟦️.ts";
import { encodeSignedLayoutFixtureFrameV1, readSignedLayoutFixtureFrameV1, type SignedLayoutFixtureFrameV1 } from "./🟦️.ts";
import schema from "./🔣️.json" with { type: "json" };

type FixtureChild = Readonly<{
  control: ResourceLeaseControl;
  sourceDigest: string;
  sourceRoot: string;
  publishHub: (origin: string) => Promise<void>;
  readLayout: () => Promise<Extract<SignedLayoutFixtureFrameV1, { kind: "layout-ready" }>>;
}>;

/** 📥️ Holds the parent pipe while the owned Hub author and browser run. */
export async function withOwnedSignedLayoutFixtureChildV1<T>(
  invocation: ScriptInvocation,
  control: ResourceLeaseControl,
  run: (child: FixtureChild) => Promise<T>,
): Promise<T> {
  requireIssuedResourceControlInvocationV1(control, invocation);
  const closed = new AbortController();
  const lose = () => closed.abort(Error("Signed Layout fixture parent pipe closed"));
  const unexpected = () => closed.abort(Error("Unexpected signed Layout fixture parent frame"));
  process.stdin.once("end", lose);
  process.stdin.once("close", lose);
  const next = (signal: AbortSignal) => new Promise<string>((resolve, reject) => {
    let line = Buffer.alloc(0);
    const clean = () => {
      process.stdin.off("data", data);
      process.stdin.off("end", end);
      process.stdin.off("error", fail);
      signal.removeEventListener("abort", cancel);
      process.stdin.pause();
    };
    const fail = (error: unknown) => { clean(); reject(error); };
    const end = () => fail(Error("Signed Layout fixture parent pipe closed"));
    const cancel = () => fail(signal.reason);
    const data = (chunk: Buffer) => {
      if (chunk.length > schema.definitions.Protocol.const.maximumBytes - line.length) return fail(Error("Bounded signed Layout fixture parent frame required"));
      line = Buffer.concat([line, chunk]);
      const newline = line.indexOf(10);
      if (newline === -1) return;
      if (newline !== line.length - 1) return fail(Error("One signed Layout fixture frame required"));
      try {
        const value = new TextDecoder("utf-8", { fatal: true }).decode(line.subarray(0, newline));
        clean();
        resolve(value);
      } catch (error) {
        fail(error);
      }
    };
    process.stdin.on("data", data);
    process.stdin.once("end", end);
    process.stdin.once("error", fail);
    signal.addEventListener("abort", cancel, { once: true });
    if (signal.aborted) cancel();
    else process.stdin.resume();
  });
  try {
    return await withRequestedIssuedResourceControlV1(control, 0, async phase => {
      const pid = process.pid, parent = process.ppid, nonce = randomBytes(32).toString("hex");
      const send = (frame: SignedLayoutFixtureFrameV1) => writeOwnedCommandOutputV1(process.stdout, encodeSignedLayoutFixtureFrameV1(frame), phase);
      await send({ version: 1, kind: "hello", pid, nonce });
      const start = readSignedLayoutFixtureFrameV1(await next(phase.signal), "start", { pid: parent, nonce });
      if (!start) throw Error("Signed Layout fixture parent start required");
      const { sourceRoot, sourceDigest } = start;
      let hubOrigin: string | undefined;
      const layout: { state: "waiting" | "requested" | "verified" } = { state: "waiting" };
      const result = await run({
        control: phase,
        sourceDigest,
        sourceRoot,
        async publishHub(origin) {
          phase.signal.throwIfAborted();
          if (hubOrigin !== undefined) throw Error("One owned Hub origin required");
          hubOrigin = readPreparedLayoutHubOriginV1(origin);
          await send({ version: 1, kind: "hub-ready", pid, nonce, sourceDigest, hubOrigin });
        },
        async readLayout() {
          phase.signal.throwIfAborted();
          if (!hubOrigin || layout.state !== "waiting") throw Error("One Layout listener after Hub readiness required");
          layout.state = "requested";
          const ready = readSignedLayoutFixtureFrameV1(await next(phase.signal), "layout-ready", { pid: parent, nonce, sourceDigest });
          if (!ready || ready.hubOrigin !== hubOrigin) throw Error("Signed Layout listener for the owned Hub required");
          layout.state = "verified";
          process.stdin.on("data", unexpected);
          process.stdin.resume();
          return ready;
        },
      });
      phase.signal.throwIfAborted();
      if (layout.state !== "verified") throw Error("Verified signed Layout listener required before completion");
      await send({ version: 1, kind: "complete", pid, nonce, sourceDigest });
      return result;
    }, closed.signal);
  } finally {
    process.stdin.off("end", lose);
    process.stdin.off("close", lose);
    process.stdin.off("data", unexpected);
    process.stdin.pause();
  }
}
