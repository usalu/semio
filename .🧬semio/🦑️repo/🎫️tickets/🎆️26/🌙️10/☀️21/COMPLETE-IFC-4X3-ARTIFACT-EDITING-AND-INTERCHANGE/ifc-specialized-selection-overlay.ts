import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {dirname,resolve} from "node:path";
import {plugin} from "bun";

export const app=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/app.ts");
export const preimage="0e7a383b3e131cad942a0a21d8bd2056663f0e1647270c4687dd75ea76fbe02a";
const changes=[
  [
    "spatialRows.onclick = event => {\n  if (!(event.target instanceof HTMLButtonElement)) return;\n  const { spatialOpen: open, spatialSelect: select } = event.target.dataset;\n  if (open !== undefined) visitSpatial(open);\n  else if (select !== undefined) {\n    showEntityPage(select);\n    entity.dispatchEvent(new Event(\"change\"));\n  }\n};",
    "spatialRows.onclick = event => {\n  const button = event.target;\n  if (!(button instanceof HTMLButtonElement)) return;\n  const { spatialOpen: open, spatialSelect: select } = button.dataset;\n  if (open !== undefined) visitSpatial(open);\n  else if (select !== undefined) {\n    const index = model?.spatial, parent = spatialParent, page = spatialPage;\n    requestNavigationSelection(select, button, () => !!index && model?.spatial === index &&\n      !spatialNavigation.hidden && spatialParent === parent && spatialPage === page && spatialRows.contains(button));\n  }\n};"
  ],
  [
    "function navigateSlabEntity(id: string): void {\n  if (!model || entity.disabled || !model.entities.has(id)) return;\n  showEntityPage(id);\n  entity.dispatchEvent(new Event(\"change\"));\n  entity.focus();\n}",
    "function requestNavigationSelection(target: string, origin: HTMLButtonElement, fresh: () => boolean): void {\n  if (diagnosticDialog.open || target === committedEntity || origin.disabled) return;\n  ++pickGeneration;\n  requestOrdinarySelection(target, origin, fresh);\n}"
  ],
  [
    "slabNavigationRows.onclick = event => {\n  if (event.target instanceof HTMLButtonElement && event.target.dataset.slabOpeningSelect) navigateSlabEntity(event.target.dataset.slabOpeningSelect);\n};",
    "slabNavigationRows.onclick = event => {\n  const button = event.target;\n  if (!(button instanceof HTMLButtonElement) || !button.dataset.slabOpeningSelect) return;\n  const index = model?.slabOpenings, owner = slabNavigationOwner, offset = slabNavigationOffset;\n  requestNavigationSelection(button.dataset.slabOpeningSelect, button, () => !!index && model?.slabOpenings === index &&\n    !slabNavigation.hidden && slabNavigationOwner === owner && slabNavigationOffset === offset && slabNavigationRows.contains(button));\n};"
  ],
  [
    "      button.onclick = () => { if (model?.openingHosts?.get(String(inspection.opening)) === String(inspection.host)) navigateSlabEntity(String(inspection.host)); };",
    "      const opening = String(inspection.opening), host = String(inspection.host);\n      button.onclick = () => requestNavigationSelection(host, button, () => committedEntity === opening &&\n        model?.openingHosts?.get(opening) === host && !slabOpeningPreview.hidden && slabOpeningPreview.contains(button));"
  ]
] as const;
export function specializedSelectionSource(source:string):string {
  for(const [anchor,replacement] of changes){
    if(source.split(anchor).length!==2)throw Error("specialized selection anchor: "+anchor.slice(0,100));
    source=source.replace(anchor,replacement);
  }
  return source;
}
export function register():void {
  const source=readFileSync(app,"utf8");
  if(createHash("sha256").update(source).digest("hex")!==preimage)throw Error("R166 specialized selection preimage changed");
  const proposed=specializedSelectionSource(source);
  plugin({name:"specialized-selection",setup(build){build.onLoad({filter:/app[.]ts$/},({path})=>path===app?{contents:proposed,loader:"ts",resolveDir:dirname(app)}:undefined);}});
}
