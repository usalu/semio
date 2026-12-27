type Entry = Readonly<{pluginId:string; tags?:readonly string[]; wasmOut:string; role:"plugin"|"extension"; capabilities:readonly string[]; extends?:string; dependsOn:readonly string[]; contributes:readonly string[]; consumes:readonly string[]; activationEvents:readonly string[]}>;
type Playground = Readonly<{variant:string; pluginId:string; aliases:readonly string[]; app?:string}>;
type Session = Readonly<{variant:string; registryPluginId:string; defaultAppId?:string; hostMode:boolean; plugins:readonly Readonly<{pluginId:string; moduleUrl:string; contributes:readonly string[]; consumes:readonly string[]; activationEvents:readonly string[]; dependencies:readonly Readonly<{pluginId:string}>[]}>[]}>;
const same = (left:readonly string[],right:readonly string[]) => JSON.stringify(left) === JSON.stringify(right);

/** 🪶️ Programs the XLSX editor runs without: a prepared session may leave them out, as the published site does. */
export const OPTIONAL_XLSX_PROGRAMS: readonly string[] = ["stdio"];

/** 📕️ Projects the receipted app-scoped session and its captured catalog into browser boot rows. */
export function preparedXlsxBootCatalogV1(entriesInput:unknown, playgroundsInput:unknown, sessionInput:unknown, variant:string, baseUrl:string) {
  if (!Array.isArray(entriesInput) || !Array.isArray(playgroundsInput) || !sessionInput || typeof sessionInput !== "object") throw Error("Prepared XLSX session sources required");
  const entries = entriesInput as Entry[], playgrounds = playgroundsInput as Playground[], session = sessionInput as Session;
  if (!Array.isArray(session.plugins)) throw Error("Prepared XLSX session plugins required");
  const matches = playgrounds.filter(row => row.variant === variant);
  if (matches.length !== 1 || session.variant !== variant || session.hostMode || session.registryPluginId !== matches[0]!.pluginId || session.defaultAppId !== matches[0]!.app || !session.defaultAppId) throw Error("Exact prepared XLSX app session required");
  const byId = new Map(entries.map(row => [row.pluginId,row]));
  if (byId.size !== entries.length || new Set(session.plugins.map(row=>row.pluginId)).size !== session.plugins.length || !session.plugins.some(row=>row.pluginId===session.registryPluginId)) throw Error("Unique prepared session owners required");
  const held = new Set(session.plugins.map(row=>row.pluginId));
  const targets = session.plugins.map(item => {
    const row=byId.get(item.pluginId), dependencies=item.dependencies.map(value=>value.pluginId);
    const required=row?.dependsOn.filter(id=>held.has(id)||!OPTIONAL_XLSX_PROGRAMS.includes(id));
    if (!row || !same(required!,dependencies) || !same(row.contributes,item.contributes) || !same(row.consumes,item.consumes) || !same(row.activationEvents,item.activationEvents)) throw Error("Prepared session and descriptor differ");
    return {pluginId:row.pluginId,...row.tags===undefined?{}:{tags:row.tags},wasmOut:row.wasmOut,role:row.role,capabilities:row.capabilities,...row.extends===undefined?{}:{extends:row.extends},dependsOn:required!,contributes:row.contributes,consumes:row.consumes,activationEvents:row.activationEvents,moduleUrl:new URL(item.moduleUrl,baseUrl).href};
  });
  const {pluginId, aliases, app} = matches[0]!;
  const playground: Playground = {variant, pluginId, aliases, ...app === undefined ? {} : {app}};
  return {version:1 as const,targets,hosts:[],playgrounds:[playground]};
}
