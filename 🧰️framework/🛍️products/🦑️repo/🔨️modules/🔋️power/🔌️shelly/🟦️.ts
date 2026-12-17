import { createHash, randomBytes, randomInt } from "node:crypto";
import http from "node:http";
import { isIPv4 } from "node:net";

export type Plug = { host: string; id: string; password: string; channel: number; name?: string };

export type Reading = { watts: number; on: boolean; generation: number; safe: boolean };
type ReadMethod = "Shelly.GetDeviceInfo" | "Shelly.GetConfig" | "Shelly.GetStatus" | "Switch.GetConfig" | "Switch.GetStatus" | "Sys.GetConfig" | "Cloud.GetConfig" | "Cloud.GetStatus";
type WriteMethod = "Switch.Set" | "Switch.SetConfig" | "Cloud.SetConfig";
type Method = ReadMethod | WriteMethod;
type Params = { id: number; on?: false; toggle_after?: number } | { id: number; config: typeof restoreConfig } | { config: { enable: false } };
type Reply = { status: number | undefined; challenge: string | undefined; body: string };
const path = "/rpc";
const restoreSeconds = 10;
const restoreConfig = { initial_state: "on", auto_on: true, auto_on_delay: 15, auto_off: false } as const;

function validatePlug(plug: Plug) {
  const [first, second] = plug.host.split(".").map(Number);
  const privateAddress = first === 10 || (first === 172 && second >= 16 && second <= 31) || (first === 192 && second === 168);
  if (!isIPv4(plug.host) || !privateAddress) throw new Error("Shelly address must be a private IPv4 literal");
  if (!/^shelly[a-z0-9]+-[a-f0-9]{12}$/.test(plug.id)) throw new Error("Shelly device ID is invalid");
  if (!Number.isInteger(plug.channel) || plug.channel < 0 || plug.channel > 3) throw new Error("Shelly switch channel is invalid");
}

function exchange(host: string, method: Method, id: number, signal: AbortSignal, params?: Params, authorization?: string): Promise<Reply> {
  const deadline = AbortSignal.any([signal, AbortSignal.timeout(2500)]);
  const body = JSON.stringify({ id, method, params });
  const headers: http.OutgoingHttpHeaders = { "Content-Type": "application/json", "Content-Length": Buffer.byteLength(body) };
  if (authorization) headers.Authorization = authorization;
  return new Promise((resolve, reject) => {
    const request = http.request({ hostname: host, port: 80, path, method: "POST", agent: false, headers, signal: deadline }, (response) => {
      const { statusCode: status } = response;
      const challenge = response.headers["www-authenticate"];
      response.on("error", reject);
      if (status !== 200) {
        resolve({ status, challenge, body: "" });
        response.destroy();
        return;
      }
      const chunks: Buffer[] = [];
      let length = 0;
      response.on("data", (chunk: Buffer) => {
        length += chunk.length;
        if (length > 64 * 1024) {
          response.destroy(new Error("Shelly RPC response exceeded the size limit"));
          return;
        }
        chunks.push(chunk);
      });
      response.on("end", () => resolve({ status, challenge, body: Buffer.concat(chunks).toString("utf8") }));
    });
    request.on("error", reject);
    request.end(body);
  });
}

function record(value: unknown): Record<string, unknown> {
  if (typeof value !== "object" || value === null || Array.isArray(value)) throw new Error("Invalid Shelly RPC result");
  return value as Record<string, unknown>;
}

function result(reply: Reply, plug: Plug, method: Method, id: number) {
  if (reply.status !== 200) throw new Error(`Shelly ${method} failed with HTTP ${reply.status}`);
  let frame: Record<string, unknown>;
  try {
    frame = record(JSON.parse(reply.body));
  } catch {
    throw new Error(`Shelly ${method} returned invalid JSON`);
  }
  if (frame.id !== id || frame.src !== plug.id || "error" in frame) throw new Error(`Shelly ${method} did not return a matching successful RPC frame`);
  return record(frame.result);
}

