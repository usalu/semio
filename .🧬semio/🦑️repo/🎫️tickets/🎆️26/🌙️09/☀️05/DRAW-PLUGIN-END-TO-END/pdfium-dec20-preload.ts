/** 🖨️ Redirects the Draw PDF oracle to its exact pinned wheel staged for this ticket. */
import {join} from "node:path";

const wheel = join(import.meta.dir, "🗑️generated", "pdfium-dec20");
const spawn = Bun.spawn.bind(Bun);

Bun.spawn = ((argv: string[], options: Parameters<typeof Bun.spawn>[1]) => {
    if (!Array.isArray(argv) || argv[0] !== "repo" || !argv.includes("pypdfium2==5.15.2")) return spawn(argv, options);
    const script = argv.at(-1);
    if (argv.at(-2) !== "-c" || !script) throw Error("Unexpected PDFium test invocation");
    const prefix = "import sys, importlib.metadata\nsys.path.insert(0, " + JSON.stringify(wheel) + ")\nassert importlib.metadata.version('pypdfium2') == '5.15.2'\n";
    return spawn(["repo", "tools", "exec", "--light", "python3", "--", "-I", "-c", prefix + script], options);
}) as typeof Bun.spawn;
