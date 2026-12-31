import sharp from "sharp";
import { readFileSync } from "node:fs";

const path = "✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/🧊️model/🪟️windows/🧊️model/🧫️model-previews.json";
const fixture = JSON.parse(readFileSync(path, "utf8"));
const image = await sharp(Buffer.from(fixture.png, "base64")).ensureAlpha().raw().toBuffer({ resolveWithObject: true });
if (image.info.width !== 1 || image.info.height !== 1 || JSON.stringify([...image.data]) !== JSON.stringify(fixture.pixel)) throw new Error("prepared preview differs from independent PNG decode");
if (fixture.source === fixture.differentSource) throw new Error("case-sensitive source identities must differ");
console.log("Sharp preview oracle passed");
