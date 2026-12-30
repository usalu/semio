# 🖼️ Photo and camera visibility

The Model window now exposes separate Photos and Cameras layer controls in English and German. The current frame’s recovered camera supplies the image plane; the shared time cursor keeps it synchronized with the selection, and the existing 3D pick handler maps the plane back to that camera. Either layer can be turned on independently, or both can be shown. As with other evidence layers, each defaults to visible before a mesh exists and hidden after one exists. Changes are mirrored in the live checkout and the component build snapshot at `~/.rb/rc-bdc1`.

The four explicit visibility combinations are recorded in the language-neutral JSON fixture and exercised by the Rust layer-control test using serde_json. The focused repo test never started in two attempts. On the second attempt the Cargo admission check reported a source identity change even though the result reported all 397 files unchanged. Blocker g1-m01-138 records this infrastructure defect; g1-m01-137 records a capacity wait. Browser verification against a rebuilt component is still required.

The current plane is the selected frame only, not a simultaneous image plane for every recovered pose. Camera position estimation remains the reconstruction engine’s responsibility; this change adds no manual pose editing.
