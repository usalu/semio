import {realpathSync} from "node:fs";
import {isAbsolute,relative,resolve,sep} from "node:path";
import {readRequiredCatalogProjectionV1} from "../../../../📇️registry/📖️catalog-view/🟦️.ts";
import {loadDevContribution} from "../../../../../🧑‍💻dev/🧩️contribution/📥️loading/🟦️.ts";
import {selectPrototypeComponentV1,type PrototypeComponentV1} from "../../../../../🧑‍💻dev/🧩️contribution/🧬️schema/🟦️.ts";

type Request = Readonly<{variant:string; profile:string; sourceCutComponent?:string}>;
type Row = Readonly<{variant:string; pluginId:string; app?:string; devContribution?:string}>;

/** 🎯️ Resolves the selected app row against its source-owned prototype declaration. */
export function prototypeSelectionForPlaygroundV1(root:string, request:Request, rows:readonly Row[]):PrototypeComponentV1 | undefined {
  if (request.profile !== "prototype" || request.sourceCutComponent !== undefined) return undefined;
  const matches = rows.filter(row => row.variant === request.variant);
  if (matches.length !== 1) throw Error("Exact playground row required");
  const row = matches[0]!;
  if (!row.app || !row.devContribution) return undefined;
  const component = loadDevContribution(root,row)?.prototypeComponent;
  if (!component || !component.variants.includes(request.variant)) return undefined;
  const selected = selectPrototypeComponentV1(component,{mode:request.profile,scope:"app",plugin:row.pluginId,variant:request.variant,app:row.app});
  if (!selected) throw Error("Prototype component playground identity changed");
  return selected;
}

/** 📸️ Reads the selected row only from the catalog inside the requested source image. */
export function prototypeSelectionFromCatalogV1(root:string, request:Request, catalogRoot:string):PrototypeComponentV1 | undefined {
  const source = realpathSync(resolve(root)), catalog = realpathSync(resolve(catalogRoot)), tail = relative(source,catalog);
  if (isAbsolute(tail) || tail === ".." || tail.startsWith(".."+sep)) throw Error("Captured playground catalog required");
  return prototypeSelectionForPlaygroundV1(source,request,readRequiredCatalogProjectionV1(catalog).playgrounds);
}
