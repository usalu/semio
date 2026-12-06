/** 📍️ Identifies the authored renderer owner for a prepared Cargo batch. */
export const WGPU_RENDERER = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu";
/** 🧬️ Selects the exact renderer package for a prepared Cargo batch. */
export function preparedWgpuCargoSelectionV1():Readonly<{manifest:string;packages:readonly string[]}>{
 return Object.freeze({manifest:WGPU_RENDERER+"/🧩️component/📦️packages/🦀️rust/Cargo.toml",packages:Object.freeze(["semio-renderer-wgpu-component"])});
}
