import{compareCodePointsV1}from"../🧮️fact-codec/🟨️.mjs";

/**
 * 🫧️ The private result of a narrow read that refreshed its stale owners beside a whole read: the manifest `next` is complete (its global fragment, fact index patched with the rows of the owners the read derived and frontier are stored content addressed, like every fragment) and only kept in memory on top of the sealed one, never written, no pointer moves and no journal is touched, so a whole read that publishes meanwhile loses nothing and the facts of an owner that was derived are its own new ones.
 * @see ../🔌️load/🟨️.mjs
 */
export function overlayResultV1({next,current,usable,found,computed,carried,marks,computePhases}){
 return{current:{pointer:{...current.pointer,generation:next.generation},manifest:{...next,built:{kind:"delta",base:usable.generation,dirty:[...next.built.dirty].sort(compareCodePointsV1)}}},built:true,published:false,ephemeral:true,plan:found,computed,phases:{...marks,...Object.fromEntries(Object.entries(computePhases??{}).map(([name,ms])=>["compute."+name,ms]))},carried:carried?.length??0};
}
