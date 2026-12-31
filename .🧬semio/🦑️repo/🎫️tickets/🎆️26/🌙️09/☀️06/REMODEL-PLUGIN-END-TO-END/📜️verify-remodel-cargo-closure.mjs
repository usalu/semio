import assert from "node:assert/strict";
import { readFileSync, statSync } from "node:fs";
import { dirname, join, resolve } from "node:path";

const fixture = JSON.parse(readFileSync(new URL("./🔣️remodel-cargo-closure.json", import.meta.url), "utf8"));
const readToml = file => Bun.TOML.parse(readFileSync(file, "utf8"));
const root = readToml(join(fixture.workspace, "Cargo.toml")).workspace;

for (const name of fixture.members) {
  const relative = root.dependencies[name]?.path;
  assert.ok(root.members.includes(relative), `missing workspace member ${name}`);
  const member = join(fixture.workspace, relative, "Cargo.toml");
  const definition = readToml(member).package;
  assert.equal(definition.name, name);
  assert.equal(resolve(dirname(member), definition.workspace), resolve(fixture.workspace));
}

for (const target of fixture.targets) {
  const manifest = readToml(target.manifest);
  if (target.test) {
    const test = manifest.test?.find(entry => entry.name === target.test);
    assert.ok(test && statSync(resolve(dirname(target.manifest), test.path)).isFile(), target.test);
  }
  for (const name of target.dev ?? []) assert.ok(manifest["dev-dependencies"]?.[name], `missing test dependency ${manifest.package.name} -> ${name}`);
  for (const name of target.runtime) {
    const dependency = manifest.dependencies[name];
    assert.ok(dependency, `missing runtime dependency ${manifest.package.name} -> ${name}`);
    const owningDirectory = dependency.workspace ? fixture.workspace : dirname(target.manifest);
    const targetPath = dependency.workspace ? root.dependencies[name].path : dependency.path;
    assert.equal(readToml(join(owningDirectory, targetPath, "Cargo.toml")).package.name, name);
  }
}

for (const file of fixture.locks) {
  const packages = new Map(readToml(file).package.map(pkg => [pkg.name, pkg]));
  for (const [name, dependencies] of Object.entries(fixture.edges)) {
    const pkg = packages.get(name);
    assert.ok(pkg, `${file}: ${name}`);
    for (const dependency of dependencies) {
      assert.ok(pkg.dependencies.includes(dependency) && packages.has(dependency), `${file}: ${name} -> ${dependency}`);
    }
  }
}

console.log("Remodel workspace members, runtime dependencies, integration targets and three lockfiles agree.");
