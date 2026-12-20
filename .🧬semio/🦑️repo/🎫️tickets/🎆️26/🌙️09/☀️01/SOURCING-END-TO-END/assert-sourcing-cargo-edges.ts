import { strict as assert } from "node:assert";
import { dirname, join, resolve } from "node:path";

const receiving = "semio-framework-dsl-record-receiving-owned";
const loan = "semio-framework-value-native-decoding-loan";
const receivingManifest = "🧰️framework/🔨️modules/🗣️dsl/🧬️schema/🫴️receiving/📥️owned/📦️packages/🦀️rust/Cargo.toml";
const loanManifest = "🧰️framework/🔨️modules/🌱️value/🛬️decode/♻️retirement/🔁️loan/📦️packages/🦀️rust/Cargo.toml";
const plugin = "✏️s/🔌️plugins/🪵️sourcing";
const locks = [
  "Cargo.lock",
  "🧰️framework/Cargo.lock",
  "🌎️hub/Cargo.lock",
  "🌎️hub/🧩️compositions/🪵️sourcing/Cargo.lock",
  `${plugin}/🏭️bridge/Cargo.lock`,
  `${plugin}/🗿️artifacts/🗂️curation/Cargo.lock`,
  ...["🧱️slabs", "🪟️windows", "🪵️beams"].map(name => `${plugin}/🧩️extensions/${name}/Cargo.lock`),
];

export async function assertSourcingLoanManifest(root: string) {
  const path = join(root, receivingManifest);
  const manifest = Bun.TOML.parse(await Bun.file(path).text()) as { dependencies?: Record<string, { path?: string }> };
  const dependency = manifest.dependencies?.[loan]?.path;
  assert.ok(dependency, `${receivingManifest} requires a direct path dependency on ${loan}`);
  assert.equal(resolve(dirname(path), dependency, "Cargo.toml"), resolve(root, loanManifest));
}

export async function assertSourcingLoanLocks(root: string) {
  for (const path of locks) {
    const lock = Bun.TOML.parse(await Bun.file(join(root, path)).text()) as { package: { name: string; dependencies?: string[] }[] };
    const rows = lock.package.filter(row => row.name === receiving);
    assert.equal(rows.length, 1, `${path} requires one ${receiving} package`);
    assert.ok(rows[0]?.dependencies?.some(edge => edge === loan || edge.startsWith(`${loan} `)), `${path} requires the locked ${receiving} dependency on ${loan}`);
    assert.ok(lock.package.some(row => row.name === loan), `${path} requires the ${loan} package`);
  }
}

if (import.meta.main) {
  const root = resolve(process.argv[2] ?? process.cwd());
  await assertSourcingLoanManifest(root);
  await assertSourcingLoanLocks(root);
  console.log(`Verified ${receiving} loan dependency and ${locks.length} Sourcing and Hub locks`);
}
