/** 🌊️ Selects the Flow publication only for pane sets that actually contain Flow. */
export function playFlowSelectionV1(targets:readonly Readonly<{variant:string}>[]):Readonly<{flowBrowser?:true}>{return targets.some(target=>target.variant==="flow")?Object.freeze({flowBrowser:true as const}):Object.freeze({});}
