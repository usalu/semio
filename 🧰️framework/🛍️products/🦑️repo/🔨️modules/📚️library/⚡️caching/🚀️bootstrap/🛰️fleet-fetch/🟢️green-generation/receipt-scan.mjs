import { closeSync, fstatSync, openSync, readSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { Buffer } from "node:buffer";

function scanGreenReceiptBodiesWithIo(io, directory, suffix, maximumReceipts, maximumBytes) {
  const { closeSync, fstatSync, openSync, readSync, readdirSync, join, Buffer } = io;
  let names;
  try {
    names = readdirSync(directory).filter(name => name.endsWith(suffix)).sort().reverse().slice(0, maximumReceipts);
  } catch {
    return [];
  }
  const rows = [];
  for (const name of names) {
    let descriptor;
    try {
      descriptor = openSync(join(directory, name), "r");
      const stat = fstatSync(descriptor);
      if (!stat.isFile() || stat.size > maximumBytes) continue;
      const bytes = Buffer.alloc(maximumBytes + 1);
      let used = 0;
      while (used < bytes.length) {
        const count = readSync(descriptor, bytes, used, bytes.length - used, null);
        if (!count) break;
        used += count;
      }
      if (used <= maximumBytes) rows.push(bytes.toString("utf8", 0, used));
    } catch {
    } finally {
      if (descriptor !== undefined) try { closeSync(descriptor); } catch {}
    }
  }
  return rows;
}

export function scanGreenReceiptBodies(directory, suffix, maximumReceipts, maximumBytes) {
  return scanGreenReceiptBodiesWithIo({ closeSync, fstatSync, openSync, readSync, readdirSync, join, Buffer }, directory, suffix, maximumReceipts, maximumBytes);
}

export const greenReceiptScanWorkerSource = [
  'const { parentPort, workerData } = require("node:worker_threads");',
  'const { join } = require("node:path");',
  'const { Buffer } = require("node:buffer");',
  `const scan = ${scanGreenReceiptBodiesWithIo.toString()};`,
  'const { directory, suffix, maximumReceipts, maximumBytes } = workerData;',
  'parentPort.postMessage(scan({ ...require("node:fs"), join, Buffer }, directory, suffix, maximumReceipts, maximumBytes));',
].join("\n");
