/** 🧩️ Runs the Stdio composition generator for one owner: `compose.ts <owner>`. */
import { resolve } from "node:path";
const root = process.cwd(), owner = process.argv[2];
const { prepareStdioComposition } = await import(resolve(root, "🌎️hub/🧩️compositions/🗄️stdio/🧩️composition/🟦️.ts"));
console.log(JSON.stringify(prepareStdioComposition(root, resolve(root, "🌎️hub/🧩️compositions/🗄️stdio"), owner)));
