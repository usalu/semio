import { execFileSync } from "node:child_process";
import { readFileSync, renameSync, statfsSync, statSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { setTimeout as sleep } from "node:timers/promises";
import { fileURLToPath } from "node:url";
import { parseArgs } from "node:util";

const ticket = fileURLToPath(new URL(".", import.meta.url));
const MiB = 1024 ** 2;
const minimumFreeBytes = 6978492403;
const defaultMount = "/Users/ueli/.l/3f08/x/p-16c1dec9/m";
const guestCut = "a048734100d0761677be0cc10bd235056996743a5417eaf48e6c24d27cfb8ed1";
const hostCut = "8db198a1df0c91fcafc2038929e9dabfea094065101eec334686f369d8b0f9c2";
const hostRun = "20261227T142502231Z-90654-bjniwp";
const emitterReceipt = "aaf3dbd0981b52d3c50d215eff5d171ba7327b68820c14d114ba619500bea386";
const watchedLanes = ["qb344e7", "qf3ff80"];
const intervalMs = 10_000;
const stableMs = 120_000;
const maximumGapMs = 25_000;
const runIdPattern = /^\d{8}T\d{9}Z-\d+-[a-z0-9]+$/u;

/** 📏️ Accumulates a continuous run of qualifying samples from the same mounted compiler volume. */
export function advanceStorageWindow(previous, sample, requiredBytes, stableFor, maximumGap) {
  if (sample.freeBytes < requiredBytes) return undefined;
  const continuous = previous?.device === sample.device &&
    sample.at >= previous.lastAt && sample.at - previous.lastAt <= maximumGap;
  const firstAt = continuous ? previous.firstAt : sample.at;
  return { device: sample.device, firstAt, lastAt: sample.at, ready: sample.at - firstAt >= stableFor };
}

const sampleStorage = mount => {
  const identity = statSync(mount, { bigint: true });
  const stat = statfsSync(mount);
  return { at: performance.now(), freeBytes: stat.bavail * stat.bsize, device: identity.dev + "/" + identity.ino };
};

const readRun = id => JSON.parse(readFileSync(join(".cache/f/runs", id, "run.json"), "utf8"));

/** 📡️ Reads official lease state for the two existing compiler owners without changing their runs. */
function readLeases() {
  const report = JSON.parse(execFileSync("repo", ["leases", "status", "--json", "--language=en"], {
    encoding: "utf8", timeout: 10_000, maxBuffer: 2 * MiB,
  }));
  const peers = Object.fromEntries(watchedLanes.map(lane => [
    lane,
    [...new Map(report.holders.filter(row => row.resource.includes("/l/" + lane)).map(row => [
      row.pid,
      { pid: row.pid, parentPid: row.standing?.parentPid, phase: row.standing?.phase },
    ])).values()],
  ]));
  const exactLayout = report.holders.some(row =>
    row.command.includes("components describe layout") && row.command.includes(guestCut.slice(0, 12))
  );
  return { peers, exactLayout };
}

/** 🪪️ Checks that the observed handoff still belongs to the exact prepared host and published guest tool. */
function requireHandoff(previousRun) {
  const host = readRun(hostRun);
  const hostLog = readFileSync(join(".cache/f/runs", hostRun, "output.log"), "utf8");
  if (host.id !== hostRun || host.state !== "running" ||
    !hostLog.split("\n").includes("Prepared retained Layout overlay " + hostCut)) {
    throw Error("The exact prepared Layout host waiter is no longer available");
  }

  const emitter = JSON.parse(readFileSync(
    ".cache/b/p/m/browser/release/tools/descriptor-emitter/darwin/compilation/index.json", "utf8",
  ));
  if (!emitter.origin.workspace.endsWith("/" + guestCut.slice(0, 12)) ||
    emitter.receipt.sha256 !== emitterReceipt) {
    throw Error("The published descriptor emitter changed from the verified guest cut");
  }

  if (previousRun !== undefined) {
    const previous = readRun(previousRun);
    if (previous.id !== previousRun || previous.state === "running") {
      throw Error("The supplied previous native run still owns the replay");
    }
  }
}

/** 📝️ Publishes a single atomic readiness receipt under the current ticket. */
function writeReadiness(receipt) {
  const path = join(ticket, "🗑️generated", "layout-storage-ready-" + process.pid + ".json");
  const temporary = path + ".tmp";
  writeFileSync(temporary, JSON.stringify(receipt, null, 2) + "\n", { flag: "wx" });
  renameSync(temporary, path);
  return path;
}

/** 🚦️ Reports a fresh readiness receipt for the coordinator to start the canonical exact-cut replay. */
async function main() {
  const { values } = parseArgs({
    options: {
      "margin-mib": { type: "string", default: "256" },
      "previous-run": { type: "string" },
      mount: { type: "string", default: defaultMount },
      once: { type: "boolean" },
    },
  });
  const marginMiB = Number(values["margin-mib"]);
  const previousRun = values["previous-run"];
  if (![192, 256].includes(marginMiB) || (previousRun !== undefined && !runIdPattern.test(previousRun))) {
    throw Error("Use a 192 or 256 MiB margin and an exact previous-run ID");
  }

  const requiredBytes = minimumFreeBytes + marginMiB * MiB;
  const mount = values.mount;
  let window;
  let priorPeers;
  let nextStatus = 0;
  let leases;
  while (true) {
    const sample = sampleStorage(mount);
    window = advanceStorageWindow(window, sample, requiredBytes, stableMs, maximumGapMs);
    if (leases === undefined || sample.at >= nextStatus || window?.ready) {
      leases = readLeases();
      nextStatus = sample.at + 30_000;
      const peers = JSON.stringify(leases.peers);
      if (peers !== priorPeers) console.log(JSON.stringify({ kind: "layout-storage-peer-leases", peers: leases.peers }));
      priorPeers = peers;
    }

    const status = {
      mount, guestCut, hostCut, hostRun, previousRun, minimumFreeBytes, marginMiB, requiredBytes,
      freeBytes: sample.freeBytes, device: sample.device,
      continuousMilliseconds: window === undefined ? 0 : Math.round(sample.at - window.firstAt),
      exactLayoutActive: leases.exactLayout, observedAt: new Date().toISOString(),
    };
    console.log(JSON.stringify({ kind: "layout-storage-sample", ...status }));
    if (values.once) return;

    if (window?.ready && !leases.exactLayout) {
      requireHandoff(previousRun);
      const final = sampleStorage(mount);
      if (advanceStorageWindow(window, final, requiredBytes, stableMs, maximumGapMs)?.ready) {
        const receipt = writeReadiness({
          version: 1, kind: "layout-storage-ready", ...status, freeBytes: final.freeBytes,
          observedAt: new Date().toISOString(), peers: leases.peers,
        });
        console.log(JSON.stringify({ kind: "layout-storage-ready", receipt }));
        return;
      }
    }
    await sleep(intervalMs);
  }
}

if (process.argv[1] !== undefined && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  await main();
}
