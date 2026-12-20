import { createFleetRegistryV1, signFleetDocumentV1, verifyFleetDocumentV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/🛰️fleet/🪪️identity/🟦️.ts";

const label = "worker-recovery-check";
const text = "Local g1-m06 test; no artifact supplied and no record published.";
const signed = signFleetDocumentV1(process.cwd(), "cache-write", label, text);
if (signed?.origin !== "g1-m06") throw new Error("The requested worker's cache-write signer is unavailable");
const registry = createFleetRegistryV1({ storeRoot: "/Volumes/semio-store", group: "g1", timeoutMilliseconds: 6000 });
const verified = await verifyFleetDocumentV1(registry, signed.origin, "cache-write", label, text, signed.signature);
console.log(JSON.stringify({ origin: signed.origin, registeredRoleValid: verified }));
if (!verified) process.exitCode = 1;
