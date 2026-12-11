/** 🗜️ Selects only React development component mounts for remote wasm compression. */
export function reactModuleDeliveryV1(command: 'serve'|'build', renderer: string, pluginRoute: string, extensionRoute: string, componentNames: readonly string[], route: string): { readonly remoteWasmGzip: true } | undefined {
 if (command !== 'serve' || renderer !== 'react') return undefined;
 if (route === extensionRoute || componentNames.some(name => route === pluginRoute + '/' + name)) return { remoteWasmGzip: true };
 return undefined;
}
