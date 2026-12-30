# Procedural 3D preview orbit

The 3D landing example rotates its existing SVG prism around the vertical axis when the picture is dragged horizontally with a primary mouse or touch pointer. An English/German range control exposes the same bounded -180° to 180° angle to keyboard and assistive-technology users, with localized value text. The 2D drawing, authored geometry sliders and existing preview-only rendering remain in place. The change is confined to the preview subtree; the parent trial and editor-download decisions are unchanged. No runtime library was added.

The neutral orbit fixture initially failed because the operation did not exist (`20261227T071225306Z-1418-fac5j2`). The focused test then passed against Three.js rotations (`20261227T071832225Z-17481-784nio`), including clamped drag values and finite projected faces. A real Chromium fixture passed keyboard, mouse and touch rotation, English/German labels and value text, existing slider presence, geometry-slider extremes and bounded rendered SVG, 2D behavior, and no new network requests after preview mounting (`20261227T071832343Z-17479-723isq`). This is a standalone preview fixture, not a full site or trial end-to-end run.

Scoped `repo limits` reported nothing near or over. Bun syntax-parsed the changed TS/TSX (`20261227T071853526Z-19432-syrrjz`); that is not a typecheck. No native build or Pages write was run.
