# 🏃️ Plans from the native graph, opened kind by kind

`13-native-plans.patch`. Written 23 Dec, **not compiled**. It opens nothing: until the schema value names a kind, plans do not look at the private store.

## Rule

- A **kind** is how a target is executed and the first word of its name: `crate:check`, `crate:test`, `crate-script:test`, `wrapped-script:build`, `command:build`, `noop:other`. `selection` stands for which projects, targets and edges exist.
- The opened kinds are `definitions.NativeRuns.const.opened` in the schema of the native producer.
- A plan from a native graph is served only when every planned task is of an opened kind. `run-many`, `affected` and `exec` also need `selection`. `affected` needs every kind of the tree, because an input missing natively would silently leave a project out.
- The shared store is asked first. The private one is asked only when the shared one has no current answer. If that fails too, the caller sees the shared store's answer, as today.
- A run now compares the store as well as the generation number of plan and inputs. Both stores count their generations separately, so equal numbers do not mean the same graph.
- `📊️evidence.json` beside the rule holds the counts of the comparison. A Rust and a TypeScript test fail when an opened kind has a closing target, no target at all, or evidence of other producer rules.

## Comparison

`repo graph --json` has to give both documents: the TypeScript one after its seal, the native one after `repo graph --graph-policy=fresh`. A reader takes the newer of the two stores, so save the first before sealing the second.

```bash
python3 -I compare-graphs.py /Users/ueli/Documents/semio <typescript.json> <native.json> <new result folder>
```

It prints a table per kind and one per difference and producer rule, and writes `differences.jsonl` (every target) and `evidence.json`.

- **Closes a kind:** a target on one side only, more cacheable natively, other outputs, other dependencies, another definition (command, configurations, `metadata.semio`), inputs that are not provably covered.
- **Safe:** more inputs, less caching.
- Inputs are compared after expansion, as the engine expands them. Exact file lists hidden behind `SEMIO_SOURCE_CLOSURE_…` are read from the graph stores, so both must still hold their closure documents. A list that cannot be read counts as not covered.
- It never reads the file tree. A native file list in place of a TypeScript folder pattern therefore counts as not covered, even if it is complete today.

`compare-graphs.test.py` plants 26 cases, at least one of each kind of difference, and holds the expansion and the patterns against the case files of the repository: all pass. On an invented graph of 5,800 projects and 17,400 targets: 2 s when equal, 12 s when every target differs, 166 MB. **Never run on real graphs.**

## To open a kind

1. `cacheable-outputs.patch`, 7d and 13 live and green.
2. Both seals of the same tree, then the comparison.
3. Copy `evidence.json` over `🏃️native-runs/📊️evidence.json`, and write kinds without a closing target into `opened`.

The evidence belongs to one tree and one version of the producer rules. When a rule of the native producer changes, its `rules` number has to go up; the test then fails until the comparison is repeated. A change of the TypeScript producer is not noticed.
