# Mounted thumbnail selection diagnostic

Prepared only; no browser, component build or deployment ran. The expected failing baseline is the current 512-byte selected-actions payload at page 156, and potentially a positional selection still pointing at the old page after reorder. These are hypotheses from source, not a browser verdict.

thumbnail-mass-oracle.py generates 156 neutral pages named NEUTRAL-PAGE-001 through -156. MuPDF and pypdf independently agreed on all source page identities and geometry and on a pypdf-produced reference with the first two pages swapped. Both readers also refused each intentionally wrong stage. These are neutral preflight files under 🗑️generated/thumbnail-mass-oracle-preflight; they do not prove application Save.

thumbnail-mass-journey.ts creates an isolated browser context and sends real keyboard Enter/Arrow navigation to the mounted thumbnail tree. It starts with page one, expands the multi-select section, individually selects pages through 155 and checks the visible batch action, then attempts page 156 and checks again. It records the last confirmed row, phase, bounded active DOM, faults and a failure screenshot. The desired behavior verdict remains false on a failure; the expected baseline is evidence, not an automatic pass. It does not call private app APIs or inject document state.

The separate reorder run selects page one, uses its visible Move page 1 later control, saves through the normal File action, and checks all saved page identities with both readers. It then observes whether the visible row actions follow the moved identity, safely clear selection, or remain on the old position. The selection observation is a DOM indicator and a cleared selection is treated as safe; a transient or missing row, Save failure or oracle failure must be investigated before drawing an identity conclusion.

thumbnail-mass-sealed.ts accepts exactly four arguments: a generated candidate basename, its seal filename, the expected capture SHA-256, and a fresh output basename starting with thumbnail-. It uses the existing site-seal selector and static loopback server, compares the seal before and after, launches only under the normal 1400 MiB repo capacity, and cleans up its own server. It suppresses a connected-hub environment override. Set PDF_ACCEPTANCE_PYTHON to an already provisioned interpreter with both PDF libraries if appropriate; otherwise the existing command-python interface performs its standard tool-managed setup.

After Rel28 has sealed and resources are available, the coordinator can run:

    repo tools exec --light bun -- <ticket>/thumbnail-mass-sealed.ts <candidate> <seal.json> <capture-sha256> <fresh-thumbnail-output>

The journey and runner transpiled in memory with Bun. The actual browser route, virtualized keyboard focus recovery, exact locator names, timing, 155/156 UI behavior, Save and identity observation remain unverified until the sealed candidate is run. In particular a focus or locator failure must be reported as a harness/interaction issue, not counted as confirmation of the 512-byte defect.
