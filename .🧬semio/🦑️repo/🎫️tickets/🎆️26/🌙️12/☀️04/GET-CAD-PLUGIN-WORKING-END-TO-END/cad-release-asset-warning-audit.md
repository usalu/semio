# CAD release asset warning audit

The CAD React bundle contains both cursor themes in the legacy Pages candidate and in the native publisher rehearsal. Both resolve through the deployed stylesheet. The WGPU warnings concern a different renderer target. These warnings require no asset packaging changes for either inspected bundle.

| Site root | Release | Stylesheet | Light and dark cursor |
| --- | --- | --- | --- |
| `/Users/ueli/.sbc/site-v192r` | `3c5f0a81d422` | `/r/3c5f0a81d422/assets/BhiMOqlu.css` | Both URL targets present and byte-identical to source |
| `/Users/ueli/.sbc/nqual-dec26` | `dedff8a47931` | `/r/dedff8a47931/assets/BhiMOqlu.css` | Both URL targets present and byte-identical to source |

Each root index links to the listed stylesheet. Its two `--cursor-not-allowed` declarations use `/r/<release>/🖼️assets/👆️cursor/🚫️not-allowed/` with `☀️light.svg` and `🌙️dark.svg` respectively. The original unscoped CSS asset path from the Vite warning is absent at the site root. The scoped URLs emitted in its place resolve to 916-byte files and match the authored SVGs under `🧰️framework/🔨️modules/🖼️assets/👆️cursor/🚫️not-allowed/`.

The shared browser UI defines the light and dark variables and applies them to forbidden cursor styles on controls. This audit confirms that the cursor artwork can be loaded. Whether a locked CAD layer specifically requests that cursor is a separate interaction check. [UI theme and cursor selectors](/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🖱️ui/🎨️styling/🖌️ui/🎨️.css:604)

The OS browser builder defaults to React and mounts the frame worker and renderer modules as WGPU-only assets. The browser entry returns through React boot before the WGPU import. The WGPU browser host owns the module, Wasm companion, and frame-worker URLs named by the warnings. Neither inspected release has a frame-worker or WGPU module asset, and its emitted HTML, JavaScript, and CSS do not reference the frame-worker or WGPU resource paths. [Renderer build selection](/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/🟦️.ts:218) · [Browser renderer entry](/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🟦️.ts:63) · [WGPU resource URLs](/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🌐️browser-host/🟦️.ts:47)

Filesystem inspection ran through `repo tools exec python`. Legacy asset, stylesheet, and runtime scans ran as `20261226T165253684Z-33208-3lphox`, `20261226T165341457Z-35711-h41ths`, `20261226T165312196Z-34334-mk2sa5`, and `20261226T165409843Z-37260-4xmm4r`. Portable rehearsal inspection ran as `20261226T165632181Z-44090-tkgm12`.
