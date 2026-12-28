import assert from "node:assert/strict";
import { mkdir, mkdtemp, copyFile, readFile, rm, writeFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import { packStaticSite } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/📦️pack/🟦️.ts";
import { publishStaticSite } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🟦️.ts";
import fixture from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🧪️tests/🧫️fixtures/🔣️.json" with { type: "json" };
import sites from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🎛️sites/🔣️.json" with { type: "json" };

const generated = join(import.meta.dirname, "..", "🗑️generated");
await mkdir(generated, { recursive: true });
const folder = await mkdtemp(join(generated, "r-"));
const put = async (path, data) => {
  await mkdir(dirname(path), { recursive: true });
  await writeFile(path, data);
};
try {
  const versioned = { stableRoots: ["cad-assets"] };
  const site = { ...fixture.site, host: "cad.semio-tech.com", versioned };
  const source = join(folder, "s"), checkout = join(folder, "p"), qualified = join(folder, "q");
  const stable = "cad-assets/fixture.txt";
  await Promise.all([
    put(join(source, "index.html"), '<html><head></head><body><script type="module" src="/entry.js"></script></body></html>'),
    put(join(source, stable), "stable asset"),
    put(join(source, "semio_hub_cad_component.core.wasm"), Buffer.from("0061736d0100000000050161010203", "hex")),
    put(join(checkout, ".git", "HEAD"), "fixture"),
    put(join(qualified, ".git", "HEAD"), "fixture"),
    put(join(checkout, "CNAME"), site.host),
    put(join(qualified, "CNAME"), site.host),
  ]);
  const pack = async label => {
    await put(join(source, "entry.js"), `export default "${label}";`);
    const out = join(folder, label);
    const {release} = await packStaticSite({ source, out, versioned, documentStorage: "application", splitAboveBytes: 8 });
    return {out, release};
  };
  const publish = (stage, target, deployedRelease) =>
    publishStaticSite({ source: stage.out, target, site, deployedRelease, image: new Uint8Array() });
  const first = await pack("first");
  const current = await pack("current");
  const next = await pack("next");
  await publish(first, checkout);
  await publish(current, checkout, first.release);
  const baseline = join(folder, "baseline.json");
  await copyFile(join(checkout, ".static-site.json"), baseline);
  await publish(next, qualified);
  const installed = await publish(next, checkout, current.release);
  assert.equal(installed.deployedRelease, current.release);
  assert(installed.files.some(row => row.path.startsWith(`r/${current.release}/`)));
  assert(installed.files.every(row => !row.path.startsWith(`r/${first.release}/`)));
  assert.equal(await readFile(join(checkout, stable), "utf8"), "stable asset");
  const check = deployed => Bun.spawn(["repo", "tools", "exec", "--light", "python3", "--", "-I",
    join(import.meta.dirname, "verify-cad-native-site.py"), qualified,
    "--installed", checkout, "--baseline", baseline, "--deployed-release", deployed],
  {stdout: "pipe", stderr: "pipe"});
  const verify = async deployed => {
    const process = check(deployed);
    const [exit, output, error] = await Promise.all([process.exited, new Response(process.stdout).text(), new Response(process.stderr).text()]);
    return { exit, output, error };
  };
  const accepted = await verify(current.release);
  assert.equal(accepted.exit, 0, accepted.error);
  console.log(accepted.output);
  const refused = await verify(first.release);
  assert.equal(refused.exit, 1);
  assert.match(refused.error, /Installed release identity differs/u);

  const preview = join(folder, "v"), destination = join(folder, "d");
  await Promise.all([preview, destination].flatMap(root => [
    put(join(root, "CNAME"), sites.raster.host),
    put(join(root, ".git", "HEAD"), "fixture"),
  ]));
  const cli = async (target, args = []) => {
    const child = Bun.spawn(["repo", join(process.cwd(), "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/📦️packages/🟦️typescript/📜️script.ts"),
      "static-site", "raster", source, target, ...args], { stdout: "pipe", stderr: "pipe" });
    const [exit, output, error] = await Promise.all([child.exited, new Response(child.stdout).text(), new Response(child.stderr).text()]);
    return { exit, output, error };
  };
  const candidate = await cli(preview);
  assert.equal(candidate.exit, 0, candidate.output + candidate.error);
  const entry = join(source, "entry.js");
  const original = await readFile(entry);
  const pin = ["--verified-preview", join(preview, ".static-site.json")];
  await put(entry, 'export default "a different release";');
  const drift = await cli(destination, pin);
  assert.notEqual(drift.exit, 0);
  assert.match(drift.output + drift.error, /Verified package changed after preview/u);
  assert.equal(await Bun.file(join(destination, ".static-site.json")).exists(), false);
  await put(entry, original);
  const invalid = join(folder, "invalid-preview.json");
  await put(invalid, "null");
  const malformed = await cli(destination, ["--verified-preview", invalid]);
  assert.notEqual(malformed.exit, 0);
  assert.match(malformed.output + malformed.error, /Invalid static site Receipt/u);
  assert.equal(await Bun.file(join(destination, ".static-site.json")).exists(), false);
  const exact = await cli(destination, pin);
  assert.equal(exact.exit, 0, exact.output + exact.error);
  assert((await readFile(join(destination, ".static-site.json"))).equals(await readFile(join(preview, ".static-site.json"))));
} finally {
  await rm(folder, { recursive: true, force: true });
}
