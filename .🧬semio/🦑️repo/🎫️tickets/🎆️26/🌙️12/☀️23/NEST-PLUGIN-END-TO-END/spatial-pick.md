# 3D waiting-copy interaction

The catalogue and count now follow the displayed solver candidate. A selected waiting copy beyond the staging limit is rendered and is admitted as a streamed gizmo origin. Empty candidates remain distinct from absent previews. The fixture checks the selected copy and its resulting count.

## Empty live candidate

`Nest3dRunView::displayed_rows` treated an empty live layout as absent and substituted the best layout. The session always supplies a live layout, including an empty one, so this could resurrect best copies in the scene, count, and gesture origins. It now always selects live rows; best remains the acceptance candidate. A shared JSON fixture covers empty live with nonempty best, nonempty live, and both empty. The extracted actual Rust method failed the fixture before the fix and passed afterward using `spatial-displayed-harness.py`; the independent Lodash oracle passed. This focused harness does not compile the full viewer or exercise a live UI. The full repo Rust test remained blocked as recorded in `spatial-bin-projection.md`.
