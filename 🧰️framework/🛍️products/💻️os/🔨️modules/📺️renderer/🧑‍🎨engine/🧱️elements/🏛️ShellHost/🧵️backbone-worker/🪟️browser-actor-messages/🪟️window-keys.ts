/** 🪟️ Projects window patch keys from the current shell session and its actual extra instances. */
export function browserActorWindowPatchKeysV1(owner:Readonly<{pluginId:string;instanceId:number;app:Readonly<{id:string;windowKinds:readonly Readonly<{id:string}>[]}>}>,shown:Readonly<{pluginId:string;instanceId:number;app:Readonly<{id:string}>}>|null|undefined,extras:readonly Readonly<{id:string;windowKindId:string}>[]):ReadonlySet<string> {
 const kinds=new Set(owner.app.windowKinds.map(kind=>kind.id));
 if(shown?.instanceId!==owner.instanceId||shown.pluginId!==owner.pluginId||shown.app.id!==owner.app.id)return kinds;
 return new Set([...kinds,...extras.filter(window=>kinds.has(window.windowKindId)).map(window=>window.id)]);
}