/** 🔐 Build a digest response to the pinned device's [HTTP challenge](https://shelly-api-docs.shelly.cloud/gen2/General/Authentication/). */
function digest(plug: Plug, reply: Reply) {
  const header = reply.challenge?.match(/^Digest\s+(.+)$/i)?.[1];
  if (reply.status !== 401 || !header) throw new Error("Shelly did not require digest authentication");
  const fields = new Map<string, string>();
  for (const part of header.split(",")) {
    const match = part.trim().match(/^([a-z]+)\s*=\s*(?:"([^"]+)"|([a-z0-9_-]+))$/i);
    const key = match?.[1].toLowerCase();
    if (!match || !key || fields.has(key)) throw new Error("Invalid Shelly digest challenge");
    fields.set(key, match[2] ?? match[3]);
  }
  const realm = fields.get("realm");
  const nonce = fields.get("nonce");
  if (realm !== plug.id || !nonce || !/^[a-z0-9+/=_-]{1,256}$/i.test(nonce) ||
      fields.get("qop") !== "auth" || fields.get("algorithm") !== "SHA-256") {
    throw new Error("Shelly digest challenge did not match the pinned device");
  }
  const sha256 = (value: string) => createHash("sha256").update(value).digest("hex");
  const nonceCount = "00000001";
  const clientNonce = randomBytes(16).toString("hex");
  const response = sha256([sha256(`admin:${realm}:${plug.password}`), nonce, nonceCount, clientNonce, "auth", sha256(`POST:${path}`)].join(":"));
  return `Digest username="admin", realm="${realm}", nonce="${nonce}", uri="${path}", algorithm=SHA-256, qop=auth, nc=${nonceCount}, cnonce="${clientNonce}", response="${response}"`;
}

async function rpc(plug: Plug, method: ReadMethod, signal: AbortSignal, params?: Params, authenticate = false) {
  const id = randomInt(1, 0x7fffffff);
  const authorization = authenticate ? digest(plug, await exchange(plug.host, method, id, signal, params)) : undefined;
  return result(await exchange(plug.host, method, id, signal, params, authorization), plug, method, id);
}

async function write(plug: Plug, method: WriteMethod, probe: ReadMethod, signal: AbortSignal, params: Params, probeParams?: Params, beforeWrite?: () => Promise<void>) {
  const id = randomInt(1, 0x7fffffff);
  const authorization = digest(plug, await exchange(plug.host, probe, id, signal, probeParams));
  signal.throwIfAborted();
  await beforeWrite?.();
  return sendWrite(plug, method, id, signal, params, authorization);
}

async function sendWrite(plug: Plug, method: WriteMethod, id: number, signal: AbortSignal, params: Params, authorization?: string) {
  signal.throwIfAborted();
  try {
    return result(await exchange(plug.host, method, id, signal, params, authorization), plug, method, id);
  } catch (cause) {
    throw new Error(`Shelly ${method} outcome is uncertain`, { cause });
  }
}

async function readIdentity(plug: Plug, signal: AbortSignal) {
  signal.throwIfAborted();
  validatePlug(plug);
  const info = await rpc(plug, "Shelly.GetDeviceInfo", signal);
  if (info.id !== plug.id || (info.gen !== 3 && info.gen !== 4)) throw new Error("Shelly identity or generation did not match");
  if (typeof info.auth_en !== "boolean" || (info.auth_en && info.auth_domain !== plug.id)) throw new Error("Shelly authentication domain did not match");
  if (info.auth_en && !plug.password) throw new Error("Shelly requires a local password");
  return { generation: info.gen, authenticate: info.auth_en };
}

function validateSwitchConfig(plug: Plug, config: Record<string, unknown>) {
  if (config.id !== plug.channel || (plug.name !== undefined && config.name !== plug.name)) throw new Error("Shelly switch identity did not match");
  return config;
}

async function switchConfig(plug: Plug, signal: AbortSignal, authenticate: boolean) {
  const config = await rpc(plug, "Switch.GetConfig", signal, { id: plug.channel }, authenticate);
  return validateSwitchConfig(plug, config);
}

function withoutFaultOrTimer(status: Record<string, unknown>) {
  return !("timer_started_at" in status || "timer_duration" in status || "timer_type" in status) &&
    (!("errors" in status) || (Array.isArray(status.errors) && status.errors.length === 0));
}

