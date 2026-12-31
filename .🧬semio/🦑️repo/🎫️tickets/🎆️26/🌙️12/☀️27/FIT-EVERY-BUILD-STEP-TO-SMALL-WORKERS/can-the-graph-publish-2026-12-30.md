# 🕸️ Can the hub's running graph be published without a Rust partition image?

30 December 2026, about 20:58. By reading only; nothing was run. Paths below are under `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/`.

## 1. Answer: yes, it can publish (read from the code, not yet observed)

The path of run `20261230T191625460Z-95295-bqhq6j` (`repo show projects`):

1. The build host opens the builder: `🏗️build/🕸️graph/🕰️host/🟦️.ts:243-252` (`withBuilder`) → `withGenerationCustodyV1`, `🏗️build/🕸️graph/🛑️custody/🟦️.ts:52-60`.
2. That takes `withRepositoryBuildGraphSelectionV1` (`🏗️build/📥️inputs/💾️storage/🟨️.mjs:380-383`), which opens the **graph** store.
3. **The line that decides:** `⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🏪️store/🟦️.ts:320` opens `openRepositoryCachePartitionV1(workspace,id,…)`, the image of the asked partition only (`graph`). No image of `r` is asked.
4. Owners are computed inside that custody: `🏗️build/🕸️graph/🕰️generations/🔌️load/🟨️.mjs:576-600`.
5. Publication writes `current.json` below `<graph store>/generations`: `🏗️build/🕸️graph/🕰️generations/🟨️.mjs:209-220`, called at line 436.

Measured on the hub: `.cache/b/g` and `.cache/b/l` have `image.json`; `.cache/b/g/m/generations/s/d9f7ae….json` is a held, structural claim of this command (`show projects`, pid 97026), so it is the builder, not a private overlay. There is no `current.json` yet.

| Partition | Needed to publish | Hub |
|---|---|---|
| `g` (graph) | yes | image present |
| `l` (leases; the lease folder `.cache/b/l/m/data`) | yes | image present |
| `d` (dependencies) | for the command to run | image present |
| `c` (CAS pins) | no: pinning failures are swallowed (`portableInputs`, `pinPortableGraphInputsV1`) | plain folder |
| `r` (Rust) | **no** | no image |
| `p` (products) | no, not on this path | no receipt |

### What Doctor's sentence gets right and wrong

The finding `graph.image-missing` comes from `🏗️build/🩺️doctor/🔎️probes/🦀️.rs:387-395` (graph partition plus every `essential` one: `rust`, `leases`) and `🧮️analysis/🦀️.rs:364`.

- Right: **native (Rust) readers** of the sealed graph refuse while `r` is missing: `…/📥️opening/🏪️store/🔒️custody/budget.rs:108-110` (`needs_image`) and `:144`.
- Wrong: "nothing can publish a generation". The builder above does not ask for `r`.
- Also misleading: the probe answers `pointer: absent` whenever `r` is missing, so Doctor will still say so after a successful publication.

## 2. Does anything ask before it starts?

For the store it needs, yes: the graph store is opened (steps 1-3) before the first owner is computed, so a machine that cannot create or open `g` fails before the work, not after it. Nothing asks about `r`. The earliest place that could is `withBuilder` (`🕰️host/🟦️.ts:242-247`, before `prepareRebuild`); it knows the root, that the purpose is `build`, and whether the fleet holds a generation.

## 3. The smallest change

**No stop.** A gate on `r` would stop a useful run: this run gives its own caller the graph and publishes it. So the requirement "no fresh graph while nothing can be published" is already met.

What is worth changing is Doctor's sentence (and the probe, so that it reports the real pointer when only `rust` is missing). Proposed detail text:

- EN: "Native readers of the sealed graph need the images of the graph, Rust and lease partitions and stop without an answer while one is missing. A build still computes and publishes a generation as long as the graph and lease images exist. Run the command below once; then the native readers answer."
- DE: "Native Leser des versiegelten Graphen brauchen die Images der Graph-, Rust- und Lease-Partition und enden ohne Antwort, solange eines fehlt. Ein Lauf berechnet und veröffentlicht trotzdem eine Generation, solange die Images für Graph und Leases vorhanden sind. Führen Sie den Befehl unten einmal aus; danach antworten die nativen Leser."

Cost: `📖️rules/🔣️.json` is compiled into the native binary (`🩺️doctor/🦀️.rs:39`, `include_str!`) and the probe is Rust. **"No Rust or native inputs" cannot be kept**; such a stage cannot land now. Contract inputs: not checked.

If the main session wants a gate all the same: reuse `essentialRepositoryCachePartitionsV1` (`…/📦️budget/🟦️.ts:26`), a warning and not a stop, at the place in 2. It is evaluated on every run, so it asks again by itself.

## 4. A worker without an image of `r`

The same: it can publish. A worker without an image of `g` creates one on opening (mode `create`); if that is refused (disk), it fails before computing. No worker was looked at.

## Unsure

- Not observed: no publication has happened yet in this run.
- Which commands are answered by native readers, and what they do on the refusal (fall back or stop), was not traced.
- The native producer (`🕸️graph/🏭️native-producer/seal.rs`) has its own publication; whether it needs `r` was not read. This run does not use it (TypeScript farm in the log), an inference.
- `p` was not proven unneeded line by line.
- **Whether the run will end is a separate question.** Measured: 26 of 6,063 owners about 41 minutes after the start (25 from the fleet, 1 inferred here). Too early and too uneven to extrapolate.
- The Rust placement can be moved by environment (`rustPartitionPlacementV1`); the hub's `.cache/b/r` was judged as the place that is read.
