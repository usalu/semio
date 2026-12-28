# 🎞️ rig-host lane (then owner of `H`)

## Changed
- `H/🎞️rig/**`: lane reading, sampling, pose, transport, stage (GPU skinning, morphs, lights, camera view, gumball hidden while playing), drawn scene, transport bar, en/de labels, fixture, tests.
- `H/🖼️picture`: PNG export through `environmentJson.pictureRequest` (see `🧾️requests.md`).
- `record.material` and `record.mode` applied; animated instances never batched; selection fit and marquee use the drawn boxes.
- Review fixes: view-shading materials are per renderer (a section clip reached other surfaces); tint and overlay children of morph meshes bind morph targets (the renderer would have thrown).
- Story `H/📖️stories`: `GltfViewport` with `🎬️gltf-scene.ts`.
- Outside `H`: one re-export line in `@semio-tech/ui-react` `🗿️framework-exports` (`Bone`, `DirectionalLight`, `PointLight`, `Skeleton`, `SkinnedMesh`, `SpotLight`).

## Verified (`repo test-file <path>`)
`🎞️rig/🧪️tests`: lane 12, transport 5, pose 6, stage 6, drawn 2. `H/🧪️tests`: picture 3, mesh-record 2. All pass, 0 fail.

## Open
- Typecheck: `repo run @semio-tech/framework-renderer-react:typecheck` exit 75, project graph unreadable (missing mp4 `📱️phone-video` fixture, not this lane). No type check ran.
- Not run: existing renderer vitest suites, story, any browser check (transport bar layout at 360 px, screen reader, GPU skinning, camera view, PNG download).
- Review of the renderer files did not cover leaks by measurement; reading only.

## Round 2 (26 Dec)

Added: the twelve extension texture members and three coefficients; `environmentJson.variant`; `scene-image:` sources for `image` nodes (`🗣️Interpreter/🔤️display-views`, outside `H`).

### Speed at 1,000,000 triangles and 10,000 instances (read, not measured)

Fixed:
- The stage walked every instance root each draw; it now keeps an index, rebuilt only when a container below the instance group gains or loses a child. Per draw it visits animated, skinned and morphed instances only.
- While playing, the gumball search walked the instance group; it is skipped now.
- Marquee searched the whole scene for posed instances; the stage keeps the set.
- Joint boxes and morph reach were measured per instance; now once per geometry.
- Batched instances were raycast one by one; now through a hierarchy, rebuilt when the instance buffer changes.
- Skinned and morphed geometry over 100,000 triangles was walked on every hover; now a hierarchy over the held pose, and only the posed box while playing.
- Selection fit read every vertex of every instance; above 2,000,000 vertices it reads each mesh's box once.

Left:
- Animated instances are never batched: thousands of them mean one React node and one draw call each, and R3F raycasts them one by one. Instanced posing would fix it.
- Detailed (not batched) instances are tested one by one by R3F per hover.
- The first hover on a large static surface builds its hierarchy synchronously; the first hover on a held large pose also copies its positions once.
- A playing clip costs one pass over all rig nodes per tick; a scene change costs one pass over all instances.
- `data-instances-json` and `data-meshes-json` put the scene strings into the DOM on each change (not per frame).

### Verified, round 2 (`repo test-file`, all 0 fail)
raycast 2, extension-textures 4, variants 2, scene-images 1, stage 6, drawn 2, view-fit 5, mesh-record 2. No type check, no renderer vitest suites, nothing seen in a browser.
