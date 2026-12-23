/** 🛫️ Checks, without starting any service, the static preconditions of the remodel two-person Hub acceptance. */
import { existsSync } from "node:fs";
import { resolve } from "node:path";
import { trustedBootstrapPreflightDescriptorsV1, trustedBootstrapSelectPackages } from "../../../../../../../🌎️hub/🏗️bootstrap/🧾️provenance/🧭️bootstrap-selection/🟦️.ts";
import { remodelInputsV1, validateRemodelTwoHumanArgumentsV1 } from "../../../../../../../✏️s/🔌️plugins/📸️remodel/🧪️tests/🌐️browser/📋️report/🟦️.ts";

const root = resolve(import.meta.dir, "../../../../../../..");
trustedBootstrapPreflightDescriptorsV1(root, trustedBootstrapSelectPackages("stdio,stdio-text,gis,remodel"));
for (const id of ["import-images", "import-jpeg", "import-corrupt", "import-video"]) for (const path of remodelInputsV1(root, id)) if (!existsSync(path)) throw Error("Missing input " + path);
const out = resolve(import.meta.dir, "🗑️generated/a1");
validateRemodelTwoHumanArgumentsV1(["--hub", "http://127.0.0.1:8787", "--serve", "http://127.0.0.1:6000", "--journey", "edit", "--locale", "en", "--kinds", "3d.remodeling", "--out", out]);
console.log("static preflight ok; output path length " + out.length);
