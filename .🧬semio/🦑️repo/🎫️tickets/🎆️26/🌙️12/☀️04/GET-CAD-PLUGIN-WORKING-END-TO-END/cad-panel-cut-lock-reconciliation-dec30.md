# CAD lock reconciliation against the December 30 panel cut

The owner-issued cut `109139e751fe` refreshed Hub and Building. Energy, Structure and Shape already matched the cut byte-for-byte. The comparisons covered 4,728 Hub manifests and 676 Building manifests, including workspace owners used to inherit dependencies. No existing reachable manifest bytes differed between live and frozen. [Pre-change lock and row comparison](/Users/ueli/Documents/semio/.cache/f/runs/20261230T071456921Z-96557-oot6a2/output.log) · [Building input comparison](/Users/ueli/Documents/semio/.cache/f/runs/20261230T071530062Z-4789-zykg3u/output.log) · [Hub input comparison](/Users/ueli/Documents/semio/.cache/f/runs/20261230T071629891Z-19161-hti65r/output.log)

| Package | Dependency changes | Scope |
| --- | --- | --- |
| `semio-framework-3d-brep-representation` | Adds `semio-framework-pack-json` | Hub and Building |
| `semio-s-artifact-lowpoly-lowpoly-editor` | Adds `semio-framework-diagnostic` and `semio-framework-value-derive` | Hub |
| `semio-s-artifact-puzzle-3d-editor` | Adds `semio-s-artifact-puzzle-3d-io` | Hub |
| `semio-hub-acoustic-component` | Removes `semio-framework-job-payload`, `semio-framework-tool-run`, `semio-framework-tool-run-tick-wire`, `semio-plugin-tool-run`, and `semio-s-artifact-stdio-contract` | Hub |

After checking the exact starting hashes and rereading reachable manifest bytes, both locks were replaced atomically with the frozen bytes. Hub now matches `fee84e629aab35daba501fe008b9a9ed8f0b39901b471d52e176a7be9be6bbd9`. Building matches `c95b87527dc1c3b8bf3c3d909d9e72da4c349a1e96ea5b0c3047262fcdc08761`. Package identities and registry records were preserved. Exact Building byte reversal recovered its prior lock. [Building replacement](/Users/ueli/Documents/semio/.cache/f/runs/20261230T071546933Z-8781-oqzcka/output.log) · [Hub replacement](/Users/ueli/Documents/semio/.cache/f/runs/20261230T071714288Z-30024-8wynu2/output.log)

The Acoustic simulation crate points to a workspace manifest absent from both cut and live. Its manifest inherits no values or dependencies, so the static comparison continued for that crate using its declared dependencies and recorded the common missing owner. No source recovery or Cargo build was attempted here. [Acoustic manifest witness](/Users/ueli/Documents/semio/.cache/f/runs/20261230T071617995Z-16123-2izzvi/output.log)
