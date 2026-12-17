# Public Brush Softness Browser Check

On 2026-12-13, run `20261213T064155358Z-29004-7a8r0s` passed against the existing 6170 React shell and guest. The opt-in ticket workflow is `RASTER_CHECK_BRUSH_SOFTNESS=1 RASTER_WORKFLOW_IMPORT_SIZE=32` with a headed browser. It imports a 32 × 32 opaque PNG of `[23,120,80,255]`, selects the Brush with the public keyboard shortcut, and uses the public Tool controls to set Size 24, Hardness 0, and Opacity 0.5. A single pointer click produces the stroke. The existing diagnostic route observes the dispatched point and brush parameters solely to map the screen pointer to layer pixels; it does not change the stroke.

A neutral calculation from the pixel-center distance and linear radial falloff chooses three layer samples. Expected and exported values matched exactly:

| Local pixel | Coverage byte | Expected and actual RGBA |
| --- | ---: | --- |
| (15, 1), near center | 242 | `[31,120,146,255]` |
| (10, 3), falloff | 128 | `[27,120,115,255]` |
| (0, 0), unaffected | 0 | `[23,120,80,255]` |

The complete decoded PNG after Undo equaled the original, and after Redo equaled the painted PNG. The original and Undo PNG SHA-256 was `09eccc0527e5d7cb16b31b54f0b593fd06908e9eecc65f249f4c6e0ab5bfe6ce`; painted and Redo SHA-256 was `32700497919adf584958f690e696b9869f34ae9142397eede7e8b295ec9e28e0`. The test samples three locations; it does not assert every painted pixel against the neutral model.
