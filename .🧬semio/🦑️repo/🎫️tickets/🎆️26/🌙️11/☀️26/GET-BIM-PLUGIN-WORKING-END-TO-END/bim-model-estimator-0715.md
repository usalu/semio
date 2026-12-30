# Cooperative decoded-model estimate

- 🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/📦️model-cache/🧊️estimate/🟦️.ts: 9973c04385a70305d474becf9fc38fa28e47d0c94410c8771a871c1b2cdfeb1f
- 🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/🧪️tests/🧊️estimate/🟦️.test.ts: fa875f13d707a75e24f1b6439cc45600b2044edfa2731c646b2722558c77013f
- 🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/🧪️tests/🧊️estimate/🔣️.json: 0f64453477464f06e6f18ae6123c79e94b065bc7eea9477ee82de72e02ce3d4c
- 🧰️framework/🔨️modules/🖱️ui/🎯️targets/⚛️react/🔌️host-ports/🧪️tests/🧊️estimate/🔣️.schema.json: e4bb5034d98f0e25fe4245f9db72e229690c80c44b84e5cc392efa96920bb4ab

Bun focused run 20261230T071459922Z-47600-w8ynsp passed five tests. Source-only TypeScript check 20261230T071459924Z-47604-a0zpm1 passed. AJV fixture schema validation 20261230T071421026Z-46125-gnenjc passed. The fixture compares against an independent SQLite resource sum.

The estimate counts unique ArrayBuffer backing allocations for geometry attributes, morph attributes, indirect data and instanced attributes; unique texture objects are traversed for image, mipmap and shader uniform data. Image objects without typed data use width × height × depth × 4 as an approximation. It is not a measurement of total JavaScript or GPU memory. The traversal yields and accepts cancellation through Slices, and returns limit + 1 once a counted resource exceeds the limit.
