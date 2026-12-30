# Certified torus sections

The standalone owner `🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/🖋️drawing/✂️section/🍩️torus/🟦️.ts` accepts the certified torus payload and affine placement. Axial cuts produce an annulus and central meridional cuts produce two independent conic disks. Separated parallel offsets use a projected curvature bound. Connected and tilted sections use the shared `intervals.ts` domain decomposition, conservative projected subdivision and bounded near-endpoint screen boxes; nested loops are triangulated as holes. Invalid transforms, tangent or ambiguous intervals, near-plane crossings and excessive subdivision fall back to mesh sectioning.

The language-neutral fixture and schema in `🍩️torus/🧪️tests` are checked with Ajv. Three.js torus mesh intersections independently check sampled loop points under affine shear, and independent numerical integration checks section area. Tests cover two-component, connected, tilted annular, tangency, outside, and near-clipping cases.

Managed combined Bun run `20261230T081518379Z-67667-sw64kn` passed 14 tests and 8935 assertions, including the registered complete-torus clean-drawing test with its annular, scaled, connected, tilted and perspective cases. Scoped strict TypeScript diagnostics filtered to the authored module and tests: zero in `20261230T081530053Z-72774-ybtzry`. No full build was run.
