import {resolve, dirname} from "node:path";
import {pathToFileURL} from "node:url";
import {plannedEdits} from "./compose-drum-planer.mjs";

const entries = new Map(plannedEdits.filter(([path]) => /\.(ts|json|sql)$/.test(path))
    .map(([path, , file]) => [resolve(path), file]));
const suffixes = new Map([["ts", "ts"], ["json", "js"], ["sql", "js"]]);
Bun.plugin({name: "staged-process3d-archive", setup(builder) {
    builder.onResolve({filter: /^(?:\.{1,2}\/|\/)/}, args => {
        const path = resolve(dirname(args.importer || resolve("entry.ts")), args.path);
        if (entries.has(path)) return {path};
    });
    builder.onLoad({filter: new RegExp("^(" + [...entries.keys()].map(RegExp.escape).join("|") + ")$")}, args => {
        const staged = entries.get(args.path);
        const file = args.path.endsWith(".sql") ? "export default " + JSON.stringify(staged)
            : args.path.endsWith(".json") ? "export default " + staged
            : args.path.endsWith(".ts") ? staged.replace(/with\s*\{\s*type\s*:\s*"text"\s*\}/g, "") : staged;
        return {contents: file, loader: suffixes.get(args.path.split(".").at(-1))};
    });
}});

const archive = resolve("✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests");
await import(pathToFileURL(resolve(archive, "🟦️.ts")).href);
await import(pathToFileURL(resolve(archive, "🚦️public/🟦️.ts")).href);
