# Selection outline schema

The missing scene schema is authored at `🧰️framework/🔨️modules/🖱️ui/🎬️scene/🌳️selection-outline/🧬️.json`. The neutral shape follows the existing Canvas2d renderer's validator and Flow's Rust producer: label, hint, domain and granularity, non-negative integer total and offset, rows, nullable adjacent row ids, summary, and one of the mutually exclusive authored-action or selection-route page forms. Optional page labels are nonempty; zero step remains valid because the existing World3D fixture uses it for a non-paged outline.

The actual canvas scene test failed before the file existed (run 20261226T210530427Z-93002-3un5t4). After restoration it passed 5 tests and 30 assertions using Ajv (run 20261226T210645687Z-1374-4y83m5), including the existing Canvas2d and World3D wire fixtures, both page routes, malformed routes, invalid rows, negative totals, and independent scene-lane reconstruction. No full build was started.
