import {prepareStdioComposition} from "../../../../../../../🌎️hub/🧩️compositions/🗄️stdio/🧩️composition/🟦️.ts";
const root = "/Users/ueli/Documents/semio";
const owner = process.argv[2];
const result = prepareStdioComposition(root, root + "/🌎️hub/🧩️compositions/🗄️stdio", owner, owner === undefined ? "stdio-cad" : undefined);
console.log(JSON.stringify(result));
