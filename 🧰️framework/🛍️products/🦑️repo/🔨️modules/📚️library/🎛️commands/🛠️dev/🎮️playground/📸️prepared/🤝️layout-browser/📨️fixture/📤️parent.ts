import {
  readOwnedCommandChannelLineV1, readOwnedCommandChannelTerminalV1, writeOwnedCommandChannelV1, type OwnedCommandChannelV1,
} from "@semio-tech/process/execution";
import type { LayoutReadyBody, PreparedLayoutBrowserV1 } from "../🟦️.ts";
import { encodeSignedLayoutFixtureFrameV1, readSignedLayoutFixtureFrameV1, type SignedLayoutFixtureFrameV1 } from "./🟦️.ts";

async function readFrame<K extends SignedLayoutFixtureFrameV1["kind"]>(
  channel: OwnedCommandChannelV1,
  kind: K,
  expected: Readonly<{ pid: number; nonce?: string; sourceDigest?: string }>,
): Promise<Extract<SignedLayoutFixtureFrameV1, { kind: K }>> {
  for (;;) {
    const line = await readOwnedCommandChannelLineV1(channel);
    if (line === null) throw Error("Signed Layout Hub child exited before " + kind);
    const frame = readSignedLayoutFixtureFrameV1(line, kind, expected);
    if (frame) return frame;
  }
}

/** 🤝️ Takes Hub readiness and returns its verified Layout listener over the same owned pipe. */
export async function exchangeOwnedSignedLayoutFixtureV1(
  channel: OwnedCommandChannelV1,
  cut: Readonly<{ sourceRoot: string; sourceDigest: string }>,
  withListener: Parameters<PreparedLayoutBrowserV1>[1],
): Promise<void> {
  const { sourceRoot, sourceDigest } = cut;
  const pid = channel.pid;
  if (pid === null) throw Error("Live signed Layout Hub child required");
  const { nonce } = await readFrame(channel, "hello", { pid });
  await writeOwnedCommandChannelV1(channel, { version: 1, text: encodeSignedLayoutFixtureFrameV1({ version: 1, kind: "start", pid: process.pid, nonce, sourceDigest, sourceRoot }) });
  const hub = await readFrame(channel, "hub-ready", { pid, nonce, sourceDigest });
  const ended = readOwnedCommandChannelTerminalV1(channel);
  const stopped = new AbortController();
  let listenerSent = false;
  void ended.then(result => {
    if (!listenerSent || result.status !== 0 || result.signal !== null) stopped.abort(Error("Signed Layout Hub child exited before browser acceptance"));
  }, error => stopped.abort(error));
  const accept: LayoutReadyBody = async listener => {
    stopped.signal.throwIfAborted();
    if (listener.sourceDigest !== sourceDigest || listener.hubOrigin !== hub.hubOrigin) throw Error("Signed Layout listener differs from its owned Hub or cut");
    const text = encodeSignedLayoutFixtureFrameV1({
      version: 1, kind: "layout-ready", pid: process.pid, nonce, sourceDigest, hubOrigin: hub.hubOrigin,
      profile: listener.profile, activationSha256: listener.activationSha256, port: listener.port,
    });
    listenerSent = true;
    await writeOwnedCommandChannelV1(channel, { version: 1, text });
    await readFrame(channel, "complete", { pid, nonce, sourceDigest });
    const result = await ended;
    if (result.status !== 0 || result.signal !== null) throw Error("Signed Layout Hub child failed browser acceptance");
  };
  let acceptance: Promise<void> | undefined;
  await withListener(hub.hubOrigin, (listener, control) => {
    if (acceptance) throw Error("One signed Layout listener required");
    acceptance = accept(listener, control);
    void acceptance.catch(() => {});
    return acceptance;
  }, stopped.signal);
  if (!acceptance) throw Error("Signed Layout Hub child did not receive its listener");
  await acceptance;
}
