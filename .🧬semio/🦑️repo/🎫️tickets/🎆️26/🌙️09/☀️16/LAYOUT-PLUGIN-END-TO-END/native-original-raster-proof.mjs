import { createReadStream, readFileSync } from "node:fs";
import { createInterface } from "node:readline";
import { pathToFileURL } from "node:url";
import { blake3 } from "@noble/hashes/blake3.js";
import { summarizeNativeFrameTrace } from "./native-frame-trace.mjs";
import { createRasterResidencySummary } from "./native-raster-residency.mjs";

const utf8 = new TextEncoder();
const digest = (bytes) => Buffer.from(blake3(bytes)).toString("hex");

function framed(parts) {
  const hasher = blake3.create();
  const length = new DataView(new ArrayBuffer(8));
  for (const part of parts) {
    const bytes = utf8.encode(part);
    length.setBigUint64(0, BigInt(bytes.length), true);
    hasher.update(new Uint8Array(length.buffer));
    hasher.update(bytes);
  }
  return Buffer.from(hasher.digest()).toString("hex");
}

export function canvasRasterEvidence({ surface, link, source }, tileIndices) {
  if (typeof surface !== "string" || !surface.length || typeof link !== "string" || !link.length || !/^blake3:[0-9a-f]{64}$/u.test(source)) throw Error("Exact Canvas original selector required");
  if (tileIndices.some((index) => !Number.isSafeInteger(index) || index < 0)) throw Error("Invalid tile index");
  const owner = framed([surface, link, source]);
  return {
    selector: framed(["canvas-original-selector/v1", surface, link, source]),
    single: digest(utf8.encode(`canvas-image:${surface}:document-original:${link}:${source}`)),
    tiles: tileIndices.map((index) => digest(utf8.encode(`canvas-original-tile:${owner}:${index}`))),
  };
}

export function matchingRasterFrames(frames, observations, keys) {
  const byOperation = new Map(observations.map((observation) => [[observation.scene, observation.preview, observation.operation].join("/"), observation]));
  const wanted = new Set(keys);
  const matched = [];
  for (const frame of frames) {
    const observed = byOperation.get([frame.scene, frame.preview, frame.rasterOperation].join("/"));
    if (!observed) continue;
    const retained = observed.retained.filter((key) => wanted.has(key));
    const retired = observed.retired.filter((key) => wanted.has(key));
    if (retained.length || retired.length) matched.push({ ...frame, retained, retired });
  }
  return matched;
}

if (process.argv[1] && pathToFileURL(process.argv[1]).href === import.meta.url) {
  if (process.argv.length !== 4) throw Error("Usage: native-original-raster-proof.mjs <captured diagnostic log> <exact selector JSON>");
  const selector = JSON.parse(readFileSync(process.argv[3], "utf8"));
  const keys = canvasRasterEvidence(selector, selector.tileIndices ?? []);
  const residency = createRasterResidencySummary();
  const frameLines = [];
  for await (const line of createInterface({ input: createReadStream(process.argv[2]), crlfDelay: Infinity })) {
    residency.accept(line);
    if (line.includes("[TRACE] renderer frame-link ")) frameLines.push(line);
  }
  const matches = matchingRasterFrames(summarizeNativeFrameTrace(frameLines).committed, residency.summary(), [keys.single, ...keys.tiles]);
  console.log(JSON.stringify({ selector: keys.selector, matches }, null, 2));
  if (!matches.length) process.exitCode = 1;
}
