import { join } from "node:path";

/** 📍️ Identifies the authored renderer owner for a prepared Cargo batch. */
export const WGPU_RENDERER = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu";
/** 🧬️ Selects the exact renderer package for a prepared Cargo batch. */
export function preparedWgpuCargoSelectionV1():Readonly<{manifest:string;packages:readonly string[]}>{
 return Object.freeze({manifest:WGPU_RENDERER+"/🧩️component/📦️packages/🦀️rust/Cargo.toml",packages:Object.freeze(["semio-renderer-wgpu-component"])});
}

/** 🧰️ Selects the same renderer package for an ordinary playground source capture. */
export function runSourceWgpuCargoSelectionV1(workspace:string):Readonly<{manifest:string;arguments:readonly string[]}>{
 const {manifest,packages}=preparedWgpuCargoSelectionV1();
 return Object.freeze({manifest:join(workspace,manifest),arguments:Object.freeze(packages.flatMap(name=>["--package",name]))});
}
