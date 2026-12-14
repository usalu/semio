import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import fixture from "./🔣️.json" with { type: "json" };
import { createIssuedResourceControlV1, createScriptProcessEnvelope, scriptInvocationEnvironment, withScriptProcessEnvelope } from "@semio-tech/process/routing";
import { readOwnedCommandChannelLineV1, withOwnedCommandChannelV1, writeOwnedCommandChannelV1 } from "@semio-tech/process/execution";
import { encodeSignedLayoutFixtureFrameV1, readSignedLayoutFixtureFrameV1 } from "../🟦️.ts";
import { exchangeOwnedSignedLayoutFixtureV1 } from "../📤️parent.ts";

test.each(fixture.pipeCases)("the signed fixture requires an owned completion frame (%j)", async ({ completed, absorbsListenerError, accepted }) => {
  const hubOrigin = "http://127.0.0.1:6217";
  const sourceDigest = "a".repeat(64), activationSha256 = "b".repeat(64);
  const fixture = new URL("../📥️child.ts", import.meta.url).href;
  const routing = import.meta.resolve("@semio-tech/process/routing");
  const script = [
    "import { createIssuedResourceControlV1, receiveScriptProcessInvocation } from " + JSON.stringify(routing) + ";",
    "import { withOwnedSignedLayoutFixtureChildV1 } from " + JSON.stringify(fixture) + ";",
    "await receiveScriptProcessInvocation(process.env, invocation => withOwnedSignedLayoutFixtureChildV1(invocation, createIssuedResourceControlV1(invocation, 'test:signed-layout-pipe-child', 0), async child => {",
    "  await child.publishHub(" + JSON.stringify(hubOrigin) + ");",
    "  const ready = await child.readLayout();",
    "  if (ready.port !== 6182 || ready.sourceDigest !== " + JSON.stringify(sourceDigest) + " || ready.activationSha256 !== " + JSON.stringify(activationSha256) + ") throw Error('Layout fixture receipt differs');",
    completed ? "" : "  process.exit(0);",
    "}));",
  ].join("\n");
  const envelope = createScriptProcessEnvelope({ version: 1, owner: "test:signed-layout-pipe", maximumElapsedMilliseconds: 5000 }, {}, Date.now());
  const run = () => withScriptProcessEnvelope(envelope, async invocation => {
    const control = createIssuedResourceControlV1(invocation, "test:signed-layout-pipe-parent", 0);
    const exchange = await withOwnedCommandChannelV1(process.execPath, ["-e", script], process.cwd(), {
      control, env: scriptInvocationEnvironment(invocation, process.env), output: { maximumBytes: 16384, maximumLines: 64 },
    }, async channel => {
      await exchangeOwnedSignedLayoutFixtureV1(channel, { sourceRoot: process.cwd(), sourceDigest }, async (origin, consume, signal) => {
        expect(origin).toBe(hubOrigin);
        expect(signal?.aborted).toBe(false);
        const ready = consume({
          pid: process.pid, sourceDigest, profile: "release", port: 6182, activationSha256, origin: "http://127.0.0.1:6182", hubOrigin: origin,
        }, control);
        if (absorbsListenerError) await ready.catch(() => {});
        else await ready;
      });
    });
    expect(exchange.capture.status).toBe(0);
  });
  const oracle = new Database(":memory:");
  try {
    expect(oracle.query("SELECT CASE WHEN ?1 = 1 THEN 1 ELSE 0 END AS accepted").get(Number(completed))).toEqual({ accepted: Number(accepted) });
  } finally {
    oracle.close();
  }
  if (accepted) await run();
  else await expect(run()).rejects.toThrow("exited before complete");
});

test.each(fixture.childPipeCases)("the child only completes after verifying the listener (%j)", async ({ matchesCut, completed }) => {
  const hubOrigin = "http://127.0.0.1:6217";
  const sourceDigest = "a".repeat(64);
  const entry = new URL("../📥️child.ts", import.meta.url).href;
  const routing = import.meta.resolve("@semio-tech/process/routing");
  const script = [
    "import { createIssuedResourceControlV1, receiveScriptProcessInvocation } from " + JSON.stringify(routing) + ";",
    "import { withOwnedSignedLayoutFixtureChildV1 } from " + JSON.stringify(entry) + ";",
    "await receiveScriptProcessInvocation(process.env, invocation => withOwnedSignedLayoutFixtureChildV1(invocation, createIssuedResourceControlV1(invocation, 'test:signed-layout-check-listener', 0), async child => {",
    "  await child.publishHub(" + JSON.stringify(hubOrigin) + ");",
    "  await child.readLayout().catch(() => {});",
    "}));",
  ].join("\n");
  const envelope = createScriptProcessEnvelope({ version: 1, owner: "test:signed-layout-check-listener", maximumElapsedMilliseconds: 5000 }, {}, Date.now());
  await withScriptProcessEnvelope(envelope, async invocation => {
    const control = createIssuedResourceControlV1(invocation, "test:signed-layout-check-listener", 0);
    const exchange = await withOwnedCommandChannelV1(process.execPath, ["-e", script], process.cwd(), {
      control, env: scriptInvocationEnvironment(invocation, process.env), output: { maximumBytes: 16384, maximumLines: 64 },
    }, async channel => {
      const pid = channel.pid!;
      const { nonce } = readSignedLayoutFixtureFrameV1((await readOwnedCommandChannelLineV1(channel))!, "hello", { pid })!;
      const parent = { version: 1, pid: process.pid, nonce, sourceDigest } as const;
      await writeOwnedCommandChannelV1(channel, { version: 1, text: encodeSignedLayoutFixtureFrameV1({ ...parent, kind: "start", sourceRoot: process.cwd() }) });
      const hub = readSignedLayoutFixtureFrameV1((await readOwnedCommandChannelLineV1(channel))!, "hub-ready", { pid, nonce, sourceDigest });
      expect(hub?.hubOrigin).toBe(hubOrigin);
      await writeOwnedCommandChannelV1(channel, { version: 1, text: encodeSignedLayoutFixtureFrameV1({
        ...parent, kind: "layout-ready", sourceDigest: matchesCut ? sourceDigest : "c".repeat(64),
        profile: "release", port: 6182, activationSha256: "b".repeat(64), hubOrigin,
      }) });
      const line = await readOwnedCommandChannelLineV1(channel);
      return line !== null && readSignedLayoutFixtureFrameV1(line, "complete", { pid, nonce, sourceDigest }) !== undefined;
    });
    expect(exchange.value).toBe(completed);
    expect(exchange.capture.status === 0).toBe(completed);
  });
});
