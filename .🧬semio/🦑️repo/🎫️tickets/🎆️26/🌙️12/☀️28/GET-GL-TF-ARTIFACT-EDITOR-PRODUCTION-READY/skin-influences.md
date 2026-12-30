# Skinning across multiple glTF joint sets

The native primitive body now sends every paired joint and weight set in vertex order. The viewport applies secondary and later sets to triangles, lines, and points. It normalizes weights across all sets for the draw and uses the same weighted positions for picking. A zero-weight vertex follows its first joint, matching Three.js's normalization behavior. The native body retains the authored weights. The bounds include every positively weighted joint.

The extended shader takes its extra influences from one data texture per source geometry within the rig. The shader does not need additional vertex attributes for later sets. The draw owns the material wrappers and restores source materials on replacement or release. Directional depth and point-light distance materials share the skin texture while shadows are active. A texture larger than the renderer's capacity is rejected explicitly. An alternative draw path for that case remains open.

The original renderer test rejected a vertex with three sets. After the change, 40 adjacent Bun tests passed. The new cases cover exact posed picking, secondary and third-set motion, corner expansion, normalization without changing the transported words, posed bounds, and material and shadow cleanup. TypeScript syntax and two Rust syntax checks passed. The independent glTF Transform check parsed the native fixture and matched every authored joint and weight. Run the full native regression after host admission. See [native transport](skin-influence-transport.md).

Chromium WebGL2 drew the expected poses for triangles, lines, and points. Two geometries shared one compiled triangle program while using different influence textures. The directional shadow moved with its caster. The browser exercised the production material and shadow owner and verified that release restored the source. It did not exercise the packaged native-to-Pages journey or a point-light shadow frame. See [GPU browser verification](skin-gpu-browser.md).


## Point-light and packed journey follow-up

Chromium WebGL2 verified the live point-light shadow depth in the stage-owned distance material. The shadow appeared at columns 142–162, the rest location was clear, and WebGL reported no errors. The ambient-occlusion pass renders the same scene with its installed materials. See [GPU browser verification](skin-gpu-browser.md).

The packed Pages smoke now opens a 2,324-byte GLB, uses its authored orthographic camera, seeks through a translation driven only by the third joint set and checks that the red marker moves. It downloads the model and checks all six joint and weight accessors and the animation output. The fixture passed the Khronos validator and independent glTF Transform inspection. The packaged browser journey still awaits a release candidate.
