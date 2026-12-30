# a2: retained replay parity

Findings and tables: `retained-replay-parity.md`.

## Patches, in this order at the end of stack C (add to `PATCH LIST C` in `generation3d-next/apply-c.sh`)
`2d:c-7-retained-delete-wires`, `2d:c-8-retained-wire-refusals`, `2d:c-9-retained-indexed-generation`, `2d:c-10-retained-number-type`, `2d:c-11-retained-table-refusals`, `2d:c-12-authoring-slider-range`, `2d:c-13-authoring-param-refusals`, `2d:c-14-authoring-variable-ports`

## Laws
- c-7, c-8, c-11: `🔬️retained-source-laws/🪞️replay-parity` (`📁️cases.json`): direct, H and T byte-equal, forward and through the direct inverse.
- c-9, c-10: cases of `🧬️generation/🧵️fold/🔣️.json` (`after2d` where 2D and 3D differ).
- c-12..c-14: cases of `🧫️graph-authoring` (new `expect.held` JSON pointers).
- c-9 also: the existing fold cases `Insert At First Index` / `Insert At Length` expected a selection the 2D direct path does not make.

## Verification
- c-7..c-14 and d2 apply with `patch -F0` over A + B + C on a temporary copy; changed `.rs` files parse with rustfmt; changed JSON parses.
- `apply-c.sh --check` and `apply-d.sh --check` pass; the former does not list the new names yet.
- Not compiled, no test or oracle run. The graphlib oracle models the variable rename; it does not check `held` values.
