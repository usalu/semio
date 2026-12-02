import schema from"./🧬️schema/🔣️.json"with{type:"json"};

/** 🪆️ The declared policy of the nested plan extension.
 * @see ./🧬️schema/🔣️.json */
export const NESTED_EXTENSION_POLICY_V1=Object.freeze(schema.definitions.Policy.const);

export type NestedExtensionPlanV1=Readonly<{kind:"within"|"extend";withinMegabytes:number;extraMegabytes:number;extraMinimumMegabytes:number}>;

/** 🧮️ How a nested plan of `asked` megabytes (at least `minimum`) is charged to a command grant with `free` megabytes left: wholly within the grant when it carries the minimum (all it asks, or what is free), otherwise the free part within the grant and the shortfall to the minimum as the minimum of an extra grant of the machine that asks for the rest of what the plan wants.
 * @see ./🧪️tests/🟦️.ts */
export function nestedExtensionPlanV1(input:Readonly<{asked:number;minimum:number;free:number}>):NestedExtensionPlanV1{
 const asked=Math.max(0,Math.ceil(input.asked)),minimum=Math.min(asked,Math.max(0,Math.ceil(input.minimum))),free=Math.max(0,Math.floor(input.free));
 return free>=minimum?Object.freeze({kind:"within",withinMegabytes:Math.min(asked,free),extraMegabytes:0,extraMinimumMegabytes:0}):Object.freeze({kind:"extend",withinMegabytes:free,extraMegabytes:asked-free,extraMinimumMegabytes:minimum-free});
}
