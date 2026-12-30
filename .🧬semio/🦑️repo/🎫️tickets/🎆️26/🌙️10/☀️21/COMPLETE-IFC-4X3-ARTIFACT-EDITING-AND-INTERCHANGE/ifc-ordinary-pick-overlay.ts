import {resolve} from "node:path";
import {updates as diagnostic} from "./ifc-diagnostic-navigation-v3-shadow.ts";
const app=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/app.ts");
const before=`      } else if (target) {
        if (entity.value !== target) showEntityPage(target);
        readEntity();
        scheduleDraw();
      }`;
const after=`      } else if (target && entity.value !== target) {
        showEntityPage(target);
        readEntity();
        scheduleDraw();
      }`;
const source=diagnostic.get(app);
if(!source||source.split(before).length!==2)throw Error("ordinary pick anchor changed");
export const updates=new Map(diagnostic);
updates.set(app,source.replace(before,after));
export {app};
