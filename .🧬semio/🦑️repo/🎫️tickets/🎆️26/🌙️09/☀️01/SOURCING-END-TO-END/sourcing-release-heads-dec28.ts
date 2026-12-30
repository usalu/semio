import { readdir, readFile } from "node:fs/promises";
import { existsSync } from "node:fs";
import { join, resolve } from "node:path";
import { componentModelLayoutV1, componentModelGenerationPathV1, readComponentModelHeadV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📦️model/📋️contract/🟦️.ts";
import schema from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📦️model/🧬️schema/🔣️.json" with { type: "json" };

const workspace = process.cwd();
const products = resolve(workspace, ".cache/b/p/m");
const extensions = "✏️s/🔌️plugins/🪵️sourcing/🧩️extensions";
const facet = "🧩️component/📦️packages/🦀️rust";
const roots = ["🌎️hub/🧩️compositions/🪵️sourcing", ...(await readdir(extensions)).map(name => join(extensions, name))];
for (const root of roots) {
  const cratePath = join(root, facet).split("\\").join("/");
  const manifest = join(workspace, cratePath, "Cargo.toml");
  if (!existsSync(manifest)) continue;
  const cargo = Bun.TOML.parse(await readFile(manifest, "utf8")) as any;
  const pluginId = cargo.package.metadata.component.package.split(":")[1];
  const layout = componentModelLayoutV1(products, { version: 1, mode: "release", pluginId, cratePath });
  if (!existsSync(layout.head)) { console.log(pluginId, "no local release head"); continue; }
  const { generation } = readComponentModelHeadV1(JSON.parse(await readFile(layout.head, "utf8")));
  const model = componentModelGenerationPathV1(layout, generation);
  const descriptor = JSON.parse(await readFile(join(model, schema.definitions.Protocol.const.descriptor), "utf8"));
  console.log(pluginId, generation, descriptor.executionProtocol?.appChannelVersion);
}
