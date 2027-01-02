/** 🚧️ The most UTF-8 bytes of one imported or pasted content that fit the default command wire of a program
 * (`RUNTIME_COMMAND_WIRE_MAXIMUM`, 65 536 bytes) beside its other arguments: a file of about 48 KB as a data URL. */
export const COMMAND_WIRE_CONTENT_BYTES = 64_000;

/** 🎚️ The programs whose command bridge declares a larger wire for their own imports. */
const OWN_COMMAND_WIRE_PROGRAMS: ReadonlySet<string> = new Set(["raster", "flow", "block", "animate"]);

/** 🎯️ The single import actions with a larger wire of their own, in programs whose other apps keep the default one. */
const OWN_COMMAND_WIRE_ACTIONS: ReadonlySet<string> = new Set(["stdio-mesh/gltfImportFiles", "gis/importElevationGridFile", "gis/importMapFileContent", "gis/importTerrainFile", "lowpoly/importMeshFile", "lowpoly/importPaintTexture", "shooting/importAsset", "shooting/replaceAsset"]);

/** 📝️ The most markup bytes dropped or pasted files may become as text of one command, leaving room for the escaping of its arguments;
 * a larger file takes its own file route. Unbounded for a program with its own command wire. */
export function commandWireMarkupBytesV1(pluginId: string): number {
  return OWN_COMMAND_WIRE_PROGRAMS.has(pluginId) ? Number.POSITIVE_INFINITY : COMMAND_WIRE_CONTENT_BYTES - 8_000;
}

/** ⛔️ Whether sending this content to the program as one command would exceed the command wire of the program or of the named import action. */
export function exceedsCommandWireV1(pluginId: string, content: string, action?: string): boolean {
  return !OWN_COMMAND_WIRE_PROGRAMS.has(pluginId) && !OWN_COMMAND_WIRE_ACTIONS.has(`${pluginId}/${action}`) && (content.length > COMMAND_WIRE_CONTENT_BYTES || new TextEncoder().encode(content).length > COMMAND_WIRE_CONTENT_BYTES);
}

