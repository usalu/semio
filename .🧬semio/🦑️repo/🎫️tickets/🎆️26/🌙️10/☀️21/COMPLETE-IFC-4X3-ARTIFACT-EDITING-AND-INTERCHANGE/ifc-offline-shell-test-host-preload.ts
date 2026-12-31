/** 🧪 Temporarily enables release-manifest test fixtures for checkout smoke coverage. */
import {plugin} from "bun";
import {dirname} from "node:path";
import {shellHostUpdates} from "./ifc-offline-shell-test-host-updates.ts";
plugin({name:"offline-shell-test-host-manifest",setup(builder){
  builder.onLoad({filter:/ifc-offline-shell-(?:integrity-browser|update-browser|package)[.]test[.]ts$/u},({path})=>{
    const contents=shellHostUpdates.get(path);
    return contents===undefined?undefined:{contents,loader:"ts",resolveDir:dirname(path)};
  });
}});
