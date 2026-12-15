/** 🧭️ What a dependency synchronization asks for: every owner, one owner or a named subset of owners. */
export type SyncSelectionV1=Readonly<{kind:"all"}>|Readonly<{kind:"scope";owner:string}>|Readonly<{kind:"scopes";owners:readonly string[]}>;
/** 🗺️ What the ownership walk of one synchronization admits: every declared scope, or the closure of the requested roots (the root scope and the scopes it provably reaches). */
export type SyncOwnershipSelectionV1=Readonly<{kind:"all"}>|Readonly<{kind:"closure";roots:readonly string[]}>;
const compareBytes=(left:string,right:string):number=>Buffer.compare(Buffer.from(left),Buffer.from(right));

/** 🎯️ Narrows the ownership walk to the scopes a synchronization needs: `all` walks every scope, a named subset walks only the closure of its roots, so a manifest outside that closure is never observed and can neither invalidate nor restart the run. A pure law.
 * @see ./🧪️tests/🔣️.json */
export function syncOwnershipSelectionV1(selection:SyncSelectionV1):SyncOwnershipSelectionV1{
 if(selection.kind==="all")return Object.freeze({kind:"all"});
 const owners=selection.kind==="scope"?[selection.owner]:selection.owners;
 return Object.freeze({kind:"closure",roots:Object.freeze([...new Set(owners.filter(owner=>owner!=="."))].sort(compareBytes))});
}

/** 🥾️ The synchronization `dependencies ensure` runs for a command that declares the dependency scopes it needs: none declared is every owner, otherwise the bootstrap root scope plus the declared owners, one owner as `scope` and several as `scopes`. A pure law.
 * @see ./🧪️tests/🔣️.json */
export function ensureSyncSelectionV1(declared:readonly string[]):SyncSelectionV1{
 if(!declared.length)return Object.freeze({kind:"all"});
 const owners=[...new Set([".",...declared])].sort(compareBytes);
 return owners.length===1?Object.freeze({kind:"scope",owner:owners[0]!}):Object.freeze({kind:"scopes",owners:Object.freeze(owners)});
}

/** 📋️ The owners a synchronization selection names, `undefined` for every owner. */
export const syncSelectionOwnersV1=(selection:SyncSelectionV1):readonly string[]|undefined=>selection.kind==="all"?undefined:selection.kind==="scope"?[selection.owner]:selection.owners;

/** 🔑️ Names the path or fact a retryable failure message blames, `undefined` when it names none: the text between the first `: ` and the next `;` or the end. A pure law.
 * @see ./🧪️tests/🔣️.json */
export function syncFailureChangeKeyV1(message:string):string|undefined{
 const start=message.indexOf(": ");if(start<0)return undefined;
 const rest=message.slice(start+2),end=rest.indexOf(";"),key=(end<0?rest:rest.slice(0,end)).trim();
 return key.length?key:undefined;
}
