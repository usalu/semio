/** 🧪 Opens the candidate draft modules without mutating the shared source. */
import {dirname,resolve} from "node:path";
import {plugin} from "bun";
import {draftCameraUpdates} from "./ifc-draft-camera-overlay.ts";

const {updates}=draftCameraUpdates();

plugin({
  name:"ifc-draft-camera-owner-virtual",
  setup(builder){
    builder.onLoad({filter:/draft-(?:store[.](?:ts|schema[.]json)|history[.]ts)$/u},({path})=>{
      const contents=updates.get(resolve(path));
      if(contents!==undefined)return {contents:path.endsWith(".json")?"export default "+contents:contents,loader:"ts",resolveDir:dirname(path)};
    });
  },
});
