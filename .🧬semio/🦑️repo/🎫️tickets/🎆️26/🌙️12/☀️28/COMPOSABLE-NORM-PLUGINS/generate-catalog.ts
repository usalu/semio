#!/usr/bin/env repo
/** 📇 Runs the plugin catalogue generator (or its check) without the project graph: repo generate-catalog.ts generate|check */
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { receiveOrOpenScriptProcessInvocationV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🧭️routing/📥️invocation/🏃️process/🟦️.ts";
import { CheckGeneratedScript, GenerateScript } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/📽️projection/🟦️.ts";
import { specificCatalogPublicationV1 } from "../../../../../../../✏️s/🧑‍💻dev/🧩️catalog/📣️publication/🟦️.ts";

const root = resolve(import.meta.dir, "../../../../../../.."), owner = resolve(root, "✏️s/🧑‍💻dev");
const Selected = process.argv.includes("check") ? CheckGeneratedScript : GenerateScript;
await receiveOrOpenScriptProcessInvocationV1(process.env, "@semio-tech/s-dev-composition", invocation =>
  new Selected(owner, root, invocation, specificCatalogPublicationV1(path => readFileSync(resolve(root, path), "utf8"))).run([]));
