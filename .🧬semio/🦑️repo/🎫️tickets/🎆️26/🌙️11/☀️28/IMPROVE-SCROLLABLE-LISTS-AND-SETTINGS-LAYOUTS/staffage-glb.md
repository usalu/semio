# Staffage GLB download regression

The isolated GLB download scenario passed Khronos validation and loaded all seven material variants in Three.js. Its flow-node assertion failed on `s50-thermal-flow-vapour-0` because it expected unnumbered vapour and fog mesh nodes.

The volume builder puts each puff on a numbered child node under a group for its kind. The existing flow-model scenarios verify this hierarchy and check each puff's position and radius against the Three.js readback. The download scenario now checks numbered stream, vapour and fog mesh nodes, requires stream and vapour geometry for the sample figure, and retains its emitter exclusion. The Gherkin scenario also records the numbered-node contract.

The isolated scenario and all 16 tests in the model downloads suite passed after the change under the Staffage React Vitest configuration. jsdom reported its existing Canvas `getContext` limitation while testing export capability detection.
