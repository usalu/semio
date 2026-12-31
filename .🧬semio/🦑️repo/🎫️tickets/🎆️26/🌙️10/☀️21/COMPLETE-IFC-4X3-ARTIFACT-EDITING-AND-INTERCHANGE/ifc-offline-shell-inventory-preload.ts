/** 🧰 Checks offline inventory behavior while R323's shared verifier stays pinned. */
import {plugin} from "bun";
import {dirname,resolve} from "node:path";
import {inventorySource} from "./ifc-offline-shell-inventory-install.ts";
const file=resolve(import.meta.dirname,"ifc-standalone-split-inventory.ts");
plugin({name:"offline-release-inventory",setup(builder){
  builder.onLoad({filter:/ifc-standalone-split-inventory[.]ts$/u},({path})=>path===file?{contents:inventorySource,loader:"ts",resolveDir:dirname(file)}:undefined);
}});
