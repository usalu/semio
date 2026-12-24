/** 📇️ Publishes the specific plugin catalog of the live tree with the registry's own generator, without reading the project graph.
 * usage: repo tools exec --light bun -- <this file> */
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import {GenerateScript} from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/📽️projection/🟦️.ts";
import {specificCatalogPublicationV1} from "../../../../../../../✏️s/🧑‍💻dev/🧩️catalog/📣️publication/🟦️.ts";

const repo = resolve(import.meta.dirname, "../../../../../../..");
const publication = specificCatalogPublicationV1(path => readFileSync(resolve(repo, path), "utf8"));
GenerateScript.prototype.run.call({repoRoot: repo, publication} as GenerateScript, []);
