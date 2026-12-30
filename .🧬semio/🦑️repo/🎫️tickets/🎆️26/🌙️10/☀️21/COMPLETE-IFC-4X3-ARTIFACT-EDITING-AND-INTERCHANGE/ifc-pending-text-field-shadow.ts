import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import {protectPendingTextFields} from "./ifc-pending-text-field-transform.ts";

const appPath = resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/app.ts");
const updates = new Map([[appPath, protectPendingTextFields(readFileSync(appPath, "utf8"))]]);
Bun.plugin({name:"ifc-pending-text-field",setup(builder){
  builder.onLoad({filter:/app[.]ts$/u},args=>{
    const contents=updates.get(resolve(args.path));
    return contents===undefined?undefined:{contents,loader:"ts"};
  });
}});
