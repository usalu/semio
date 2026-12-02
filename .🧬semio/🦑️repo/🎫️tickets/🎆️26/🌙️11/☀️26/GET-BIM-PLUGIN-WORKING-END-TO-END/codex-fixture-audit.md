# 🧪 BIM Fixture Audit

## Mutation fixture structural check

On 2026-11-30, native Python parsed 207 mutation fixture leaves and 1576 case directories; 925 before/after pairs compare equal as JSON values. Missing quintet members or corresponding mutation schema: 0. Invalid JSON among those files: 0.

This checks presence and JSON syntax only. It does not execute mutations, validate JSON Schema, prove inverse laws, or assert unchanged cases are appropriate.

## Independent oracles

Standalone Python oracles cover mutation (jsonpatch, deepdiff, jsonschema), IFC (IfcOpenShell), gbXML (lxml, shapely, numpy), and SVG (lxml, shapely). They inspect committed fixtures rather than freshly generated production outputs; commands are documented in their source. The initially selected repository-managed Python was unprovisioned and the native system Python lacked these libraries. The later isolated Python 3.12 runs are recorded below.

## Remaining integration coverage

The existing readiness report identifies guest component build, plugin and stdio tests, browser editor/viewer checks, and Rust workspace lifecycle tests as end-to-end gates. This structural check cannot replace those gates.

## Independent oracle execution

Pinned direct dependencies installed into a temporary ticket virtual environment using the existing Python 3.12 interpreter; no global packages changed. Checks run sequentially against committed fixtures.

### mutation

exit 0 in 11.2s.

```text
jsonpatch 1.33, deepdiff 9.1.0, jsonschema: 1576 quintet(s), oracle agrees
```

### IFC 2x3

exit 1 in 4.5s.

```text
Traceback (most recent call last):
  File "/Users/ueli/Documents/semio/✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🏗️export-bim-1-ifc/🐍️.py", line 343, in <module>
    sys.exit(main(sys.argv[1:]))
             ^^^^^^^^^^^^^^^^^^
  File "/Users/ueli/Documents/semio/✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🏗️export-bim-1-ifc/🐍️.py", line 325, in main
    ifcopenshell.validate.validate(model, log, express_rules=True)
  File "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END/🗑️generated/codex-oracle-env/lib/python3.12/site-packages/ifcopenshell/validate.py", line 615, in validate
    ifcopenshell.express.rule_executor.run(f, logger)
  File "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END/🗑️generated/codex-oracle-env/lib/python3.12/site-packages/ifcopenshell/express/rule_executor.py", line 67, in run
    from _pytest import assertion
ModuleNotFoundError: No module named '_pytest'
```

### IFC4

exit 1 in 0.3s.

```text
Traceback (most recent call last):
  File "/Users/ueli/Documents/semio/✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🏢️export-bim-1-ifc4/🐍️.py", line 654, in <module>
    sys.exit(main(sys.argv[1:]))
             ^^^^^^^^^^^^^^^^^^
  File "/Users/ueli/Documents/semio/✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🏢️export-bim-1-ifc4/🐍️.py", line 635, in main
    folder = case_folder(root, case)
             ^^^^^^^^^^^^^^^^^^^^^^^
  File "/Users/ueli/Documents/semio/✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🏢️export-bim-1-ifc4/🐍️.py", line 432, in case_folder
    return child(child(root, FIXTURES), case)
                 ^^^^^^^^^^^^^^^^^^^^^
  File "/Users/ueli/Documents/semio/✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🏢️export-bim-1-ifc4/🐍️.py", line 416, in child
    for entry in Path(parent).iterdir():
                 ^^^^^^^^^^^^^^^^^^^^^^
  File "/Users/ueli/Documents/semio/.cache/b/t/m/python/interpreters/cpython-3.12.13-macos-aarch64-none/lib/python3.12/pathlib.py", line 1056, in iterdir
    for name in os.listdir(self):
                ^^^^^^^^^^^^^^^^
FileNotFoundError: [Errno 2] No such file or directory: '✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧩️ifc4'
```

### gbXML

exit 1 in 1.8s.

```text
[FAIL] 🏠️house: the committed table differs from the measurement of the committed file
check: 1 problem(s) (lxml (6, 1, 3, 0), shapely 2.1.2, numpy 2.5.0, gbXML 7.03 XSD)
```

### SVG

exit 0 in 0.1s.

```text
check: oracle agrees (lxml (6, 1, 3, 0), shapely 2.1.2)
```

### IFC 2x3 retry

exit 1 in 8.9s.

