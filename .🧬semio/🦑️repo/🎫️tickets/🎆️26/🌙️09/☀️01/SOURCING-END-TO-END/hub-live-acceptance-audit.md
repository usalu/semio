# Hub Live Acceptance Audit

## Preconditions and authenticated users

Wait for the existing Hub owner to finish its own startup. Do not print the owner log, ready marker, passwords or capability. With the ticket path assigned to `T`, provision the two test users through the actual owner log:

```sh
repo tools exec --light bun -- "$T/presence-live-users.ts" "$T/🗑️generated/presence-live-hub.log"
```

The helper resolves the absolute data root from the log; `S_PRESENCE_HUB_DATA` and `S_OS_HUB_BIN` override its data root and managed release executable. The prestarted path does not provision users. Verify 8789 is the expected existing Hub and ports 8791 and 6084 are free. Check `GET http://127.0.0.1:8789/healthz` and `/readyz` both return 200 without printing response bodies. This only proves service readiness.

## Retained publication and live index

Set `S_PRESENCE_HUB_DATA` to the absolute actual owner data root without printing it. Run the existing production provenance reader with bounded observation; this validates current pointer and generation identity, immutable producer record, pointer/bundle/producer hashes, component and descriptor bytes, browser actor claims and completed Cargo publication references. It prints only package IDs:

```sh
repo tools exec --light bun -- -e '
import {resolve} from "node:path";
const mod = await import(resolve("🌎️hub/🏗️bootstrap/🧾️provenance/🟦️.ts"));
const start = Date.now();
const ctl = {maxBytes: 128*1024*1024, maxWork: 65536, chunkBytes: 1024*1024, cancelled: () => false, remainingMs: () => 120000-(Date.now()-start), onProgress: () => {}};
const result = await mod.readTrustedCatalogPublicationProvenanceV1(process.env.S_PRESENCE_HUB_DATA, ctl);
const ids = result.generation.packages.map(p => p.pluginId);
for (const id of ["stdio","stdio-text","gis","sourcing","space"]) if (!ids.includes(id)) throw Error("missing "+id);
console.log("verified producer package ids:", ids.join(","));
'
```

The selected bundle at `trusted-catalog/generations/<current.generationId>/trusted-catalog.json` has `schemaVersion, profiles, packages`. Match its selected profile `id` and `generationId` to the current pointer and ensure `selectedClosure[].pluginId` covers the five IDs, and each package identity agrees with the producer; assert current `bundleSha256` against raw bundle bytes. Compare the live index generation with the pointer. The public endpoint `GET /trusted-catalog/plugin-modules` returns JSON with `generationId` and `modules`; a 200 requires Hub's verified catalog. For each of the five modules GET `/trusted-catalog/plugin-modules/<bundleSha256>`, check exact byte length against `bundleByteLength` and SHA-256 against `bundleSha256`, then validate manifest and file claims with the existing schema decoder. Sourcing's registry extensions are `sourcing-module-beams`, `sourcing-module-slabs`, and `sourcing-module-windows`; check their presence and bytes in the decoded sourcing manifest rather than assuming index package presence proves them. The ticket's `catalog-preflight-check.ts current` checks only selection and descriptors; it is not the live publication proof.

The live catalog endpoint is public; authenticating the two browser users concerns their sessions and access to shared documents. The loader checks lengths, SHA-256/BLAKE3, descriptors and retained assets. No cryptographic catalog-signature verification was identified in the inspected loader; do not claim a signature was verified merely from a verified catalog or provenance hashes.

## Bilingual live journey

Once provisioning and catalog checks pass, run the existing wrapper with a bounded outer supervisor:

```sh
S_PRESENCE_PRESTARTED=1 repo tools exec --light python -- -c 'import subprocess,sys; sys.exit(subprocess.call(["sh",sys.argv[1],"en","de"], timeout=3600))' "$T/presence-live.sh"
```

It creates and cleans up only its own relay and sourcing host, then runs the Hub-only collaboration journey in both languages and returns failure if either fails. Inspect the two journey verdict artifacts, not just wrapper exit. Each journey signs in distinct fixture users, shares a space and sourcing document, checks mutual roster and interaction marks, edits in both directions, interrupts the relay for five seconds and checks convergence, closes both original sessions, and reopens from a fresh session. The last assertion compares exact row IDs and counts. This does not establish a Hub cold restart or every row field. No browser, build, restart, network request or product edit was performed during this audit.

