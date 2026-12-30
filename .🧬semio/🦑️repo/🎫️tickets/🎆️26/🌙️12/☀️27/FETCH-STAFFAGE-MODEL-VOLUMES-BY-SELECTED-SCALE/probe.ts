import { headFor, readIndexedDocument } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🎯️targets/⚛️react/🔨️modules/📚️catalog/📦️documents/🧩️head/🟦️.ts";
import { ensureAssetVolumes } from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🎯️targets/⚛️react/🔨️modules/📚️catalog/🧩️parts/🧱️asset.ts";
const key = headFor({ folder: "👤️humans" }, "walking-commuter");
if (key === undefined) throw new Error("Missing fixture");
const document = await readIndexedDocument(key);
await ensureAssetVolumes(document.asset, [100]);
const result = document.asset.volumes["100"];
if (result.status !== "authored") throw new Error("Missing volume");
window.document.querySelector("#state")!.textContent = `ready:${document.asset.id}:${result.body.length}`;
