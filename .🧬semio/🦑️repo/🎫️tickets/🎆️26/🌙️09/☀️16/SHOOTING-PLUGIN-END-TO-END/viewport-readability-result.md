# 3D view readability, panel flash, Window Options, save band (2026-12-28)

## A. Black silhouette
Cause: the GLB material is only `baseColorFactor [0,0,0,1]`; glTF defaults make it a rough black metal. A metal has no diffuse reflection and the scene light rig has no image light, so sun and ambient show nothing.

Fix:
- A material with no authored appearance (default metalness and roughness, pure white or pure black, opaque, untextured, not emissive, no vertex colours) is drawn with the neutral model surface. React: `World3dHost/🧩️glb-surface/🎨️material/🟦️.ts`. WGPU: `SceneAuthoredMaterial3d::or_neutral`.
- Authored metals (metalness >= 0.5), including colours without `metallicFactor`, get a neutral prefiltered environment while the scene has no image light. WGPU ignores metalness in its shading of colour, so no change there.

## B. Catalogue rows vanishing
Not reproduced on the published build: MutationObserver on row text and visibility over repeated Sun toggles, at 1400x900 and at 1600x1000 with 4x CPU throttling, default and hexagonal examples. No change made.

## C. Window Options
- Panel does grow to the window height; when it is capped (1280x720) the expanded rows sit below the fold with a hidden scrollbar. Now an opened group scrolls into view.
- Group labels did not toggle, only the 14 px chevron. Now both do.
- The chevron and guide lines used the 24 px tree row centre in 14 px rows, overflowing the last row by 7 px. Now centred.

## D. Save band
Cause: the band rendered nothing until a document existed or was edited. It is now there from the first paint. On phones it is one row (state and a menu button with the actions); warnings still wrap.

## Unverified
- No build of the site with these changes: no visual check of A, C, D in the browser.
- No Rust compiled or run.
- No typecheck (coordinator runs a combined one).
- Fleet run not usable (replica had published no cut; worker lacked new files), tests ran locally.
