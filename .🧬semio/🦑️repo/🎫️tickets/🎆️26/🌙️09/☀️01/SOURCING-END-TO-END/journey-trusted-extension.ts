/** 🧩️ Requires exactly the configured Sourcing extensions in a validated Hub index. */
export function trustedSourcingExtensionsV1<T extends Readonly<{pluginId:string;extendsPluginId:string|null;dependencies:readonly string[]}>>(modules:readonly T[],configured:readonly string[]):readonly T[] {
 if(configured.length!==3||new Set(configured).size!==3||configured.some(id=>!id))throw Error("three unique configured Sourcing extensions required");
 return configured.map(id=>{const rows=modules.filter(entry=>entry.pluginId===id);if(rows.length!==1||rows[0]!.extendsPluginId!=="sourcing"||!rows[0]!.dependencies.includes("sourcing"))throw Error(`trusted Sourcing extension ${id} is missing or has the wrong owner`);return rows[0]!;});
}

/** 🔏️ Requires every exact same-generation stored bridge response to match its manifest. */
export async function verifyTrustedBridgeReceiptsV1(expected:readonly Readonly<{pluginId:string;bundleSha256:string;bridgeSha256:string;moduleUrl:string}>[],observed:ReadonlyMap<string,Promise<string>>):Promise<readonly Readonly<{pluginId:string;bundleSha256:string;bridgeSha256:string;moduleUrl:string}>[]> {
 return Promise.all(expected.map(async row=>{const receipt=observed.get(row.pluginId);if(!receipt||await receipt!==row.bridgeSha256)throw Error(`trusted bridge response missing or changed for ${row.pluginId}`);return row;}));
}