function readSwitch(plug: Plug, config: Record<string, unknown>, status: Record<string, unknown>, generation: number, cloudDisabled: boolean): Reading {
  if (status.id !== plug.channel || typeof status.output !== "boolean" ||
      typeof status.apower !== "number" || !Number.isFinite(status.apower) || status.apower < 0) {
    throw new Error("Shelly switch did not return a valid power reading");
  }
  const safe = cloudDisabled && config.initial_state === "on" && config.auto_on === true && config.auto_off === false &&
    typeof config.auto_on_delay === "number" && config.auto_on_delay >= restoreSeconds && config.auto_on_delay <= 60 &&
    withoutFaultOrTimer(status);
  return { watts: status.apower, on: status.output, generation, safe };
}

/** 📟 Read the pinned switch using [Shelly's local switch RPC](https://shelly-api-docs.shelly.cloud/gen2/ComponentsAndServices/Switch/). */
export async function readPlug(plug: Plug, signal: AbortSignal): Promise<Reading> {
  const { generation, authenticate } = await readIdentity(plug, signal);
  const config = await switchConfig(plug, signal, authenticate);
  const cloudDisabled = authenticate && (await rpc(plug, "Cloud.GetConfig", signal, undefined, true)).enable === false &&
    (await rpc(plug, "Cloud.GetStatus", signal, undefined, true)).connected === false;
  const status = await rpc(plug, "Switch.GetStatus", signal, { id: plug.channel }, authenticate);
  return readSwitch(plug, config, status, generation, cloudDisabled);
}

/** 🔎 Read a single [Shelly device snapshot](https://shelly-api-docs.shelly.cloud/gen2/ComponentsAndServices/Shelly/) for the requested outlets: an outlet whose identity or reading does not match is left out (the caller reports it as unavailable), so one renamed outlet never blinds the others; rejects when no requested outlet matches. */
export async function readDevice(plugs: Plug[], signal: AbortSignal): Promise<Map<number, Reading>> {
  const [device] = plugs;
  if (!device || plugs.length > 4) throw new Error("Shelly device snapshots require one to four outlets");
  const channels = new Set<number>();
  for (const plug of plugs) {
    validatePlug(plug);
    if (plug.host !== device.host || plug.id !== device.id || plug.password !== device.password || channels.has(plug.channel)) {
      throw new Error("Shelly device snapshot outlets must be unique and share the same device and credentials");
    }
    channels.add(plug.channel);
  }
  const { generation, authenticate } = await readIdentity(device, signal);
  const config = await rpc(device, "Shelly.GetConfig", signal, undefined, authenticate);
  const status = await rpc(device, "Shelly.GetStatus", signal, undefined, authenticate);
  const cloudDisabled = authenticate && record(config.cloud).enable === false && record(status.cloud).connected === false;
  const readings = new Map<number, Reading>();
  let failure: unknown;
  for (const plug of plugs) {
    const component = `switch:${plug.channel}`;
    try {
      readings.set(plug.channel, readSwitch(plug, validateSwitchConfig(plug, record(config[component])), record(status[component]), generation, cloudDisabled));
    } catch (error) {
      failure = error;
    }
  }
  if (readings.size === 0) throw failure;
  return readings;
}

/** ⏲️ Switch off once with the device's ten-second restore timer. */
export async function cyclePlug(plug: Plug, maxWatts: number, signal: AbortSignal, beforeWrite?: () => Promise<void>): Promise<void> {
  if (!plug.password) throw new Error("Shelly power cycling requires local authentication");
  if (!Number.isFinite(maxWatts) || maxWatts < 0) throw new Error("Shelly power cutoff is invalid");
  const reading = await readPlug(plug, signal);
  if (!reading.safe || !reading.on || reading.watts > maxWatts) throw new Error("Shelly switch state or power does not allow cycling");
  const channel = { id: plug.channel };
  const response = await write(plug, "Switch.Set", "Switch.GetStatus", signal, { ...channel, on: false, toggle_after: restoreSeconds }, channel, beforeWrite);
  if (response.was_on !== true) throw new Error("Shelly Switch.Set did not confirm the prior relay state");
}

