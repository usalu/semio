import schema from "./🧬️.json" with {type:"json"};
const policy=schema.definitions.Policy.const;
/** 🎯️ Selects only declared CAD commands which need Hub dependencies before graph discovery. */
export function cadPreGraphDependencyOwnerV1(args:readonly string[],enabled:boolean):string|null{if(args[0]!=="run")return null;const target=args[1];if(target===policy.preflight||enabled&&target===policy.live)return policy.owner;if(!enabled||target!==policy.scenario)return null;const boundary=args.indexOf("--"),tail=boundary<0?[]:args.slice(boundary+1);return tail[0]===policy.backend&&tail[1]===policy.selector&&(tail.length===2||tail.length===3&&/^--reporter=(?:default|basic|dot|verbose)$/u.test(tail[2]!))?policy.owner:null;}
