# Generation 2D Demo operator defaults

Demo parses through the procedural snapshot DSL. The shared widget decoder builds each neuron’s parameter dictionary from the authored rows. The editor’s widget descriptor copies each declared default into that same dictionary. Draw declares four rectangle defaults and five stroke defaults, and its required drawing pin supplies no default.

The authored Demo now stores all nine defaults as typed number dictionaries, with the nested DSL list and block spelling from the native record decoder. The Width slider still starts at 30 and drives the rectangle width through the existing synapse. The parameter retains its declared value of 10 for when that connection is absent.

The retained Python/SQLite check matches authored rows to Draw’s declarations. Before the edit it reported all nine missing in run `20261215T231537180Z-21560-vynj57`. After the edit, run `20261215T231558204Z-21825-qt4ksa` found all nine equal and confirmed the Width synapse.

The native `generation2d-example-export` target remains the verification for the exact DSL parser, live drawing evaluation and four page exporters. The active playground build had captured its source before the Demo edit. Its immutable source still contains the original asset, so the 2D product proof needs a matching current receipt.

The managed Node syntax check passed for [the bilingual browser probe](g2d-edit-history-probe.ts) in run `20261215T232057751Z-26343-7x9klx`. It requires the Demo picker and visible preview canvas, expects Width 30 → 31 → 30 → 31, and checks for browser and transport errors. The service on port 6025 was unavailable during this check.

After the native installer succeeds, run the exact composition target through the repository: 

```sh
SEMIO_LANGUAGE=en repo cargo --store=shared --configuration=prototype --parallelism=1 -- test --locked --manifest-path "✏️s/🧑‍💻dev/🧩️composition/Cargo.toml" --test generation2d-example-export
```

The smaller direct parser target is package `semio-s-artifact-procedural-2d-io-text` in the Generation 2D artifact workspace. Its exact test filter `dsl_round_trip_example_fixture` parses the authored Demo with the production DSL decoder and runs both DSL and pack round trips.

The native round-trip attempt entered Cargo ingress after repo installation. Its standard 3584 MiB booking remained queued beside the active descriptor compiler. The waiting request was canceled and the same test retried through the official `repo capacity run --memory=1024 --jobs=1` wrapper, which preserves the native Cargo broker’s normal unit-growth admission.

The native neural engine’s `unwired_params` filters a stored literal when an incoming edge specifies the same nonempty destination port. The budgeted evaluator applies the same target-ID and port rule. Demo’s `slider@number -> rect@width` connection therefore supplies the edited value during evaluation. The existing Flow precedence law compares a connected value of 3 with a stored value of 0.

## Native round trip

Run `20261216T011809897Z-3615-awjpsn` reached the real snapshot parser and failed with `expected LBrace, found Ident 'x'` at parser line 27. The reported default fixture is this Demo asset. The parser drops its envelope line, so the diagnostic identifies physical line 28, the layout map. The Demo used `outline=x=240 y=-40`; the map’s position values are structured records and the neighboring Flow fixtures spell them `outline={x=240 y=-40}`. All four Demo positions now use that same form with their original coordinates. It is the only Generation 2D asset with a layout block.

The exact native round-trip test was restarted in `20261216T014150335Z-33760-5l43op`. It must confirm parsing, serialization, and pack equivalence through the current code.

The independent SQLite default and wiring check passed again after the layout edit in run `20261216T014451528Z-36375-22jcmq`. All nine Draw values and the Width-to-rectangle synapse remain intact.

Run `20261216T014150335Z-33760-5l43op` passed the production Demo parse and both native round trips after the layout edit. Running the same compiled harness through repo produced four passing DSL round-trip cases in `20261216T020020988Z-49629-80porh`.

An extra full-harness run outside Cargo initially hit the host’s default thread stack in the async command-envelope law. The Cargo configuration and native repo policy explicitly allocate a larger test stack. With the configured stack the command-envelope law passed. The full harness then found two stale missing-field message assertions, with twelve cases passing. Repeating the two failures at the repo native default of 128 MiB returned precise `camera` and `schema` diagnostics in run `20261216T020127947Z-50954-begz0c`. Both tests now check the parser’s `InvalidValue` kind and the exact missing field. The revised full harness still needs a managed retest.

The separate native composition exporter was started in run `20261216T020006553Z-49442-3v76jf`. It evaluates the linked drawing and checks the four page export formats.

The full revised native text suite started under the managed Cargo test policy in run `20261216T020952506Z-59153-hglvl9`, after capacity reported normal pressure and 2,509 MiB spare.

Current composition run `20261216T034434276Z-45681-n3unq1` passed the two Generation 2D default and page-export laws. The full revised text crate now runs through the installed native repo dispatcher in an isolated Cargo store as `20261216T050504274Z-47848-yhsh77`, separate from the shared Generation 3D rebuild.

Run `20261216T050504274Z-47848-yhsh77` passed all 14 cases in the full managed native text suite, including the bundled Demo round trip and both updated missing-field diagnostic assertions. The independent page-export laws passed in run `20261216T034434276Z-45681-n3unq1` for SVG, DXF, PNG, and PDF. Browser interaction with this updated Demo remains unverified.
