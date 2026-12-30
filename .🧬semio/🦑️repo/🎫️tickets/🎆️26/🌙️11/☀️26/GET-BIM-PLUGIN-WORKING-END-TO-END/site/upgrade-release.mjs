import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { readPinnedReleaseV1 } from "./release.mjs";

/** 🧾 Reads the candidate release through the receipt-verified compact host or its physical path. */
export async function readUpgradeReleaseV1({ candidate, origin, pin, request = fetch }) {
  if (!pin) return JSON.parse(await readFile(join(candidate, "release.json"), "utf8"));
  if (!/^[a-f0-9]{64}$/u.test(pin)) throw Error("Expected candidate receipt SHA-256");
  const response = await request(new URL("/release.json", origin), { cache: "no-store", redirect: "error", headers: { "accept-encoding": "identity" }, signal: AbortSignal.timeout(10000) });
  if (response.status !== 200 || !response.body) throw Error("Pinned candidate release unavailable");
  const match = /^"([a-f0-9]{64})"$/u.exec(response.headers.get("etag") ?? "");
  if (!match) throw Error("Pinned candidate release lacks its content digest");
  const chunks = []; let size = 0;
  for await (const chunk of response.body) { size += chunk.length; if (size > 8 * 1024 * 1024) throw Error("Candidate release exceeds limit"); chunks.push(chunk); }
  const bytes = Buffer.concat(chunks);
  if (createHash("sha256").update(bytes).digest("hex") !== match[1]) throw Error("Candidate release content changed");
  return readPinnedReleaseV1(bytes, match[1]);
}

/** 🌳 Requires a same-origin loaded file in a candidate tree absent from the pinned old cohort. */
export function candidateResourceLoadedV1(origin, candidateTrees, oldTrees, loaded) {
  const root = value => {
    if (typeof value !== "string") throw Error("Invalid release tree");
    const name = value.replace(/^\//u, "").replace(/\/$/u, "");
    if (!name || name === "." || name === ".." || /[\/\\:\u0000-\u001f]/u.test(name)) throw Error("Invalid release tree");
    return name.normalize("NFC").toLowerCase();
  };
  if (!Array.isArray(candidateTrees) || !Array.isArray(oldTrees) || !Array.isArray(loaded)) throw Error("Invalid release identity inputs");
  const old = new Set(oldTrees.map(root)), unique = new Set(candidateTrees.map(root).filter(name => !old.has(name)));
  const expectedOrigin = new URL(origin).origin;
  return loaded.some(value => {
    try {
      const url = new URL(value), parts = decodeURIComponent(url.pathname).split("/");
      return url.origin === expectedOrigin && parts.length > 2 && parts[0] === "" && parts.slice(1).every(part => part && part !== "." && part !== ".." && !/[\\\u0000-\u001f]/u.test(part)) && unique.has(root(parts[1]));
    } catch { return false; }
  });
}
