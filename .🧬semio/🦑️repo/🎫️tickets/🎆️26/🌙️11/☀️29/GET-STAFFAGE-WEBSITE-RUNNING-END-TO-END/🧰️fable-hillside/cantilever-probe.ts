/** 🧷️ Prints, for a house document, whether each 1:500 section runs through a cantilever member and which members there are: `bun cantilever-probe.ts <house json>`.
 * @see ../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🏠️house/🟦️.ts */
import { readFileSync } from "node:fs";
import { cantileverSolids, sectionThroughCantilever } from "../../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🏠️house/🟦️.ts";

const asset = JSON.parse(readFileSync(process.argv[2]!, "utf8")).asset;
const sections = asset.representations["500"].drawings.filter((drawing: { kind: string }) => drawing.kind === "section");
console.log(JSON.stringify({ id: asset.id, members: cantileverSolids(asset).map((solid: { id: string }) => solid.id), through: sections.map((drawing: { id: string; section: unknown }) => [drawing.id, drawing.section, sectionThroughCantilever(asset, drawing)]) }));
