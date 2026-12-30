# Descriptor generation source selection

The direct command `repo --language=en components describe --all --profile prototype --snapshot-sources` prepares component owners on the live tree, captures managed immutable sources, and binds Cargo and emitter freshness to that cut. The product driver still targets the live descriptor pair paths for a direct invocation. It checks emitter freshness against the captured inputs and can rebuild the emitter. This option stabilizes the component driver. It does not avoid the outer target prerequisites, including emitter and native-transpile.

The outer invocation `repo run workspace:components --source=snapshot -- describe …` executes against the held source root. The product driver then targets the held descriptor paths, and `workspace:components` declares an empty output list. The generic snapshot publisher therefore has no declared descriptor pair outputs to promote into the live checkout.

In the direct snapshot-source path, descriptor settlement uses the per-owner write lease and semantic pair publisher. A source change after capture can still leave live descriptor bytes reflecting the captured cut. Acceptance of that route would need a currentness check covering the exact selected component inputs. References are the workspace project declaration, the OS component driver stages at lines 224–253 and 289–309, its component stage at lines 140–151, and the emitter at lines 190–205 and 240–255.

The active standard native generator remains the authority for this attempt.