```text
Traceback (most recent call last):
  File "/Users/ueli/Documents/semio/✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🏗️export-bim-1-ifc/🐍️.py", line 343, in <module>
    sys.exit(main(sys.argv[1:]))
             ^^^^^^^^^^^^^^^^^^
  File "/Users/ueli/Documents/semio/✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🏗️export-bim-1-ifc/🐍️.py", line 323, in main
    problems += ["%s: %s" % (name, problem) for problem in audit(model, snapshot, table, committed)]
                                                           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  File "/Users/ueli/Documents/semio/✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🏗️export-bim-1-ifc/🐍️.py", line 236, in audit
    problems += component_problems(model, snapshot)
                ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  File "/Users/ueli/Documents/semio/✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🏗️export-bim-1-ifc/🪑️components/🐍️.py", line 204, in component_problems
    boxes, issues = family_solids(snapshot, tag)
                    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  File "/Users/ueli/Documents/semio/✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🏗️export-bim-1-ifc/🪑️components/🐍️.py", line 111, in family_solids
    family = families_oracle().family_row(adjusted, component["family"])
             ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  File "/Users/ueli/Documents/semio/✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧬️infer-bim-1-families/🐍️.py", line 559, in family_row
    stored, env, names, issues = resolve_parameters(snapshot, family_id)
                                 ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  File "/Users/ueli/Documents/semio/✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧬️infer-bim-1-families/🐍️.py", line 273, in resolve_parameters
    oracle = expression_oracle()
             ^^^^^^^^^^^^^^^^^^^
  File "/Users/ueli/Documents/semio/✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧬️infer-bim-1-families/🐍️.py", line 64, in expression_oracle
    spec.loader.exec_module(loaded)
  File "<frozen importlib._bootstrap_external>", line 999, in exec_module
  File "<frozen importlib._bootstrap>", line 488, in _call_with_frames_removed
  File "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🧮️expression/🧪️tests/📜️conformance/🐍️.py", line 15, in <module>
    import networkx as nx
ModuleNotFoundError: No module named 'networkx'
```

### IFC4 corrected retry

exit 0 in 25.4s.

```text
check: oracle agrees (ifcopenshell 0.8.4.post1)
```

### IFC 2x3 final retry

exit 0 in 13.3s.

```text
check: oracle agrees (ifcopenshell 0.8.4.post1)

```

### gbXML house diagnosis

The committed XML measures `Flat Roof 39 U=0.137029013` for `sp-u3/c2`; the committed measure table still says `Timber Floor 30 U=0.172760755`. XML contains 23 layers and materials; table records 21 each. Independent ISO resistance calculation `1/(0.01/0.17+0.2/0.035+0.18/0.13+0.14)` equals 0.137029012593914, corroborating the corrected XML and fix3b analysis. This is a stale measure table for the committed XML; current Rust exporter output remains unverified.

## Stdio BIM and mutation bridge audit

- `@semio-tech/stdio-bim-plugin:test` routes to native Cargo package `semio-hub-stdio-bim`, whose explicit integration test binaries are `registered_surfaces` and `ifc_round_trip`. The former compares assembled app registrations, roles, hosted kinds and activation events with the committed descriptor; the latter decodes and re-encodes three buildingSMART IFC4 samples, checks entity counts, stable round trips and IFC2X3 rejection. Neither test source reads a WASM component. The project's preparation step is owned by the stdio composition, so the full neutral target may still trigger build graph dependencies; no full target was run here.
- `@semio-tech/bim-plugin:test` explicitly calls `requireBimGuest` before running native packages `semio-hub-bim` and `semio-hub-bim-component`; the committed-descriptor native smoke law requires `SEMIO_BIM_GUEST_COMPONENT` and instantiates it in Wasmtime, opens both applications and exercises ReadConfig. Surface laws inspect the native assembly without WASM, but the normal package target gates the entire suite on it. `guest-instance-check` separately needs the built guest and Chromium playground.
- The bridge has independent Cargo workspace/binary `semio-bim-mutation-bridge`; its TS `list-mutations` entry invokes that binary through the test inventory runner. Source accepts `list-mutations s.bim.model 1 any` for document dispatch only, filters editor/viewer state lanes, reads production mutation descriptors, and returns inventory JSON; it has no WASM dependency in its manifest or code. It can incur a substantial native compile when no built bridge is available; none was started.
- Cheap independent Python checks passed: stdio committed descriptor has 14 apps, covering seven dialects each with exactly one correctly named editor and viewer; all three official IFC4 sample file sizes match their committed contract. This checks only static data, not Rust plugin assembly or IFC codec behavior.

No new product defect was established by this inspection.

## Lease triage

`repo leases status --json` at timestamp 1796086636695 reported no waiters or deadlock cycles. The eight graph order violations were historical, all from PID 19570 at 1795755886106–6173, roughly 3.8 days earlier, and each reports `enforced:false`. They are not evidence of a current violation by the BIM dev process (PID 8412) or targeted Cargo process (PID 14513). At that snapshot both reported progressing in `cargo:artifact-plan` and `cargo:planning-capture`; the graph service had acquired admission and a slice worker held a graph shard. Earlier a graph-plan request was waiting for capacity. The current record does not justify changing lease ordering for the active task; investigate historical producer separately if recurring evidence appears.
