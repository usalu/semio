# R156 indexes exact GlobalId search

Model preparation retains a case-sensitive GlobalId index during the existing cancellable entity projection. Single ids use one map value and multiple occurrences retain source order. The IFC4.3 structure handoff replaces the index alongside the entity list after edits, including Undo. Earlier editions populate it while projecting the retained Worker rows.

On the 16,384-record portable fixture, the previous exact search yielded 16 times (`20261228T192131431Z-49976-c3h8rl`). R156 made zero entity reads and yielded zero times during each exact lookup. Three cases agreed with independent case-sensitive SQLite results for duplicate, differently cased and absent ids (`20261228T192309059Z-53537-47kdio`, ordinary `20261228T192539102Z-59412-y8ok9k`). This counts search work, not whole-import time.

Chromium verified the authenticated candidate at loopback receipt `20261228T192332027Z-54611-germbd`. In IFC4.3, the sample wall matched exactly, its different-case query returned no matches, deletion removed it, and Undo restored the result. IFC4 and IFC2X3 returned their exact project ids. In IFC2X3, STEP id and type text still selected the expected rows.

Two independent candidate bundles authenticated (`20261228T192323447Z-54303-werftz`). After guarded source install (`20261228T192531793Z-59094-031k3k`), strict TypeScript passed (`20261228T192537844Z-59410-xs8suz`), and the ordinary bundle matched the candidate byte for byte (`20261228T192550377Z-59958-hifoch`). Pages staging and independent verification (`20261228T192600039Z-60483-9pv6ok`, `20261228T192604262Z-60657-q1h53o`) matched eight assets totaling 6,385,308 bytes and manifest `11a3a50e06c8add67c4aed3b740b76ae5ad7d9c2151b1559d83762eb1b3da56c`. The user retains commit and push.