async function verifySemioName(plug: Plug, signal: AbortSignal, authenticate: boolean) {
  const system = await rpc(plug, "Sys.GetConfig", signal, undefined, authenticate);
  const { name } = record(system.device);
  if (typeof name !== "string" || !name.startsWith("semio-")) throw new Error("Shelly device name does not identify a Semio device");
}

async function disableCloudConnection(plug: Plug, signal: AbortSignal, authenticate: boolean) {
  await verifySemioName(plug, signal, authenticate);
  if (plug.name !== undefined) await switchConfig(plug, signal, authenticate);
  let cloud = await rpc(plug, "Cloud.GetConfig", signal, undefined, authenticate);
  if (cloud.enable === true) {
    const config = { config: { enable: false as const } };
    if (authenticate) await write(plug, "Cloud.SetConfig", "Cloud.GetConfig", signal, config);
    else await sendWrite(plug, "Cloud.SetConfig", randomInt(1, 0x7fffffff), signal, config);
    cloud = await rpc(plug, "Cloud.GetConfig", signal, undefined, authenticate);
  }
  const status = await rpc(plug, "Cloud.GetStatus", signal, undefined, authenticate);
  if (cloud.enable !== false || status.connected !== false) throw new Error("Could not verify that Shelly Cloud is disabled and disconnected");
}

/** ☁ Disable and verify [Shelly Cloud](https://shelly-api-docs.shelly.cloud/gen2/ComponentsAndServices/Cloud/) on an authenticated Semio device. */
export async function disableCloud(plug: Plug, signal: AbortSignal): Promise<void> {
  const { authenticate } = await readIdentity(plug, signal);
  if (!authenticate) throw new Error("Disabling Shelly Cloud requires local authentication");
  await disableCloudConnection(plug, signal, authenticate);
}

/** 🧰 Disable Shelly Cloud during enrollment using the pinned device and outlet identities. */
export async function disableUnprovisionedCloud(plug: Plug, signal: AbortSignal): Promise<void> {
  if (!plug.name?.trim()) throw new Error("Disabling Shelly Cloud during enrollment requires a pinned outlet name");
  const { authenticate } = await readIdentity(plug, signal);
  if (authenticate) throw new Error("Shelly Cloud enrollment requires an unprovisioned device");
  await disableCloudConnection(plug, signal, authenticate);
}

/** 🛠️ Configure automatic restore for one authenticated, named Semio outlet. */
export async function configureRestore(plug: Plug, signal: AbortSignal): Promise<void> {
  if (!plug.name?.trim()) throw new Error("Configuring Shelly restore requires a pinned outlet name");
  const { authenticate } = await readIdentity(plug, signal);
  if (!authenticate) throw new Error("Configuring Shelly restore requires local authentication");
  await verifySemioName(plug, signal, true);
  const cloud = await rpc(plug, "Cloud.GetConfig", signal, undefined, true);
  const cloudStatus = await rpc(plug, "Cloud.GetStatus", signal, undefined, true);
  if (cloud.enable !== false || cloudStatus.connected !== false) throw new Error("Configuring Shelly restore requires Shelly Cloud to be disabled and disconnected");

  const channel = { id: plug.channel };
  const config = await switchConfig(plug, signal, true);
  const status = await rpc(plug, "Switch.GetStatus", signal, channel, true);
  if (status.id !== plug.channel || status.output !== true || !withoutFaultOrTimer(status)) {
    throw new Error("Configuring Shelly restore requires the selected outlet to be on without faults or active timers");
  }
  const expected = Object.entries(restoreConfig);
  if (expected.every(([key, value]) => config[key] === value)) return;
  const response = await write(plug, "Switch.SetConfig", "Switch.GetConfig", signal, { ...channel, config: restoreConfig }, channel);
  const confirmed = await switchConfig(plug, signal, true);
  if (response.restart_required !== false || !expected.every(([key, value]) => confirmed[key] === value)) {
    throw new Error("Shelly did not verify the restore configuration without requiring a restart");
  }
}
