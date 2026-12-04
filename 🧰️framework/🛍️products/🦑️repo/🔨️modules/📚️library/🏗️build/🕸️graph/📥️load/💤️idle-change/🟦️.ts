import schema from "./🧬️schema/🔣️.json" with {type:"json"};

/** 💤️ Whether a change that made a verified pass stale touches no owner: the moved paths are real (at least one) and neither the owner facts memo nor the taken memo holds a row that names one of them or its listing, so another pass over the owners would answer every owner from memory and produce the graph it already has. Such a read seals on the pass it has (the verdict names the rows that moved later and the next read observes them) instead of repeating the whole inventory and owner walk; this is what makes a stream of edits that no owner reads cost no pass at all. `forgotten` is asked once, only when paths moved, and forgets what it counts.
 * @see ../🧪️tests/🟦️.ts
 * @see ../♻️pass-reuse/🟦️.ts `createPassReuseV1` */
export function idleChangeV1(input:Readonly<{moved:readonly string[];forgotten:(paths:readonly string[])=>number}>):boolean{
  return input.moved.length>0&&input.forgotten(input.moved)===0;
}

/** 💤️ The bilingual line a read reports when it seals on an idle change. */
export function idleChangeTextV1(round:number,moved:number,first:readonly string[]):{en:string;de:string}{
  const values={round,moved,first:first.join(", ")},fill=(template:string)=>template.replace(/\{(\w+)\}/gu,(_,name:string)=>String(values[name as keyof typeof values]));
  return {en:fill(schema.$defs.Texts.const.sealed.en),de:fill(schema.$defs.Texts.const.sealed.de)};
}
