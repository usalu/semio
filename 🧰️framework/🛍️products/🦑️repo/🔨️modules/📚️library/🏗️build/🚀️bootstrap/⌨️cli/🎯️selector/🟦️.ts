import schema from "../🧬️schema/🔣️.json" with {type:"json"};

/** 🎯️ Selects the single fixed argument vector of automatic Rust reclaim. */
export function isExactAutomaticRustReclaimV1(args:readonly string[]):boolean{const expected=schema.$defs.Protocol.const.automaticRustReclaim;return args.length===expected.length&&args.every((value,index)=>value===expected[index]);}

/** 🪪️ Selects the exact issued repository request including its launcher. */
export function isRustReclaimOriginalSelectionV1(selection:unknown):boolean{return Array.isArray(selection)&&selection[0]==="repo"&&isExactAutomaticRustReclaimV1(selection.slice(1));}
