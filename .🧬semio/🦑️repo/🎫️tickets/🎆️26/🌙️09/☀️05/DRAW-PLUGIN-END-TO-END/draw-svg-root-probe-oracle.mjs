import { readFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { SaxesParser } from "saxes";

const ticket = dirname(fileURLToPath(import.meta.url));
const fixture = JSON.parse(await readFile(join(ticket, "draw-svg-root-probe.json"), "utf8"));
for (const row of fixture.cases) {
    const parser = new SaxesParser();
    let depth = 0, child = 0, firstTitle = null, title = "", attributes = [];
    parser.on("opentag", tag => {
        if (depth === 0) attributes = Object.keys(tag.attributes);
        else if (depth === 1) {
            if (tag.name.split(":").at(-1) === "title" && firstTitle === null) firstTitle = child;
            child++;
        }
        depth++;
    });
    const text = value => { if (firstTitle !== null && child - 1 === firstTitle && depth === 2) title += value; };
    parser.on("text", text);
    parser.on("cdata", text);
    parser.on("closetag", () => { depth--; });
    parser.write(row.source).close();
    const index = key => { const i = attributes.indexOf(key); return i < 0 ? null : i; };
    if (index("viewBox") !== row.viewbox || index("width") !== row.width || index("height") !== row.height || index("preserveAspectRatio") !== row.aspect || firstTitle !== row.titleChild || (title.trim() || "SVG") !== row.title) throw Error("root probe fixture mismatch: " + row.name);
}
console.log("saxes confirmed root attribute order, first title and Unicode trim");
