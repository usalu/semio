import { execFile, spawn } from "node:child_process";
import { mkdtemp } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { setTimeout as pause } from "node:timers/promises";
import { fileURLToPath } from "node:url";
import { promisify } from "node:util";

const ticket = dirname(fileURLToPath(import.meta.url));
const receipt = join(ticket, "verify-gis-mcp-after-publication.mjs");
const probe = join(ticket, "verify-native-gis-mcp-catalog.mjs");
const catalog = resolve("✏️s/🧑‍💻dev/🧩️catalog/🤖️generated");
const execute = promisify(execFile);
const bounded = { timeout: 8000, maxBuffer: 8 * 1024 * 1024 };
const env = { ...process.env, SEMIO_LANGUAGE: "en", SEMIO_OFFLOAD: "never", SEMIO_SERVICE_LAUNCHD: "off" };

async function quietReserve(signal) {
  const { stdout } = await execute("/bin/ps", ["-axo", "command="], { ...bounded, signal });
  return !stdout.split("\n").some(line =>
    /\bmcp staging\b|\bcargo build\b.*(?:semio-os-mcp|🌉️mcp)|verify-native-gis-mcp-catalog\.mjs.*--wait-fresh/.test(line),
  );
}

async function currentPublication(signal) {
  try {
    const { stdout } = await execute("repo", ["tools", "exec", "--light", "node", "--", receipt, "--read-receipt"], { ...bounded, env, signal });
    return stdout.split("\n").some(line => {
      try { return JSON.parse(line).kind === "current-mcp-publication"; } catch { return false; }
    });
  } catch {
    return false;
  }
}

async function namespaceWorks(signal) {
  try {
    await execute("repo", ["tools", "exec", "--light", "bun", "--", "--version"], { ...bounded, env, signal });
    return true;
  } catch {
    return false;
  }
}

async function warm(signal, emit) {
  const folder = await mkdtemp(join(ticket, "🗑️generated", "native-gis-warm-"));
  if (signal.aborted) return 1;
  emit({ event: "native-mcp-managed-warm-started" });
  const child = spawn("repo", ["tools", "exec", "--light", "node", "--", probe, folder, catalog, "--wait-fresh"],
    { env, stdio: "inherit", signal });
  const code = await new Promise((resolve, reject) => {
    child.once("error", reject);
    child.once("close", exit => resolve(exit ?? 1));
  });
  emit({ event: "native-mcp-managed-warm-settled", code });
  return code;
}

export async function runRecovery({ currentPublication, namespaceWorks, quietReserve, warm, pause, signal, deadline, now = Date.now, emit }) {
  const operation = new AbortController();
  const stopped = Symbol("stopped");
  const stop = () => operation.abort();
  signal.addEventListener("abort", stop, { once: true });
  const finish = outcome => {
    emit({ event: `native-mcp-recovery-${outcome === "ready" ? "publication-ready" : outcome}` });
    return outcome;
  };
  const observe = async fn => {
    if (signal.aborted || now() >= deadline) return stopped;
    let timer;
    let onAbort;
    const interrupted = new Promise(resolve => {
      onAbort = () => resolve(stopped);
      operation.signal.addEventListener("abort", onAbort, { once: true });
      timer = setTimeout(() => { operation.abort(); resolve(stopped); }, Math.max(0, deadline - now()));
    });
    try {
      return await Promise.race([Promise.resolve().then(() => fn(operation.signal)), interrupted]);
    } finally {
      clearTimeout(timer);
      operation.signal.removeEventListener("abort", onAbort);
    }
  };
  try {
    while (!signal.aborted && now() < deadline) {
      const current = await observe(currentPublication);
      if (current === stopped) break;
      if (signal.aborted || now() >= deadline) break;
      if (current) return finish("ready");
      const available = await observe(namespaceWorks);
      if (available === stopped) break;
      if (available) {
        const quiet = await observe(quietReserve);
        if (quiet === stopped) break;
        if (quiet) {
          const code = await observe(s => warm(s, emit));
          if (code === stopped) break;
          const fresh = await observe(currentPublication);
          if (fresh === stopped) break;
          if (!signal.aborted && now() < deadline && fresh) return finish("ready");
        }
      }
      if (await observe(pause) === stopped) break;
    }
    return finish(signal.aborted ? "cancelled" : "timeout");
  } catch (error) {
    if (signal.aborted || operation.signal.aborted || now() >= deadline) return finish(signal.aborted ? "cancelled" : "timeout");
    throw error;
  } finally {
    operation.abort();
    signal.removeEventListener("abort", stop);
  }
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const stop = new AbortController();
  let cancellationCode = 130;
  const interrupt = () => { cancellationCode = 130; stop.abort(); };
  const terminate = () => { cancellationCode = 143; stop.abort(); };
  process.once("SIGTERM", terminate);
  process.once("SIGINT", interrupt);
  try {
    const outcome = await runRecovery({
      currentPublication, namespaceWorks, quietReserve, warm,
      pause: signal => pause(45000, undefined, { signal }),
      signal: stop.signal, deadline: Date.now() + 2 * 60 * 60_000,
      emit: event => console.log(JSON.stringify(event)),
    });
    process.exitCode = outcome === "ready" ? 0 : outcome === "timeout" ? 124 : cancellationCode;
  } finally {
    process.removeListener("SIGTERM", terminate);
    process.removeListener("SIGINT", interrupt);
  }
}
