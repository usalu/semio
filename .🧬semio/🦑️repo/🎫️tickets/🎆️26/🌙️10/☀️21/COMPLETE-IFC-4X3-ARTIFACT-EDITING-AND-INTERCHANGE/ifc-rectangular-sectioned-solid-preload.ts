/** 🧰 Loads the exact guarded rectangular section module into native fixture tests. */
import {dirname} from "node:path";
import {rectangularSectionedSource,sectioned} from "./ifc-rectangular-sectioned-solid-overlay.ts";
Bun.plugin({name:"rectangular-sectioned-validation",setup(builder){
  builder.onLoad({filter:/sectioned-solid\.ts$/u},({path})=>path===sectioned?{contents:rectangularSectionedSource(),loader:"ts",resolveDir:dirname(path)}:undefined);
}});
