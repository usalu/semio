import { writeFileSync } from "node:fs";
const L = "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library";
const { ownedScriptRoutes } = await import(`${L}/🏃️process/🧭️routing/🧩️contributions/🟦️.ts`);
const routes = ownedScriptRoutes("/Users/ueli/Documents/semio").map((route: { command: string[]; project: string; target: string }) => ({ command: route.command, project: route.project, target: route.target }));
routes.sort((left: { command: string[]; project: string }, right: { command: string[]; project: string }) => (left.command.join(" ") + left.project).localeCompare(right.command.join(" ") + right.project));
writeFileSync(process.argv[2]!, JSON.stringify(routes, null, 2));
console.log(routes.length);
