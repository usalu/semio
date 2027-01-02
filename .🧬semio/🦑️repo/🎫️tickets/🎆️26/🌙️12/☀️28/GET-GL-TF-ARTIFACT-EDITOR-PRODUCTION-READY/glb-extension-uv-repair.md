# GLB extension texture UV repair

The GLB preview cloned and bound only core texture roles even though the material catalogue also defines physical extension roles. A clearcoat texture selecting `TEXCOORD_4` reached Three's GLTFLoader as `texcoord_4`, but its neutral preview clone had no `uv4` or shader attribute. The language-neutral `extension-uv.json` and GLTFLoader-backed `extension-uv.test.ts` reproduced the missing attribute before the change (run 20270101T052023054Z-74199-k30bir).

`cloneWorldGlbSurface` now applies the existing complete GLB texture role catalogue to texture cloning and color spaces, UV aliases and higher-set shader declarations. The fixture compares channel, UV attribute and color space with GLTFLoader and checks the shader declaration. Focused Vitest passed (run 20270101T052147521Z-48006-uimy5k); the pre-existing GLB material suite passed 22 tests (run 20270101T052133564Z-34996-slf6pf). No real GPU pixel test or broad build was run.
