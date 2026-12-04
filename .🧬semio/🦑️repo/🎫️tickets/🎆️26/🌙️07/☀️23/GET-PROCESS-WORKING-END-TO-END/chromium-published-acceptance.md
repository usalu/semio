# Chromium Published Acceptance

`run-chromium-acceptance.py` waits for the selected publisher's successful status and exact Process and Robotic identity pairs, verifies both against the held source using `publish-hub.ts --verify --with-provenance`, and records the source digest. It then waits for both the grouped Firefox and Viewer controller terminal receipts, without turning their independent outcomes into Chromium outcomes. After they finish it owns a private preview and capacity-admitted Chromium, verifies the published provenance, complete deployed bundle and served component files before and after the probe, checks activation, and writes a scoped terminal report.

`chromium-timeline-acceptance.ts` uses repository-pinned Playwright Chromium, loads the real demo, moves the first of four distinct tree rows behind the third with mouse input, and requires exact resulting order, a trusted drop and no browser errors. A failed gate does not report success. The controller checks the result independently.

The controller's read-only, browser-free unit test passed both prerequisite and report-oracle cases; Bun parsed both TypeScript scripts. The pinned Chromium installation was found locally. The end-to-end gate has not yet run. The controller must start while the publisher still retains the source so it can perform source-bound verification before the source lane is released.
