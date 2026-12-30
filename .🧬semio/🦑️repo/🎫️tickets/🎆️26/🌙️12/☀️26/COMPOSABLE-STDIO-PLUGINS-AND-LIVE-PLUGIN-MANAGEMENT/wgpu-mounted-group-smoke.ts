import { strict as assert } from "node:assert";
import { chromiumProvisioned } from "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🧪️tests/🌐️chromium-launch/🟦️.ts";
import { proveMountedWgpuPluginGroupsV1 } from "../../../../../../../🌎️hub/🧪️tests/🔄️catalog-live/🌐️play/wgpu.ts";

const usage = "repo <this-script> --serve <url> --locale en|de --tag <tag> --members <id,id,...> [--browser-executable <path>] --language=en";
const args = process.argv.slice(2).filter(value => !value.startsWith("--language="));
if (args.includes("--help")) { console.log(usage); process.exit(0); }
const options = new Map<string, string>();
for (let i = 0; i < args.length; i += 2) {
  const [key, value] = args.slice(i, i + 2);
  if (!key || !value || !["--serve", "--locale", "--tag", "--members", "--browser-executable"].includes(key) || options.has(key)) throw Error(usage);
  options.set(key, value);
}
const serve = options.get("--serve"), locale = options.get("--locale"), tag = options.get("--tag"), members = options.get("--members")?.split(",") ?? [];
if (!serve || (locale !== "en" && locale !== "de") || !tag || !/^[a-zA-Z0-9._-]+$/.test(tag) || !members.length || members.some(id => !/^[a-zA-Z0-9._-]+$/.test(id)) || new Set(members).size !== members.length) throw Error(usage);
const url = new URL(serve);
if (url.protocol !== "http:" || !["localhost", "127.0.0.1", "[::1]"].includes(url.hostname)) throw Error("A loopback HTTP Play origin is required");
const executablePath = options.get("--browser-executable");
assert(executablePath || await chromiumProvisioned(), "Provision Chromium through repo or set an explicit browser executable");
await proveMountedWgpuPluginGroupsV1(url, [{ tag, members }], { executablePath, locale });
