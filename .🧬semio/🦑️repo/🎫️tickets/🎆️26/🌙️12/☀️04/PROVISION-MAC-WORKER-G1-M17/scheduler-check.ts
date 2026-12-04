import { join } from "node:path";

const root = process.cwd();
const fleet = join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-cache/🛰️fleet");
const { remoteCacheFetchV1 } = await import(join(fleet, "🟦️.ts"));
const { fleetSignedFetchV1, loadFleetSignerV1 } = await import(join(fleet, "🪪️identity/🟦️.ts"));
const facts = await Bun.file(join(root, ".cache/f/cache-facts.json")).json();
const endpoint = new URL("/status", facts.selectedExecution);
endpoint.port = "8981";

for (const role of ["worker", "submit"] as const) {
  const roleOf = () => role;
  const clients = {
    discovered: remoteCacheFetchV1(process.env, { root, audience: "execution", roleOf }),
    signed: fleetSignedFetchV1({ root, audience: "execution", roleOf }),
  };
  for (const [mode, request] of Object.entries(clients)) {
    const response = await request(endpoint, { signal: AbortSignal.timeout(7000) });
    const data = response.ok ? await response.json() : undefined;
    const workers = Array.isArray(data?.workers) ? data.workers : [];
    console.log(JSON.stringify({
      role,
      mode,
      signer: loadFleetSignerV1(root, role)?.originId,
      status: response.status,
      serverStarted: data?.startedAt,
      workerCount: workers.length,
      workerPresent: workers.some((worker) => worker.origin === "g1-m17"),
    }));
    if (!response.ok) await response.body?.cancel();
  }
}
