import {join} from "node:path";
import {prepareStdioComposition} from "../../../../../../../🌎️hub/🧩️compositions/🗄️stdio/🧩️composition/🟦️.ts";
const root=process.cwd();
console.log(JSON.stringify(prepareStdioComposition(root,join(root,"🌎️hub/🧩️compositions/🗄️stdio"),"stdio-cad")));
