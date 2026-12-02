# Drawing Export and Rendering Composition

On 2026-12-02, `repo tools exec bun -- test './✏️s/🧪️tests/🏘️plugin-composition/🎨️draw-canvas-svg-agreement/🟦️.ts'` passed: 47 tests, 164,027 assertions, no failures.

This executes the drawing plugin's SVG page writer and the OS canvas scene painter on neutral scene fixtures. Sharp independently rasterizes authored reference SVG and exported SVG, while `@napi-rs/canvas` paints the corresponding scene. Pixel comparisons cover nested opacity, group and leaf blend modes, and repeated frames with camera transforms. It also checks malformed group rejection and validates fixture groups with Ajv. Six additional ownership tests run because the suite imports their test module. This establishes drawing export/render agreement for the covered fixtures, not a rendered interactive editor or persistence workflow.

The native procedural editor integration suite was also attempted with `repo cargo --store=shared --configuration=prototype -- test -p semio-s-artifact-procedural-2d-editor --test editor-routes` in the generation2d workspace. It remained in source snapshot preparation and was cancelled; no procedural result is claimed. No product defect was reproduced.
