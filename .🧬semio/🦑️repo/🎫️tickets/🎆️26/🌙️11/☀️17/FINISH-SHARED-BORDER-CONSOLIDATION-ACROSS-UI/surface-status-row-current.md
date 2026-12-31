# Native surface status rows

The WGPU World3d compute and graph evaluation overlays put their status and action cells on the same row. The status cell reserves action space before laying out its label. Its trailing edge meets the action's leading edge, which paints the seam. The action's painted rectangle and hit target stay within the space reserved by the same layout. A narrow action uses its icon and retains the localized accessibility name.

The row still uses its surface's safe area to clear a floating panel. The existing browser World3d status rail already uses the shared border row.

## Verification

- The portable fixture exercises English and German graph and World3d rows at 120 px and 640 px, including a World3d row beside a 360 px floating panel and a status without an action.
- The production Rust safe-area and cell geometry matched SQLite on all six rows. Rust parsed the seven affected sources. The mounted chrome integration tests consume the same fixture.
- [Portable fixture](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🧪️tests/🔬️wgpu-shell-chrome-parity/🛟️safe-area-and-incoming-layout/surface-status-row.json)
- [Extracted Rust and SQLite verifier](verify-surface-status-row.py)

The mounted native chrome suite has not run. Native dependency compilation terminated under host pressure and the remote fleet held the test operation at admission.
