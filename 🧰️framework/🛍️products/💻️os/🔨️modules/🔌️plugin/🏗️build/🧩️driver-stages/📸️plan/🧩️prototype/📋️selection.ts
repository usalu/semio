import {realpathSync} from "node:fs";
import {isAbsolute,relative,resolve,sep} from "node:path";
import {readRequiredCatalogProjectionV1} from "../../../../📇️registry/📖️catalog-view/🟦️.ts";
import {loadDevContribution} from "../../../../../🧑‍💻dev/🧩️contribution/📥️loading/🟦️.ts";
import {selectVariantPluginsV1,type SelectedVariantPluginV1} from "../../../../../🧑‍💻dev/🧩️contribution/🧬️schema/🟦️.ts";

type Request = Readonly<{variant:string; profile:string; sourceCutComponent?:string}>;
type Row = Readonly<{variant:string; pluginId:string; app?:string; devContribution?:string}>;

/** 🎯️ Resolves the selected app row against its source-owned component declaration, in every build profile. */
export function variantPluginsForPlaygroundV1(root:string, request:Request, rows:readonly Row[]):readonly SelectedVariantPluginV1[] {
  if (request.sourceCutComponent !== undefined) return [];
  const matches = rows.filter(row => row.variant === request.variant);
  if (matches.length !== 1) throw Error("Exact playground row required");
  const row = matches[0]!;
  if (!row.app || !row.devContribution) return [];
  const declared = loadDevContribution(root,row)?.components;
  if (!declared || !declared.variants.includes(request.variant)) return [];
  const selected = selectVariantPluginsV1(declared,{scope:"app",plugin:row.pluginId,variant:request.variant,app:row.app});
  if (!selected.length) throw Error("Variant component playground identity changed");
  return selected;
}

/** 📸️ Reads the selected row only from the catalog inside the requested source image. */
export function variantPluginsFromCatalogV1(root:string, request:Request, catalogRoot:string):readonly SelectedVariantPluginV1[] {
  const source = realpathSync(resolve(root)), catalog = realpathSync(resolve(catalogRoot)), tail = relative(source,catalog);
  if (isAbsolute(tail) || tail === ".." || tail.startsWith(".."+sep)) throw Error("Captured playground catalog required");
  return variantPluginsForPlaygroundV1(source,request,readRequiredCatalogProjectionV1(catalog).playgrounds);
}
