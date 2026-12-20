import type {GenerationGraphPolicyV1} from "../🟨️.mjs";
/** 🚦️ Reads the graph policy from `--graph-policy fresh|current` (before `--`) or the environment; returns the policy, whether anything chose it and the remaining arguments. */
export function extractGraphPolicyV1(args:readonly string[],environment:Readonly<Record<string,string|undefined>>):{policy:GenerationGraphPolicyV1;explicit:boolean;args:string[]};
