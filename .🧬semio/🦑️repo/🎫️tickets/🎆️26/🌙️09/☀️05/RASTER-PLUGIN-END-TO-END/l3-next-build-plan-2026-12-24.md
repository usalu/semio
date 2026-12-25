# 🧭️ l3 → next website build (2026-12-24)

Prepared by reading only: nothing compiled, no `repo` run. Start when raster-site names the finished release lane **and** says nothing writes into it.

## Reuse

`semio-hub-raster-component`, `wasm32-wasip2`, lib closure without dev edges: **1147 crates in l3** (1118 in l2; 29 new).

| | crates |
| --- | --- |
| identical including all dependencies (files, manifest facts, features, resolved dependency versions): taken from the lane | **530** (490 path, 40 registry) |
| to check | **617** (125 differ themselves or are new, 492 only through a dependency) |

Same numbers against `/private/tmp/l2` and `/private/tmp/p6/app`. The list in dependency order is in the [appendix](#to-check-in-dependency-order).

Why so little is reused: `semio-framework-replication-mutation` (one file, `🧱️byte-reference`) and `semio-framework-kernel-history` changed, and both sit near the bottom of the graph (547 and 409 crates above them).

How the numbers were checked:
- features and package set against `cargo metadata` of l2 (raster-site's `meta-now.json`): 1118 nodes, none unknown to cargo, no feature cargo does not enable;
- against the compiler's own dep-info for 366 crates already built from `p6/app`: no crate counted as identical has a differing input;
- the static scan misses some macro-generated `include!`s in 3 of those 366 crates. `check` uses the lane's dep-info, so it is exact there.

## Does the metadata check work across the two trees?

**Yes for type checking, by calling rustc directly; not through cargo.** rustc identifies an upstream crate by its metadata hash, not by its source path, so a library built from `p6/app` serves an l3 crate. **Not run with a real rustc** (builds are not allowed now): command flow, resume and signals were tried with a stand-in rustc and a fake lane.

What the script needs, and does:

| obstacle | handling |
| --- | --- |
| lane sources are another tree | `--base` (default `/private/tmp/p6/app`); each input in the lane's `.d` is compared with the same relative path in l3 |
| base changed after the lane was built | a file newer than the library is not reused |
| several units of one crate in a lane | only those named by the `semio_hub_raster` library's `.rmeta.semio-deps` (proc-macros: newest) |
| features | the lane's fingerprint must equal l3's resolution, else the crate is rebuilt |
| a changed crate and a lane crate depending on its old form | every reverse dependency is rebuilt |
| metadata kept apart from `.rlib` | both passed per dependency (raster-site's trap) |
| proc-macro chain (replication, manifest, DSL derive) changed | host side built with `--emit=metadata,link` |
| build scripts | none among the 617; one would be reported as `CARGO` |
| lane disappears | earlier component lanes (`pcadb07`, …) are already gone. Run `check` as soon as the lane is named |

Cargo itself (tests, full build) reuses nothing from that lane for l3.

## Common setup

```bash
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END"
export SEMIO_OFFLOAD=never SEMIO_UNIT_CACHE_REMOTE=off SEMIO_WORKSPACE_ROOT=/private/tmp/l3 SEMIO_LANGUAGE=en
cd /private/tmp/l3
LANE=/Users/ueli/.l/…/m/u/l/<name from raster-site>
```

One step at a time, each started by hand after reading the one before. Free on `/private/tmp` at writing time: 19 GB.

## 1. Check (metadata only)

```bash
repo capacity run --memory=1280 --cpu=2 -- python3 -I "$T/l3-lane-check.py" check --lane "$LANE"
```

- First lines must read `1147 crates: 530 taken from the lane, 617 to check` (the split moves with every later change in l3 or `p6/app`). **Stop** if far fewer are taken: read the first `differ` cause before spending the time.
- Time: raster-site's metadata run took 0.5 s per crate on average (346 crates), so roughly 5–10 min here.
- Size: estimate under 1 GB, in `/private/tmp/l3/.cache/lane-check-check`.
- **Stop** on: `not started` (wrong or unfinished lane), a `CARGO` line, a signal. `FAIL` does not stop: independent crates go on, dependents print `SKIP`.

## 2. Fix

Edit in l3 only. Run step 1 again: unchanged clean crates print `KEPT`. After a manifest change first refresh the lock:

```bash
repo capacity run --memory=1280 --cpu=2 -- repo cargo --store=shared --configuration=prototype --parallelism=1 -- update --workspace --offline --manifest-path "🌎️hub/Cargo.toml"
```

Go on only at `0 failed or skipped`. **Stop** and ask the crate's owner when an error is a design question (the unfinished vp8l split is one known case). Known uncompiled in l3: `view-turn` fix, `bounded-view-seeded-adjustment.patch`, `surface-paint-stroke` and `io-media-bridge` dependency lines.

## 3. Test component (real code generation and link)

```bash
repo capacity run --memory=1280 --cpu=2 -- python3 -I "$T/l3-lane-check.py" build --lane "$LANE"
```

- Same 617 crates, one rustc at a time. raster-site's run took 1987 crate-seconds for 347 crates, so expect about an hour.
- Size: estimate 2 GB in `/private/tmp/l3/.cache/lane-check-build`; l2's component is 178 MB. The line `component <path> <bytes> bytes` names the result.
- **Stop** if less than 6 GB is free before the start, on a link error, or if rustc dies of memory (1,280 MB may not be enough for the component link; ask for a larger grant, do not add parallel rustc).

## 4. Describe

```bash
E=/private/tmp/p6/app/.cache/b/p/m/browser/release/tools/descriptor-emitter/darwin/semio-plugin-describe
repo capacity run --memory=1280 --cpu=2 -- "$E" describe /private/tmp/l3/.cache/lane-check-build/semio_hub_raster_component-wasm-check.wasm --out /private/tmp/l3/.cache/lane-describe --prepare-actor
```

- Success: a line starting `described` with `semantic_descriptor_sha256`. Output a few MB.
- **Stop** on a trap or refusal: fix, back to step 1. If the refusal names a protocol or WIT mismatch, the emitter is older than l3 (it comes from l2's tree) and l3's own must be built.
- The emitter compiles the 178 MB component in memory; whether that fits 1,280 MB is not known.
- This output is diagnostic. The committed descriptor pair comes from the real build.

## 5. Tests of the new parts

```bash
ONLY=tests repo capacity run --memory=1280 --cpu=2 -- bash "$T/l3-round-2.sh"
```

Lock refresh (offline), then pixels (12 new or changed crates), surface paint (7), raster (42). Logs: `$T/🗑️generated/l3-r2-test-*.txt`.

- A dev build in l3's own lane, nothing from the release lane. `.cache` of l3 is 2.8 GB now; expect several GB more (not measured). **Stop** if under 8 GB free.
- The script goes on after a failing test (`--no-fail-fast`) and ends 0: read `grep -h '^test result\|FAILED' "$T"/🗑️generated/l3-r2-test-*.txt`.
- It stops on TERM, INT, HUP and on any step ending above 128.
- `BIG_TESTS=on` adds six large test crates; only with a larger grant. Mounted tests of the new framework crates (`instance-render-work`, `media-export`) need several GB and are not in this list.
- A red test: fix, then steps 1, 5, and 3–4 again if guest code changed.

## 6. Full build

Only after 1–5 are clean, and on the coordinator's go.

```bash
df -g /private/tmp
repo graph --graph-policy=fresh
SEMIO_WASM_OPT=0 SEMIO_STATIC_SITE=1 S_DATA_DIR=/semio repo run @semio-tech/framework-os-dev:build-raster-react-release
```

- These are the graph and bundle stages of `site-release-build.sh`; run `repo` from `/private/tmp/l3`. Packing and checking the site (`pack.ts`, `check.ts`) follow as in that script.
- **Disk is the open problem.** l3 is a new workspace and compiles everything into new compiler images; the existing note puts that at about 27 GB, and 19 GB are free. **Stop** under 27 GB. The alternative, putting l3's files into `p6/app` as was done for l2 and running `site-release-build.sh`, reuses the images but changes raster-site's tree: their and the coordinator's decision.
- Also stop on: a refused locks or graph stage, a session or component failure, exit above 128.
- Before landing: `l3-lopdf-restore-on-landing.patch`.

## Script behaviour

`l3-lane-check.py`: TERM, INT and HUP kill the running rustc's process group and exit 143, 130, 129 (tried with a stand-in). A rustc killed by a signal ends the run. A vanished parent is noticed between crates. It writes only under `--out`. `plan` (no compile) reprints the numbers:

```bash
python3 -I "$T/l3-lane-check.py" plan --list
```

## To check, in dependency order

`*` = differs itself or is new; the others only through a dependency.

```text
1 * semio-framework-replication-mutation
2   semio-framework-replication-edit
3   semio-framework-replication-causal
4   semio-framework-replication-conflict
5   semio-framework-replication-frames
6   semio-framework-replication-history
7   semio-framework-replication-mutation-messages
8   semio-framework-replication-retained-diagnostic
9   semio-framework-replication-retained-diff
10   semio-framework-replication-retained
11   semio-framework-replication
12   semio-framework-kernel-identity
13 * semio-ui-styling
14   semio-ui-contract-presentation
15   semio-ui-contract-components
16   semio-ui-contract-builder
17   semio-ui-contract-operations
18   semio-ui-contract
19   semio-framework-kernel-ui
20   semio-ui-layout
21   semio-ui-scene-doc
22   semio-ui-scene-modelling
23   semio-ui-scene-node-graph
24 * semio-ui-scene-plane
25   semio-ui-scene-surface
26   semio-ui-scene-views
27   semio-ui-scene-world3d
28 * semio-ui-scene
29   semio-ui-declaration
30 * semio-framework-manifest-address
31   semio-framework-manifest-arg-schema
32   semio-framework-tool-run
33   semio-framework-manifest-actions
34   semio-framework-interaction
35 * semio-framework-kernel-history
36   semio-framework-onboarding
37 * semio-framework-manifest-app-surface
38   semio-framework-action-bus
39   semio-framework-kernel-media-jobs
40   semio-framework-manifest-view-model
41   semio-framework-kernel
42   semio-framework-manifest-mutation-inputs
43   semio-framework-manifest-plugin
44   semio-framework-mesh-model
45   semio-framework-mesh-engine
46   semio-framework-time-travel-actions
47   semio-framework-tool-run-actions
48 * semio-framework
49 * semio-framework-replication-mutation
50   semio-framework-replication-edit
51   semio-framework-replication-causal
52   semio-framework-replication-conflict
53   semio-framework-replication-frames
54   semio-framework-replication-history
55   semio-framework-replication-mutation-messages
56   semio-framework-replication-retained-diagnostic
57   semio-framework-replication-retained-diff
58   semio-framework-replication-retained
59   semio-framework-replication
60   semio-framework-kernel-identity
61 * semio-ui-styling
62   semio-ui-contract-presentation
63   semio-ui-contract-components
64   semio-ui-contract-builder
65   semio-ui-contract-operations
66   semio-ui-contract
67   semio-framework-manifest-arg-schema
68   semio-framework-manifest-mutation-inputs
69   semio-framework-manifest-input-compiler
70   semio-os-kernel-dsl-derive-expand
71   semio-os-kernel-dsl-derive
72   semio-os-channel
73 * semio-os-vcs
74   semio-os-command
75   semio-os-directory-browser-actor
76   semio-os-directory-schema
77   semio-os-directory-binary
78   semio-os-directory-check-in
79   semio-os-directory
80   semio-os-directory-client
81   semio-os-pack
82   semio-os-dsl
83   semio-os-history-schema
84   semio-os-history-codec
85   semio-os-history-record-decode
86   semio-os-history
87   semio-os-inference
88   semio-os-spr
89   semio-os-store-projection
90   semio-os-store-command
91   semio-os-store-cursor
92   semio-os-store-message-ledger
93   semio-os-store-envelope
94 * semio-os-store-backbone
95 * semio-os-store-one-item
96   semio-os-store-canonical-json
97   semio-os-store-ledger
98   semio-os-store-one-item-operation-wire
99   semio-os-store-one-item-publication
100 * semio-os-store-operation-wire
101   semio-os-store-snapshot-clone
102   semio-os-store-replay-operation
103   semio-os-store-replay
104   semio-os-store-read
105   semio-os-store-owned-schema-fields
106   semio-os-store-space-schema
107   semio-os-store-owned-schema-decode
108   semio-os-store-space-history
109 * semio-os-store-text-io
110   semio-os-store-codec-registry
111   semio-ui-contract-validation
112   semio-os-io
113   semio-os-store-child
114   semio-os-store-ephemeral
115   semio-os-store-paged-one-item
116 * semio-os-store-one-item-batch
117   semio-os-store-durable-group-wire
118   semio-os-store-member-open
119   semio-os-store-engine-owners
120   semio-os-store-initialization-runtime
121 * semio-os-store-engine-core
122 * semio-os-store-engine-live
123 * semio-os-store-engine-bundle
124   semio-os-store-engine-close
125   semio-os-store-engine-derived
126   semio-os-store-engine-stage
127   semio-os-store-retirement
128 * semio-os-store-engine
129   semio-os-store-codec-factory
130   semio-os-store-engine-branch
131   semio-os-store-engine-replay
132   semio-os-store-engine-command
133   semio-os-store-engine-member-group
134 * semio-os-store-space-member
135   semio-os-store-composition
136   semio-os-store-document
137   semio-os-store-config
138   semio-os-store-durable-group-commit
139   semio-os-store-durable-group
140   semio-os-store-engine-checkpoint-graph
141   semio-os-store-initialization-replay
142   semio-os-store-member-open-store
143   semio-os-store-presence
144   semio-os-store-space
145 * semio-os-kernel
146   semio-framework-artifact-space-collection
147   semio-framework-artifact-space-space
148   semio-os-host-codec-abi
149   semio-framework-artifact-workflow-workflow-graph
150   semio-framework-artifact-workflow-workflow-snapshot
151   semio-framework-artifact-workflow-workflow-schema
152   semio-framework-artifact-workflow-workflow
153   semio-os-host-instance
154   semio-os-host-registry
155   semio-os-host-workflow
156   semio-os-host-media-raster
157   semio-os-host-space
158   semio-os
159   semio-framework-time-travel
160   semio-framework-tool-machine
161   semio-framework-tool-run-presentation
162   semio-plugin-abi
163 * semio-plugin-actor-host
164   semio-plugin-ownership
165   semio-plugin-store-lifecycle
166   semio-plugin-transient-publication
167   semio-plugin-decl-empty-state
168   semio-plugin-decl-tool-contract
169   semio-ui-runtime-exchange
170   semio-ui-runtime-presentation
171   semio-ui-runtime-reconcile-primitives
172   semio-ui-runtime-reconcile-cursor
173   semio-ui-runtime-reconcile
174   semio-ui-runtime
175   semio-plugin-interaction
176 * semio-plugin-operation
177   semio-plugin-window-config-contract
178   semio-plugin-window-config-replace
179   semio-plugin-window-config
180   semio-plugin-decl-views
181   semio-plugin-window-config-original
182   semio-plugin-window-transient
183   semio-plugin-decl-emission
184   semio-plugin-decl-media
185   semio-plugin-decl-natural-file-media
186   semio-plugin-decl-tool-records
187   semio-plugin-decl-original-read
188   semio-framework-tool-typing-edit
189   semio-plugin-original-job-ownership
190   semio-plugin-decl-projection
191   semio-plugin-decl-viewer-actions
192   semio-plugin-window-kits
193 * semio-plugin-decl-app
194 * semio-plugin-app-builder
195 * semio-plugin-decl-surface
196   semio-plugin-identity
197   semio-plugin-job-receiving
198   semio-plugin-host-configuration
199   semio-plugin-job-child-vcs
200   semio-plugin-job
201 * semio-plugin-child
202   semio-plugin-composition-emission
203 * semio-plugin-composition-publication
204   semio-plugin-media-artifact
205 * semio-plugin-document-media
206   semio-plugin-peer
207 * semio-plugin-reactor-app
208   semio-plugin-decl-registry
209   semio-plugin-plugin-program
210   semio-plugin-reactor-tasks
211 * semio-plugin-reactor-lifecycle
212 * semio-plugin-runtime-instances
213   semio-plugin-extension
214   semio-plugin-tool-run-operations
215   semio-plugin-tool-machine
216   semio-framework-tool-run-tick-wire
217   semio-plugin-tool-run
218   semio-plugin-scrub-host
219   semio-plugin-window-kits-rich
220   semio-plugin-command
221   semio-plugin-retained-work
222   semio-plugin-retained-command
223   semio-plugin-publication-mounted
224   semio-plugin-result-page
225 * semio-plugin-retained-command-operation
226 * semio-plugin-time-travel-panel
227   semio-plugin-time-travel
228 * semio-plugin-instance-stores
229 * semio-plugin-instance-history
230 * semio-plugin-instance-children
231   semio-plugin-decl-media-export-retirement
232 * semio-plugin-instance-render-work
233   semio-plugin-instance-reserved
234 * semio-plugin-media-export
235   semio-plugin-typing-edit
236 * semio-plugin-instance-jobs
237   semio-plugin-instance-natural-publication
238 * semio-plugin-instance-docs-envelope
239 * semio-plugin-instance-docs
240   semio-plugin-instance-extension
241 * semio-plugin-instance-render
242 * semio-plugin-instance-dispatch
243   semio-plugin-instance-original-typing
244 * semio-plugin-instance-typed-ops
245 * semio-plugin-time-travel-turns
246 * semio-plugin-tool-run-turns
247 * semio-plugin-instance-ladders
248   semio-plugin-instance-initialization
249   semio-plugin-instance-close-maintenance
250 * semio-plugin-instance-commands
251   semio-plugin-reactor-jobs
252 * semio-plugin-instance-members
253 * semio-plugin-instance-app
254   semio-plugin-instance-construction
255   semio-plugin-reactor-patches
256   semio-framework-kernel-json
257   semio-plugin-original-turn-output
258   semio-plugin-original-actor-context
259   semio-plugin-guest-contract
260   semio-plugin-runtime-ops-wire
261 * semio-plugin-runtime-ops-document
262   semio-plugin-runtime-ops-raw-media
263   semio-plugin-runtime-ops-surface
264 * semio-plugin-runtime-ops
265   semio-plugin-reactor-surfaces
266   semio-plugin-reactor-core
267   semio-plugin-registration
268   semio-plugin-builder
269   semio-plugin-instance-surface
270   semio-plugin-actor-input-decoder
271   semio-plugin-actor-input-wire
272   semio-plugin-actor-input
273   semio-plugin-reactor-extension-ingress
274   semio-plugin-reactor-receiving-source
275   semio-plugin-reactor-receiving-completed
276   semio-plugin-reactor-staged-forms
277   semio-plugin-reactor-turn-limits
278   semio-plugin-runtime-exchange
279 * semio-plugin-reactor-turn
280   semio-plugin-reactor-wit-bridge
281   semio-plugin-reactor-context
282 * semio-plugin
283 * semio-framework-pixels-tiles
284 * semio-framework-pixels-adjust
285 * semio-framework-pixels-raster
286   semio-framework-pixels-gif
287   semio-framework-pixels-jpeg
288 * semio-framework-pixels-png
289   semio-framework-pixels-image
290   semio-framework-pixels-codecs
291 * semio-framework-pixels
292 * semio-framework-pixels-colour
293 * semio-framework-pixels-export
294   semio-framework-pixels-resample
295   semio-framework-pixels-export-scale
296 * semio-framework-pixels-layer-style
297 * semio-framework-pixels-tile-cover
298 * semio-framework-pixels-pattern
299 * semio-framework-pixels-symmetry
300 * semio-framework-pixels-materialize
301 * semio-s-artifact-raster-raster-asset-metadata
302   semio-s-artifact-stdio-contract-assembly
303   semio-s-artifact-stdio-contract-wire
304   semio-s-artifact-stdio-contract-window-kit
305   semio-s-artifact-stdio-contract-editing
306   semio-s-artifact-stdio-contract-editing-details
307   semio-s-artifact-stdio-contract-editing-patch
308   semio-s-artifact-stdio-contract-list-delta
309   semio-s-artifact-stdio-contract-media-export
310   semio-s-artifact-stdio-contract-native-print
311   semio-s-artifact-stdio-contract-editing-artifact-tree-view
312   semio-s-artifact-stdio-contract
313   semio-s-artifact-stdio-semio-base
314   semio-s-artifact-stdio-semio-base-examples-2
315   semio-s-artifact-stdio-semio-base-examples
316   semio-s-artifact-stdio-semio-image-snapshot
317   semio-s-artifact-stdio-semio-image-schema
318   semio-s-artifact-stdio-semio-image-diff
319   semio-s-artifact-stdio-semio-image-mut-family
320   semio-s-artifact-stdio-semio-image-editor
321   semio-s-artifact-stdio-semio-image-io
322   semio-s-artifact-stdio-semio-image
323 * semio-s-artifact-raster-raster-content-hash
324   semio-s-artifact-raster-raster-selection
325 * semio-s-artifact-raster-raster-tile-delivery
326 * semio-s-artifact-raster-raster-model
327   semio-s-artifact-raster-raster-editor-controls
328 * semio-s-artifact-raster-raster-diff
329   semio-s-artifact-raster-raster-mutations-layer-props
330 * semio-s-artifact-raster-raster-mutations-pixels
331   semio-s-artifact-raster-raster-mutations-layers
332 * semio-s-artifact-raster-raster-mutations
333   semio-s-artifact-raster-raster-host-retirement-bounds
334 * semio-s-artifact-raster-raster-host-pixel-pipeline
335 * semio-s-artifact-raster-raster-io-tile-import
336 * semio-s-artifact-raster-raster-editor-image-store
337 * semio-framework-pixels-quick-mask
338 * semio-framework-pixels-layer-style-render
339 * semio-s-artifact-raster-raster-content-render
340 * semio-framework-pixels-ora
341 * semio-framework-pixels-psd
342 * semio-framework-pixels-psd-encode
343   semio-s-artifact-stdio-binary-snapshot
344   semio-s-artifact-stdio-binary-schema
345   semio-s-artifact-stdio-binary-mutations
346   semio-s-artifact-stdio-binary-editor
347   semio-s-artifact-stdio-binary-io-registry
348   semio-s-artifact-stdio-binary
349   semio-s-artifact-stdio-deflate-examples
350   semio-s-artifact-stdio-deflate-zlib
351   semio-s-artifact-stdio-deflate-snapshot
352   semio-s-artifact-stdio-deflate-mutations
353   semio-s-artifact-stdio-deflate-schema
354   semio-s-artifact-stdio-deflate-tests
355   semio-s-artifact-stdio-deflate
356   semio-s-artifact-stdio-png-snapshot
357   semio-s-artifact-stdio-png-schema
358   semio-s-artifact-stdio-png-diff
359   semio-s-artifact-stdio-png-mutations-io
360   semio-s-artifact-stdio-png-mutations-schema
361   semio-s-artifact-stdio-png-mutations-facets
362   semio-s-artifact-stdio-png-mutations
363   semio-s-artifact-stdio-png-editor
364   semio-s-artifact-stdio-png-tests
365   semio-s-artifact-stdio-png
366   semio-s-artifact-stdio-bmp-snapshot
367   semio-s-artifact-stdio-bmp-schema
368   semio-s-artifact-stdio-bmp-inferences
369   semio-s-artifact-stdio-bmp-mutations
370   semio-s-artifact-stdio-bmp-editor
371   semio-s-artifact-stdio-bmp-mutation-regressions
372   semio-s-artifact-stdio-bmp-editor-2
373   semio-s-artifact-stdio-bmp
374   semio-s-artifact-stdio-gif-inferences
375   semio-s-artifact-stdio-gif-snapshot
376   semio-s-artifact-stdio-gif-schema
377   semio-s-artifact-stdio-gif-mutations
378   semio-s-artifact-stdio-gif-mutations-2
379   semio-s-artifact-stdio-gif-fixture-tests
380   semio-s-artifact-stdio-gif-schema-2
381   semio-s-artifact-stdio-gif-editor
382   semio-s-artifact-stdio-gif
383   semio-s-artifact-stdio-jpg-operations
384   semio-s-artifact-stdio-jpg-inferences
385   semio-s-artifact-stdio-jpg-schema
386   semio-s-artifact-stdio-jpg-mutations
387   semio-s-artifact-stdio-jpg-schema-2
388   semio-s-artifact-stdio-jpg-io-registry
389   semio-s-artifact-stdio-jpg
390   semio-s-artifact-stdio-pdf-model
391   semio-s-artifact-stdio-pdf-snapshot
392   semio-s-artifact-stdio-pdf-diff
393   semio-s-artifact-stdio-pdf-schema
394   semio-s-artifact-stdio-pdf-tests
395   semio-s-artifact-stdio-pdf-mut-base
396   semio-s-artifact-stdio-pdf-mutations
397   semio-s-artifact-stdio-pdf-mutations-2
398   semio-s-artifact-stdio-pdf-schema-3
399   semio-s-artifact-stdio-pdf-schema-2
400   semio-s-artifact-stdio-pdf-snapshot-2
401   semio-s-artifact-stdio-pdf-lexer
402   semio-s-artifact-stdio-pdf-inferences
403   semio-s-artifact-stdio-pdf-tables
404   semio-s-artifact-stdio-pdf-fonts
405   semio-s-artifact-stdio-pdf-viewer-view-modes
406   semio-s-artifact-stdio-pdf-xref-stream
407   semio-s-artifact-stdio-pdf-graph-projection
408   semio-s-artifact-stdio-pdf-mut-base-2
409   semio-s-artifact-stdio-pdf-conformance-support
410   semio-s-artifact-stdio-pdf-mut-base-3
411   semio-s-artifact-stdio-pdf-mut-family
412   semio-s-artifact-stdio-pdf-mut-base-4
413   semio-s-artifact-stdio-pdf-mut-family-5
414   semio-s-artifact-stdio-pdf-page-content
415   semio-s-artifact-stdio-pdf-page-tree
416   semio-s-artifact-stdio-pdf-lifter
417   semio-s-artifact-stdio-pdf-lift
418   semio-s-artifact-stdio-pdf-lower
419   semio-s-artifact-stdio-pdf-mut-base-6
420   semio-s-artifact-stdio-pdf-mut-base-7
421   semio-s-artifact-stdio-pdf-mut-family-3
422   semio-s-artifact-stdio-pdf-mut-family-2
423   semio-s-artifact-stdio-pdf-mut-family-4
424   semio-s-artifact-stdio-pdf-mut-x
425   semio-s-artifact-stdio-pdf-mut-family-8
426   semio-s-artifact-stdio-pdf-mut-family-6
427   semio-s-artifact-stdio-pdf-mut-family-7
428   semio-s-artifact-stdio-pdf-mut-vt
429   semio-s-artifact-stdio-pdf-mut-family-9
430   semio-s-artifact-stdio-pdf-mut-family-10
431   semio-s-artifact-stdio-pdf-mut-family-11
432   semio-s-artifact-stdio-pdf-image-route
433   semio-s-artifact-stdio-pdf-page-editor-view
434   semio-s-artifact-stdio-pdf-editor-document
435   semio-s-artifact-stdio-pdf-io-export
436   semio-s-artifact-stdio-pdf-page-editor-authoring
437   semio-s-artifact-stdio-pdf-page-editor-base
438   semio-os-store-mutation-report
439   semio-s-artifact-stdio-pdf-presence-lane
440   semio-s-artifact-stdio-pdf-page-editor
441   semio-s-artifact-stdio-pdf-tests-2
442   semio-s-artifact-stdio-pdf-testkit
443   semio-s-artifact-stdio-pdf-mut-base-8
444   semio-s-artifact-stdio-pdf-mut-base-9
445   semio-s-artifact-stdio-pdf-mut-family-12
446   semio-s-artifact-stdio-pdf-mut-family-13
447   semio-s-artifact-stdio-pdf-mut-family-14
448   semio-s-artifact-stdio-pdf-schema-4
449   semio-s-artifact-stdio-pdf-mut-family-15
450   semio-s-artifact-stdio-pdf-mut-x-2
451   semio-s-artifact-stdio-pdf-view-lane
452   semio-s-artifact-stdio-pdf14-canvas
453   semio-s-artifact-stdio-pdf-native-save
454   semio-s-artifact-stdio-pdf-schema-5
455   semio-s-artifact-stdio-pdf-pdf-snapshot-value-tests
456   semio-s-artifact-stdio-pdf-viewer
457   semio-s-artifact-stdio-pdf
458   semio-s-artifact-stdio-semio-document-snapshot
459   semio-s-artifact-stdio-semio-document-schema
460   semio-s-artifact-stdio-semio-document-examples
461   semio-s-artifact-stdio-semio-document-mut-family
462   semio-s-artifact-stdio-semio-document-mutations
463   semio-s-artifact-stdio-semio-document-io
464   semio-s-artifact-stdio-semio-document-editor
465   semio-s-artifact-stdio-semio-document
466   semio-s-artifact-stdio-semio-video-model
467   semio-s-artifact-stdio-xml-snapshot
468   semio-s-artifact-stdio-xml-inferences
469   semio-s-artifact-stdio-txt-examples
470   semio-s-artifact-stdio-txt-schema
471   semio-s-artifact-stdio-xml-schema
472   semio-s-artifact-stdio-xml-mutations
473   semio-s-artifact-stdio-xml-tests
474   semio-s-artifact-stdio-xml-schema-2
475   semio-s-artifact-stdio-xml-tests-2
476   semio-s-artifact-stdio-xml
477   semio-s-artifact-stdio-svg-snapshot
478   semio-s-artifact-stdio-svg-diff
479   semio-s-artifact-stdio-svg-schema
480   semio-s-artifact-stdio-svg-handcrafted-diff-codec-tests
481   semio-s-artifact-stdio-svg-mutations
482   semio-s-artifact-stdio-svg-tests
483   semio-s-artifact-stdio-svg-mut-family
484   semio-s-artifact-stdio-svg-mutations-2
485   semio-s-artifact-stdio-svg-schema-2
486   semio-s-artifact-stdio-svg-schema-3
487   semio-s-artifact-stdio-svg
488   semio-s-artifact-stdio-tiff-snapshot
489   semio-s-artifact-stdio-tiff-schema
490   semio-s-artifact-stdio-tiff-inferences
491   semio-s-artifact-stdio-tiff-schema-2
492   semio-s-artifact-stdio-tiff-mutations
493   semio-s-artifact-stdio-tiff-snapshot-surfaces
494   semio-s-artifact-stdio-tiff-mutation-regressions
495   semio-s-artifact-stdio-tiff
496   semio-s-artifact-stdio-semio-image-export
497   semio-s-artifact-stdio-semio-image-import
498 * semio-s-artifact-raster-raster-io-media-bridge
499 * semio-s-artifact-raster-raster-io-layered-export
500 * semio-s-artifact-raster-raster-io
501 * semio-s-artifact-raster-raster-editor-session
502 * semio-s-artifact-raster-raster-fault-notices
503   semio-s-artifact-raster-raster-host-navigation
504 * semio-s-artifact-raster-raster-editor-modes
505 * semio-s-artifact-raster-raster-editor-pixel-commands
506   semio-s-artifact-raster-raster-examples
507   semio-framework-pixels-decode-turn
508   semio-framework-pixels-bmp
509   semio-framework-pixels-tiff
510   semio-framework-pixels-webp
511 * semio-s-artifact-raster-raster-import-ingress
512 * semio-s-artifact-raster-raster-editor-commands-2
513 * semio-s-artifact-raster-raster-editor-commands-3
514 * semio-s-artifact-raster-raster-editor-commands-image-tiles
515 * semio-s-artifact-raster-raster-editor-commands-paint
516   semio-s-artifact-raster-raster-editor-content
517 * semio-s-artifact-raster-raster-editor-geometry
518   semio-s-artifact-raster-raster-editor-stroke
519 * semio-s-artifact-raster-raster-editor-view
520   semio-s-artifact-raster-raster-editor-view-aids
521 * semio-s-artifact-raster-raster-host
522   semio-s-artifact-raster-raster-merge-set
523 * semio-s-artifact-raster-raster-opaque-coverage
524 * semio-s-artifact-raster-raster-editor-commands
525 * semio-framework-pixels-content-fill
526 * semio-s-artifact-raster-raster-editor-content-fill
527 * semio-s-artifact-raster-raster-io-layered-import
528 * semio-s-artifact-raster-raster-editor-layered-import
529 * semio-s-artifact-raster-raster-editor-panels
530 * semio-s-artifact-raster-raster-editor-assembly
531   semio-plugin-decl-clipboard-staging
532 * semio-s-artifact-raster-raster-editor-authoring
533 * semio-s-artifact-raster-raster-editor-clipboard
534 * semio-s-artifact-raster-raster-editor-concurrency
535 * semio-s-artifact-raster-raster-editor-content-work
536 * semio-s-artifact-raster-raster-editor-pixel-works
537 * semio-s-artifact-raster-raster-editor-draft-preview
538   semio-s-artifact-stdio-json-number
539   semio-s-artifact-stdio-json-schema
540   semio-s-artifact-stdio-json-schema-2
541   semio-s-artifact-stdio-json-mutations
542   semio-s-artifact-stdio-json-mutations-2
543   semio-s-artifact-stdio-json-io
544   semio-s-artifact-stdio-json
545   semio-s-artifact-stdio-semio-drawing-snapshot
546   semio-s-artifact-stdio-semio-drawing-inferences
547   semio-s-artifact-stdio-semio-drawing-schema
548   semio-s-artifact-stdio-semio-drawing-mut-family
549   semio-s-artifact-stdio-semio-drawing-mut-family-2
550   semio-s-artifact-stdio-semio-drawing-editor
551   semio-s-artifact-stdio-semio-drawing-binary
552   semio-s-artifact-stdio-semio-drawing-io
553   semio-s-artifact-stdio-semio-drawing
554   semio-s-artifact-stdio-dwg-geometry
555   semio-s-artifact-stdio-dwg-snapshot-document
556   semio-s-artifact-stdio-dwg-snapshot-drawing
557   semio-s-artifact-stdio-dwg-sqlite-objects
558   semio-s-artifact-stdio-dwg-sqlite-drawing-2
559   semio-s-artifact-stdio-dwg-sqlite-drawing
560   semio-s-artifact-stdio-dwg-sqlite-entities
561   semio-s-artifact-stdio-dwg-snapshot
562   semio-s-artifact-stdio-dwg-diff
563   semio-s-artifact-stdio-dwg-mutations
564   semio-s-artifact-stdio-dwg-model
565   semio-s-artifact-stdio-dwg-write-records
566   semio-s-artifact-stdio-dwg-write-objects
567   semio-s-artifact-stdio-dwg-write
568   semio-s-artifact-stdio-dxf-diff-algebra
569   semio-s-artifact-stdio-dxf-snapshot
570   semio-s-artifact-stdio-dxf-diff
571   semio-s-artifact-stdio-dxf-inferences
572   semio-s-artifact-stdio-dxf-mutations
573   semio-s-artifact-stdio-dxf-schema
574   semio-s-artifact-stdio-dxf-tests
575   semio-s-artifact-stdio-dxf
576   semio-s-artifact-stdio-semio-drawing-png-export
577   semio-s-artifact-stdio-semio-drawing-pdf-export
578   semio-s-artifact-stdio-semio-drawing-svg-export
579   semio-s-artifact-stdio-semio-drawing-export
580   semio-s-artifact-stdio-dwg-read-records
581   semio-s-artifact-stdio-dwg-read-objects-dynamic-blocks
582   semio-s-artifact-stdio-dwg-read-objects
583   semio-s-artifact-stdio-dwg-read
584   semio-s-artifact-stdio-semio-drawing-pdf-import
585   semio-s-artifact-stdio-semio-value-model
586   semio-s-artifact-stdio-semio-value-inferences
587   semio-s-artifact-stdio-semio-value-mutation-leaves
588   semio-s-artifact-stdio-semio-value-mutations
589   semio-s-artifact-stdio-semio-value
590   semio-s-artifact-stdio-semio-graph-snapshot
591   semio-s-artifact-stdio-semio-presentation-snapshot
592   semio-s-artifact-stdio-semio-presentation-examples
593   semio-s-artifact-stdio-semio-presentation-schema
594   semio-s-artifact-stdio-semio-presentation-mut-family
595   semio-s-artifact-stdio-semio-presentation-mutations
596   semio-s-artifact-stdio-semio-presentation-io
597   semio-s-artifact-stdio-semio-presentation
598   semio-s-artifact-stdio-semio-drawing-import
599 * semio-s-artifact-raster-raster-io-formats
600 * semio-s-artifact-raster-raster-editor-export-work
601 * semio-s-artifact-raster-raster-editor-geometry-work
602 * semio-s-artifact-raster-raster-editor-image-tiles
603 * semio-s-artifact-raster-raster-editor-merge
604 * semio-s-artifact-raster-raster-editor-store-preparation
605 * semio-s-artifact-raster-raster-editor-stroke-work
606 * semio-s-artifact-raster-raster-editor-stroke-works
607 * semio-s-artifact-raster-raster-editor
608   semio-hub-raster-editor-app
609   semio-s-artifact-raster-raster-viewer
610   semio-hub-raster-viewer-app
611 * semio-s-artifact-raster-raster-descriptor-diff
612 * semio-s-artifact-raster-raster-descriptor
613   semio-s-artifact-raster-raster
614   semio-s-artifact-stdio-dwg-inferences
615   semio-s-artifact-stdio-dwg
616 * semio-hub-raster
617   semio-hub-raster-component
```
