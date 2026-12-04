# Menu Command and Committed Descriptor Audit

The schema-first curated vector covers the eleven handoff editor contexts. The ticket-owned `menu-command-descriptor-probe.ts` confirms each exact command call is present in its named current Rust source file, invokes the first-party `verifySemanticDescriptorPairBytesV1` for the committed JSON/pack pair, and searches the exact editor app commands plus mode commands with nonempty English and German native labels. That search follows `AppActionRegistry::get_command`’s app-then-mode lookup. The generated JSON report records every source and descriptor hash. It is an inventory of committed values and textual callsites, not a loaded registry, descriptor freshness result or editor runtime test.

- `s.cad.cad@1/*#editor`: verified pair; all 5 selected IDs have English and German labels.
- `s.dag.dag@1/*#editor`: pair refused; JSON and canonical pack disagree, so registry coverage is unverified.
- `s.flow.flow@1/*#editor`: verified pair; missing IDs: `reorganize`.
- `s.procedural.generation2d@1/*#editor`: verified pair; missing IDs: `reorganize`, `addGeneration`.
- `s.procedural.generation3d@1/*#editor`: verified pair; missing IDs: `reorganize`, `addGeneration`, `removeWidget`, `removeGeneration`, `renameGeneration`, `updateGenerationValues`, `patchFlowWidgets`, `exportDocument`.
- `s.process.process3d@1/*#editor`: verified pair; all 2 selected IDs have English and German labels.
- `s.puzzle.puzzle5d@1/*#editor`: verified pair; all 2 selected IDs have English and German labels.
- `s.trinity.jack@1/*#editor`: pair refused; JSON and canonical pack disagree, so registry coverage is unverified.
- `s.trinity.rewriting@1/*#editor`: pair refused; JSON and canonical pack disagree, so registry coverage is unverified.
- `s.writer.writer@1/*#editor`: pair refused; JSON and canonical pack disagree, so registry coverage is unverified.
- `s.sequence.sequence@1/*#editor`: pair refused; JSON and canonical pack disagree, so registry coverage is unverified.

The four refused pairs are DAG, Trinity, writer and sequence (Trinity contributes two editor rows). After the official descriptor enum normalization, a recursive JSON/decoded-pack comparison found only `/manifest/label` divergence in each: the JSON form has bilingual `native` and `reuse` objects, while the pack contains the corresponding plain English string (`DAG`, `Trinity`, `Writer`, `Sequence`). Their editor command-ID sets agree between the two representations and are empty, so merely re-encoding JSON into a canonical pack would hide the pair mismatch without proving current registrations. The pair validator correctly refuses them.

The component ownership is the respective `semio-hub-<plugin>-component` using `plugin_exports!`; the generated `descriptor_is_fresh` law assembles the actual native plugin, optionally emits its descriptor pair under `SEMIO_DESCRIBE_EMIT_DIR`, then checks freshness against the committed pack. The official refresh direction is `repo run workspace:components describe <plugin-id>`. A graph-free owned alternative is a scoped admitted `repo cargo --store=shared --configuration=prototype -- test --manifest-path 🌎️hub/Cargo.toml -p semio-hub-<plugin>-component --lib descriptor_is_fresh`, with a private emit directory and verified current-source receipt. This still compiles/links the real component and must not run while priority builds are active; no successful producer or safe source-authoritative update was established here, so neither descriptor form was changed.

The probe intentionally returned nonzero because coverage is incomplete. Ajv validated the eleven-case vector and rejected an empty-command mutation; a separate Python JSON oracle independently reproduced the six admitted-pair editor results. No browser, Rust compiler or production descriptor generation ran. The earlier handoff native menu sweep remains incomplete, and this result cannot replace the CAD bilingual pointer evidence or the non-CAD editor runtime/compile sweep.
