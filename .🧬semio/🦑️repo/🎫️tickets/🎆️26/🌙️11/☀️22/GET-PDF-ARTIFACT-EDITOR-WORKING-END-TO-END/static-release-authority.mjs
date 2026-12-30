import { createHash } from "node:crypto";
import { readFile } from "node:fs/promises";
import { basename } from "node:path";
import { readStaticCoreProof } from "./static-core-proof.mjs";
import { verifySiteSeal } from "./static-site-seal.mjs";

/** 🔏️ Proves that a sealed site, core proof and successful compiler capture identify the same candidate. */
export async function readStaticRelease({ site, capture, proof, seal }) {
  const [captureBytes, proofBytes, sealBytes] = await Promise.all([capture, proof, seal].map(file => readFile(file)));
  const compiled = JSON.parse(captureBytes);
  if (compiled?.schema !== "semio.cargo.capture/v1" || compiled.exit?.status !== 0) {
    throw new Error("The browser run requires a successful Cargo capture");
  }
  const captureSha256 = createHash("sha256").update(captureBytes).digest("hex");
  const core = JSON.parse(proofBytes);
  const { component, directory, sizes, hashes } = readStaticCoreProof(core);
  if (core.captureSha256 !== captureSha256) throw new Error("The browser core proof belongs to a different Cargo capture");
  const inventory = JSON.parse(sealBytes);
  if (inventory?.site !== basename(site)) throw new Error("The browser run seal belongs to a different static site");
  const required = new Map([...sizes].map(([name, bytes]) => [directory.slice(1) + "/" + name, { bytes, sha256:hashes[name] }]));
  const verified = await verifySiteSeal(site, captureSha256, inventory, required);
  return { ...verified, component };
}
