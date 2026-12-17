import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import http from "node:http";
import { test, type TestContext } from "node:test";
import { Ajv } from "ajv";
import fixture from "./🔣️.json" with { type: "json" };
import { configureRestore, cyclePlug, disableCloud, disableUnprovisionedCloud, readDevice, readPlug } from "../🟦️.ts";

type FixtureScenario = (typeof fixture.cases)[number];
type Scenario = { [Key in keyof FixtureScenario]?: FixtureScenario[Key] } & {
  deviceName?: string;
  cloudConnected?: boolean;
  stall?: boolean;
  ignoreRestore?: boolean;
};
const validateParams = new Ajv().compile(fixture.writeParams);

async function simulate(context: TestContext, scenario: Scenario) {
  const { host, id, password } = fixture.device;
  const commands: unknown[] = [];
  const cloudWrites: unknown[] = [];
  const restoreWrites: unknown[] = [];
  const failures: unknown[] = [];
  let cloudEnabled = scenario.cloudEnabled ?? false;
  let switchConfig = { ...fixture.methods["Switch.GetConfig"], ...scenario.config };
  const channel = scenario.channel ?? 0;
  const sha256 = (value: string) => createHash("sha256").update(value).digest("hex");
  const server = http.createServer(async (request, response) => {
    try {
      assert.equal(request.url, "/rpc");
      assert.equal(request.method, "POST");
      const chunks = [];
      for await (const chunk of request) chunks.push(chunk);
      const call = JSON.parse(Buffer.concat(chunks).toString()) as {
        id: number;
        method: keyof typeof fixture.methods;
        params?: { id: number; on?: boolean; toggle_after?: number };
      };
      if (scenario.stall) return;
      if (scenario.redirect) {
        response.writeHead(308, { location: "http://127.0.0.1:1/" }).end();
        return;
      }
      if (call.method !== "Shelly.GetDeviceInfo") {
        const authorization = request.headers.authorization;
        const nonce = "AAAB+/test==";
        const realm = scenario.wrongRealm ? "shellyplugsg3-11bbccddeeff" : id;
        if (!authorization && !scenario.unauthenticated) {
          assert.ok(!call.method.endsWith(".Set") && !call.method.endsWith(".SetConfig"));
          response.writeHead(401, { "www-authenticate": `Digest qop="auth", realm="${realm}", nonce="${nonce}", algorithm=SHA-256` }).end();
          return;
        }
        if (!scenario.unauthenticated) {
          assert.ok(authorization?.startsWith("Digest "));
          const fields = Object.fromEntries([...authorization!.matchAll(/(\w+)=(?:"([^"]*)"|([^, ]+))/g)].map((match) => [match[1], match[2] ?? match[3]]));
          assert.equal(fields.username, "admin");
          assert.equal(fields.realm, id);
          assert.equal(fields.uri, "/rpc");
          assert.equal(fields.nonce, nonce);
          assert.equal(fields.qop, "auth");
          assert.equal(fields.algorithm, "SHA-256");
          const expected = [sha256(`admin:${id}:${password}`), nonce, "00000001", fields.cnonce, "auth", sha256("POST:/rpc")].join(":");
          assert.equal(fields.response, sha256(expected));
          assert.equal(fields.nc, "00000001");
        }
        if (call.method.startsWith("Switch.")) assert.equal(call.params?.id, channel);
      }
      let result: unknown;
      switch (call.method) {
        case "Shelly.GetDeviceInfo":
          result = {
            ...fixture.methods[call.method],
            id: scenario.wrongId ? "shellyplugsg3-11bbccddeeff" : id,
            gen: scenario.generation ?? 3,
            auth_en: !scenario.unauthenticated,
            auth_domain: scenario.unauthenticated ? null : id,
          };
          break;
        case "Shelly.GetConfig":
          result = { ...fixture.methods[call.method], cloud: { enable: cloudEnabled } };
          break;
        case "Shelly.GetStatus":
          result = { ...fixture.methods[call.method], cloud: { connected: scenario.cloudConnected ?? cloudEnabled } };
          break;
        case "Switch.GetConfig":
          result = { ...switchConfig, id: channel, name: scenario.switchName ?? "Computer" };
          break;
        case "Switch.SetConfig":
          assert.deepEqual(call.params, { id: channel, config: fixture.restoreConfig });
          restoreWrites.push(call.params);
          if (!scenario.ignoreRestore) switchConfig = { ...switchConfig, ...fixture.restoreConfig };
          result = fixture.methods[call.method];
          break;
        case "Switch.GetStatus":
          result = {
            ...fixture.methods[call.method],
            ...scenario.status,
            id: channel,
            output: scenario.on ?? true,
            apower: scenario.watts === undefined ? 7.5 : scenario.watts,
          };
          break;
        case "Switch.Set":
          commands.push(call.params);
          assert.ok(validateParams(call.params));
          if (scenario.dropWrite) {
            request.socket.destroy();
            return;
          }
          result = fixture.methods[call.method];
          break;
        case "Sys.GetConfig":
          result = { device: { name: scenario.deviceName ?? fixture.methods[call.method].device.name } };
          break;
        case "Cloud.GetConfig":
          result = { enable: cloudEnabled };
          break;
        case "Cloud.GetStatus":
          result = { connected: scenario.cloudConnected ?? cloudEnabled };
          break;
        case "Cloud.SetConfig":
          assert.deepEqual(call.params, { config: { enable: false } });
          cloudWrites.push(call.params);
          cloudEnabled = false;
          if (scenario.dropWrite) {
            request.socket.destroy();
            return;
          }
          result = fixture.methods[call.method];
      }
      response.setHeader("content-type", "application/json").end(JSON.stringify({ id: call.id, src: id, result }));
    } catch (error) {
      failures.push(error);
      response.writeHead(500).end();
    }
  });
  await new Promise<void>((resolve) => server.listen(0, "127.0.0.1", resolve));
  context.after(() => new Promise<void>((resolve) => server.close(() => resolve())));
  const address = server.address();
  assert.ok(address && typeof address !== "string");
  const request = http.request;
  const calls = context.mock.method(http, "request", (options: http.RequestOptions, listener: (response: http.IncomingMessage) => void) => {
    assert.equal(options.hostname, host);
    assert.equal(options.port, 80);
    return request({ ...options, hostname: "127.0.0.1", port: address.port }, listener);
  });
  return { calls, commands, cloudWrites, restoreWrites, failures };
}

for (const scenario of fixture.restoreCases) {
  test(scenario.name, async (context) => {
    const simulated = await simulate(context, { ...scenario, mutations: 0 });
    const plug = { ...fixture.device, channel: scenario.channel ?? 0, name: scenario.outletName };
    const configure = configureRestore(plug, context.signal);
    if (scenario.success) await configure;
    else await assert.rejects(configure);
    assert.deepEqual(simulated.failures, []);
    assert.equal(simulated.restoreWrites.length, scenario.writes);
    assert.deepEqual(simulated.cloudWrites, []);
    assert.deepEqual(simulated.commands, []);
  });
}

for (const scenario of fixture.cloudCases) {
  test(scenario.name, async (context) => {
    const simulated = await simulate(context, { ...scenario, mutations: 0 });
    const disable = disableCloud(fixture.device, context.signal);
    if (scenario.success) await disable;
    else await assert.rejects(disable);
    assert.deepEqual(simulated.failures, []);
    assert.equal(simulated.cloudWrites.length, scenario.writes);
    assert.equal(simulated.commands.length, 0);
  });
}

for (const scenario of fixture.bootstrapCloudCases) {
  test(scenario.name, async (context) => {
    const simulated = await simulate(context, { ...scenario, mutations: 0 });
    const plug = { ...fixture.device, password: "", name: scenario.outletName };
    const disable = disableUnprovisionedCloud(plug, context.signal);
    if (scenario.success) await disable;
    else if (scenario.dropWrite) await assert.rejects(disable, { message: "Shelly Cloud.SetConfig outcome is uncertain" });
    else await assert.rejects(disable);
    assert.deepEqual(simulated.failures, []);
    assert.equal(simulated.cloudWrites.length, scenario.writes);
    assert.equal(simulated.commands.length, 0);
  });
}

for (const scenario of fixture.cases) {
  test(scenario.name, async (context) => {
    const simulated = await simulate(context, scenario);
    const plug = { ...fixture.device, channel: scenario.channel ?? 0, name: "Computer" };
    const cycle = cyclePlug(plug, 10, context.signal);
    if (scenario.mutations === 1 && !scenario.dropWrite) await cycle;
    else if (scenario.dropWrite) await assert.rejects(cycle, { message: "Shelly Switch.Set outcome is uncertain" });
    else await assert.rejects(cycle);
    assert.deepEqual(simulated.failures, []);
    assert.equal(simulated.commands.length, scenario.mutations);
  });
}

test("unauthenticated device is observable and control stays disabled", async (context) => {
  const simulated = await simulate(context, { name: "unauthenticated", unauthenticated: true, mutations: 0 });
  const plug = { ...fixture.device, password: "" };
  assert.deepEqual(await readPlug(plug, context.signal), { watts: 7.5, on: true, generation: 3, safe: false });
  await assert.rejects(cyclePlug(plug, 10, context.signal));
  assert.equal(simulated.calls.mock.callCount(), 3);
  assert.deepEqual(simulated.failures, []);
});

test("one authenticated snapshot reads selected outlets with individual safety", async (context) => {
  const simulated = await simulate(context, { name: "multi-outlet", generation: 4, mutations: 0 });
  const first = { ...fixture.device, name: "Computer" };
  const second = { ...fixture.device, channel: 2, name: "Monitor" };
  const readings = await readDevice([first, second], context.signal);
  assert.deepEqual(readings, new Map([
    [0, { watts: 7.5, on: true, generation: 4, safe: true }],
    [2, { watts: 22.25, on: true, generation: 4, safe: false }],
  ]));
  assert.equal(simulated.calls.mock.callCount(), 5);
  assert.deepEqual(simulated.failures, []);
});

test("one unauthenticated snapshot reads selected outlets with control disabled", async (context) => {
  const simulated = await simulate(context, { name: "multi-outlet", generation: 4, unauthenticated: true, mutations: 0 });
  const plug = { ...fixture.device, password: "", name: "Computer" };
  const readings = await readDevice([plug], context.signal);
  assert.deepEqual(readings.get(0), { watts: 7.5, on: true, generation: 4, safe: false });
  assert.equal(simulated.calls.mock.callCount(), 3);
  assert.deepEqual(simulated.failures, []);
});

test("an invalid group never reaches HTTP", async (context) => {
  const simulated = await simulate(context, { name: "invalid group", mutations: 0 });
  const plug = fixture.device;
  for (const plugs of [[], [plug, plug], [plug, { ...plug, channel: 1, host: "192.168.10.33" }],
    [plug, { ...plug, channel: 1, id: "shellyplugsg3-11bbccddeeff" }], [plug, { ...plug, channel: 1, password: "another" }]]) {
    await assert.rejects(readDevice(plugs, context.signal));
  }
  assert.equal(simulated.calls.mock.callCount(), 0);
});

test("a renamed outlet is left out of a grouped snapshot without hiding the others", async (context) => {
  const simulated = await simulate(context, { name: "multi-outlet", generation: 4, mutations: 0 });
  const readings = await readDevice([{ ...fixture.device, name: "Computer" }, { ...fixture.device, channel: 2, name: "Renamed" }], context.signal);
  assert.deepEqual([...readings.keys()], [0]);
  assert.deepEqual(readings.get(0), { watts: 7.5, on: true, generation: 4, safe: true });
  assert.deepEqual(simulated.failures, []);
});

test("grouped monitoring rejects a missing outlet or mismatched name", async (context) => {
  const simulated = await simulate(context, { name: "invalid group readings", generation: 4, mutations: 0 });
  await assert.rejects(readDevice([{ ...fixture.device, channel: 1 }], context.signal));
  await assert.rejects(readDevice([{ ...fixture.device, name: "Monitor" }], context.signal));
  assert.deepEqual(simulated.failures, []);
});

test("a connected cloud session inhibits both reading paths", async (context) => {
  const simulated = await simulate(context, { name: "cloud connected", cloudConnected: true, mutations: 0 });
  assert.equal((await readPlug(fixture.device, context.signal)).safe, false);
  assert.equal((await readDevice([fixture.device], context.signal)).get(0)?.safe, false);
  assert.deepEqual(simulated.failures, []);
});

test("non-private and noncanonical addresses never reach HTTP", async (context) => {
  const simulated = await simulate(context, { name: "network validation", mutations: 0 });
  for (const host of ["127.0.0.1", "8.8.8.8", "192.168.10.32:80", "192.168.010.32", "192.168.10.32@8.8.8.8", "shelly.local", "169.254.1.1"]) {
    await assert.rejects(readPlug({ ...fixture.device, host }, context.signal));
  }
  assert.equal(simulated.calls.mock.callCount(), 0);
});

test("an already cancelled operation never reaches HTTP", async (context) => {
  const simulated = await simulate(context, { name: "cancelled", mutations: 0 });
  await assert.rejects(cyclePlug(fixture.device, 10, AbortSignal.abort()));
  assert.equal(simulated.calls.mock.callCount(), 0);
});

test("the final power predicate can veto before the authenticated write", async (context) => {
  const simulated = await simulate(context, { name: "vetoed", mutations: 0 });
  const veto = new Error("Host recovered before cycling");
  await assert.rejects(cyclePlug(fixture.device, 10, context.signal, async () => {
    assert.equal(simulated.calls.mock.callCount(), 10);
    throw veto;
  }), (error) => error === veto);
  assert.deepEqual(simulated.commands, []);
});

test("an unresponsive device is disconnected after the request deadline", { timeout: 5000 }, async (context) => {
  const simulated = await simulate(context, { name: "unresponsive", stall: true, mutations: 0 });
  await assert.rejects(readPlug(fixture.device, context.signal), { code: "ABORT_ERR" });
  assert.equal(simulated.calls.mock.callCount(), 1);
  assert.deepEqual(simulated.commands, []);
});
