/** 👀️ Packs the current Forms bundle as the publisher does and serves it until interrupted: `repo forms-preview.ts`. */
import { mkdir, mkdtemp, readFile, writeFile } from "node:fs/promises";
import { userInfo } from "node:os";
import { join, resolve } from "node:path";
import { playgroundReactOutputPath } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/📍️output/🟦️.ts";
import { packStaticSite } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/📦️pack/🟦️.ts";
import { publishStaticSite, type StaticSite } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🟦️.ts";
import { verifyStaticSiteInputs } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🎛️sites/🟦️.ts";
import { closeStaticSite, serveStaticSite } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts";
import sites from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🎛️sites/🔣️.json" with { type: "json" };

const root = resolve(import.meta.dir, "../../../../../../.."), site: StaticSite = sites.forms;
const cancel = new AbortController(), { signal } = cancel;
process.once("SIGINT", () => cancel.abort());
process.once("SIGTERM", () => cancel.abort());
const generated = join(root, ".cache/scratch");
await mkdir(generated, { recursive: true });
const work = await mkdtemp(join(generated, "p-")), out = join(work, "b"), target = join(work, "v");
const source = playgroundReactOutputPath(root, root, { variant: "forms" }, "release");
await verifyStaticSiteInputs(source, site.requiredFiles, signal);
await packStaticSite({ source, out, documentStorage: site.documentStorage, versioned: site.versioned, signal, notices: site.packages && { license: join(root, "LICENSE.md"), modules: join(root, "node_modules"), packages: site.packages } });
await mkdir(join(target, ".git"), { recursive: true });
await writeFile(join(target, "CNAME"), `${site.host}\n`);
const receipt = await publishStaticSite({ source: out, target, site, image: await readFile(join(root, site.image)), forbiddenWords: [userInfo().username], signal });
const { server, origin } = await serveStaticSite(target);
await writeFile(join(work, "receipt.json"), JSON.stringify(receipt));
console.log(`PREVIEW ${origin} release ${receipt.release} files ${receipt.files.length} at ${target}`);
await new Promise<void>((done) => signal.addEventListener("abort", () => done(), { once: true }));
await closeStaticSite(server);
