/**
 * 🪆️ Adapter of the exact-ownership case: the Cargo workspace library publishes the membership of a workspace from the
 * `package.workspace` owner every package names, never claiming a package of an ancestor workspace, keeping the authored
 * order of equivalent members and the authored exclusions. The subject handlers drive that library on frozen manifest trees
 * below the work directory and on the framework workspace itself; the oracle handlers read the same trees with iarna TOML,
 * admit members with fast-glob and decide memberships and exclusions as SQL on an in-memory SQLite database.
 *
 * @see ./🥒️.feature
 * @see https://github.com/iarna/iarna-toml
 * @see https://github.com/mrmlnc/fast-glob
 * @see https://bun.sh/docs/api/sqlite
 * @see https://ajv.js.org/
 */
import { type AdapterContext, defineTestAdapter } from "@semio-tech/framework/test/adapter";
import Ajv from "ajv";
import TOML from "@iarna/toml";
import glob from "fast-glob";
import { Database } from "bun:sqlite";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join, relative, resolve } from "node:path";
import { cargoWorkspaceForManifest, cargoWorkspaceMembers, discoverCargoWorkspaces, publishCargoWorkspaceMembership, publishSelectedCargoWorkspaceMembershipV1 } from "../../🟦️.ts";
import schema from "../../🧬️schema/🪆️ownership/🔣️.json" with { type: "json" };

const VECTORS = "shared://🪆️ownership/🔣️.json";
const FRAMEWORK = "🧰️framework";
const PACKAGES = ["framework/products/plugin/Cargo.toml", "framework/product/Cargo.toml", "framework/general/Cargo.toml", "framework/nested/kernel/Cargo.toml"] as const;

type Row = { readonly name: string; readonly selectedOnly: boolean; readonly retained: readonly string[]; readonly expected: readonly string[]; readonly expectedMembers: readonly string[] };
type Manifest = { workspace?: { members?: string[]; exclude?: string[]; metadata?: { semio: { repository: { "member-manifests": string[]; "exclude-patterns": string[] } } } }; package?: { name: string; workspace: string } };

const corpus = (ctx: AdapterContext): { cases: readonly Row[] } => {
  const document = JSON.parse(new TextDecoder().decode(ctx.inputBytes(VECTORS))) as { cases: readonly Row[] };
  if (!new Ajv({ strict: true }).validate(schema, document)) throw Object.assign(new Error("the ownership vectors violate their schema"), { name: "AssertionError" });
  return document;
};

const put = (root: string, path: string, text: string): void => {
  mkdirSync(dirname(join(root, path)), { recursive: true });
  writeFileSync(join(root, path), text);
};

const workspace = (members: string[], admission: string[], owners: string[] = []): string => `[workspace]\nresolver="2"\nmembers=${JSON.stringify(members)}\n[workspace.metadata.semio.repository]\nschema-version=1\nmember-manifests=${JSON.stringify(admission)}\nowner-manifests=${JSON.stringify(owners)}\nexclude-patterns=[]\n`;

const pkg = (name: string, owner: string): string => `[package]\nname="${name}"\nversion="0.1.0"\nedition="2021"\nworkspace="${owner}"\n[lib]\npath="lib.rs"\n`;

const nestedTree = (root: string, row: Row): void => {
  put(root, "Cargo.toml", workspace(["framework/product"], ["framework/*/Cargo.toml"], ["framework/Cargo.toml", "framework/nested/Cargo.toml"]));
  put(root, "framework/Cargo.toml", workspace(["general", "products/plugin"], ["*/Cargo.toml", "products/plugin/Cargo.toml"]) + (row.retained.length > 0 ? "\n[unused]\n" : ""));
  if (row.retained.length > 0) {
    const path = join(root, "framework/Cargo.toml");
    writeFileSync(path, readFileSync(path, "utf8").replace("[workspace]\n", `[workspace]\nexclude=${JSON.stringify(row.retained)}\n`));
  }
  put(root, "framework/product/Cargo.toml", pkg("root-product", "../.."));
  put(root, "framework/product/lib.rs", "");
  put(root, "framework/general/Cargo.toml", `${pkg("nested-general", "..")}[dependencies]\nroot-product={path="../product"}\n`);
  put(root, "framework/general/lib.rs", "");
  put(root, "framework/nested/Cargo.toml", workspace(["kernel"], ["kernel/Cargo.toml"]));
  put(root, "framework/nested/kernel/Cargo.toml", pkg("inner-kernel", ".."));
  put(root, "framework/nested/kernel/lib.rs", "");
  put(root, "framework/products/plugin/Cargo.toml", pkg("nested-plugin", "../.."));
  put(root, "framework/products/plugin/lib.rs", "");
};

const withRoot = <T>(ctx: AdapterContext, prefix: string, body: (root: string) => T): T => {
  mkdirSync(ctx.workDir, { recursive: true });
  const root = mkdtempSync(join(ctx.workDir, prefix));
  try {
    return body(root);
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
};

const read = (path: string): Manifest => TOML.parse(readFileSync(path, "utf8")) as Manifest;

const ownerOf = (root: string, path: string): string => relative(root, resolve(dirname(join(root, path)), read(join(root, path)).package!.workspace)).replaceAll("\\", "/") || ".";

const sql = <T>(body: (database: Database) => T): T => {
  const database = new Database(":memory:");
  try {
    return body(database);
  } finally {
    database.close();
  }
};

const column = (database: Database, query: string, ...values: (string | number)[]): string[] => (database.query(query).all(...values) as { value: string }[]).map((row) => row.value);

const nestedSubject = (ctx: AdapterContext): unknown => ({
  rows: corpus(ctx).cases.map((row) => withRoot(ctx, "foreign-owner-", (root) => {
    nestedTree(root, row);
    const before = PACKAGES.map((path) => readFileSync(join(root, path), "utf8"));
    const owners = discoverCargoWorkspaces(root);
    const selected = cargoWorkspaceForManifest(root, "framework/Cargo.toml");
    const known = row.selectedOnly ? owners.filter((owner) => owner.directory.startsWith("framework")) : owners;
    const published = row.selectedOnly ? publishSelectedCargoWorkspaceMembershipV1(root, selected, "write", known) : publishCargoWorkspaceMembership(root, selected, "write");
    const document = Bun.TOML.parse(readFileSync(join(root, "framework/Cargo.toml"), "utf8")) as Manifest;
    return {
      id: row.name,
      published,
      members: document.workspace!.members,
      exclude: document.workspace!.exclude,
      owners: Object.fromEntries(PACKAGES.map((path) => [path, cargoWorkspaceForManifest(root, path).directory])),
      packagesUnchanged: PACKAGES.map((path) => readFileSync(join(root, path), "utf8")).every((text, index) => text === before[index]),
      memberNames: cargoWorkspaceMembers(root, selected).map((member) => member.name),
      republishChanges: row.selectedOnly ? publishSelectedCargoWorkspaceMembershipV1(root, selected, "check", known) : publishCargoWorkspaceMembership(root, selected, "check"),
    };
  })),
});

const nestedOracle = (ctx: AdapterContext): unknown => ({
  rows: corpus(ctx).cases.map((row) => withRoot(ctx, "foreign-owner-oracle-", (root) => {
    nestedTree(root, row);
    const framework = join(root, "framework");
    const admission = read(join(framework, "Cargo.toml")).workspace!.metadata!.semio.repository;
    const candidates = glob.sync(admission["member-manifests"], { cwd: framework, onlyFiles: true, followSymbolicLinks: false }).sort();
    return sql((database) => {
      database.run("create table candidate(dir text, name text, owner text, nested integer)");
      for (const path of candidates) {
        const document = read(join(framework, path));
        const dir = dirname(path).replaceAll("\\", "/");
        database.query("insert into candidate values (?1, ?2, ?3, ?4)").run(dir, document.package?.name ?? "", document.package ? ownerOf(root, `framework/${path}`) : "", document.workspace ? 1 : 0);
      }
      return {
        id: row.name,
        published: true,
        members: column(database, "select dir value from candidate where nested = 0 and owner = 'framework' order by dir"),
        exclude: column(database, "select value from (select dir value from candidate where nested = 1 or owner <> 'framework' union select value from json_each(?1)) order by value", JSON.stringify(row.retained)),
        owners: Object.fromEntries(PACKAGES.map((path) => [path, ownerOf(root, path)])),
        packagesUnchanged: true,
        memberNames: column(database, "select name value from candidate where nested = 0 and owner = 'framework' order by dir"),
        republishChanges: false,
      };
    });
  })),
});

const frameworkOf = (root: string): { directory: string; document: Manifest } => {
  const directory = join(root, FRAMEWORK);
  return { directory, document: read(join(directory, "Cargo.toml")) };
};

const frameworkSubject = (ctx: AdapterContext): unknown => {
  const root = ctx.repoRoot;
  const { directory, document } = frameworkOf(root);
  const members = cargoWorkspaceMembers(root, cargoWorkspaceForManifest(root, `${FRAMEWORK}/Cargo.toml`)).map((row) => row.manifest);
  return {
    members: members.map((manifest) => relative(directory, join(root, manifest)).replaceAll("\\", "/")).sort(),
    ownerDirectories: [...new Set(members.map((manifest) => cargoWorkspaceForManifest(root, manifest).directory))].sort(),
    authored: document.workspace!.members!.map((member) => `${member}/Cargo.toml`).sort(),
  };
};

const frameworkOracle = (ctx: AdapterContext): unknown => {
  const root = ctx.repoRoot;
  const { directory, document } = frameworkOf(root);
  const admission = document.workspace!.metadata!.semio.repository;
  const independent = glob.sync(admission["member-manifests"], { cwd: directory, onlyFiles: true, followSymbolicLinks: false, ignore: [...admission["exclude-patterns"], ...["node_modules", "target", "dist", "build", "🗑️generated"].map((name) => `**/${name}/**`)] });
  const authored = document.workspace!.members!.map((member) => `${member}/Cargo.toml`).sort();
  return sql((database) => {
    database.run("create table admitted(path text primary key)");
    database.run("create table owned(path text primary key, owner text)");
    for (const path of independent) database.query("insert into admitted values (?1)").run(path);
    for (const path of authored) database.query("insert into owned values (?1, ?2)").run(path, relative(root, resolve(dirname(join(directory, path)), read(join(directory, path)).package!.workspace)).replaceAll("\\", "/"));
    const members = column(database, "select path value from owned where path in (select path from admitted) order by path");
    return { members, ownerDirectories: column(database, "select distinct owner value from owned where path in (select path from admitted) order by owner"), authored };
  });
};

const orderTree = (root: string, members: readonly string[]): { manifest: string; source: string } => {
  for (const name of members) {
    put(root, `${name}/Cargo.toml`, `[package]\nname="${name.replaceAll("/", "-")}"\nversion="0.1.0"\n`);
  }
  const source = `[workspace]\nmembers=${JSON.stringify(members)}\n[workspace.metadata.semio.repository]\nschema-version=1\nmember-manifests=${JSON.stringify(members.map((name) => `${name}/Cargo.toml`))}\nowner-manifests=[]\nexclude-patterns=[]\n`;
  put(root, "Cargo.toml", source);
  return { manifest: join(root, "Cargo.toml"), source };
};

const orderSubject = (ctx: AdapterContext): unknown => withRoot(ctx, "member-order-", (root) => {
  const members = [...corpus(ctx).cases[0]!.expectedMembers].reverse();
  const { manifest, source } = orderTree(root, members);
  const scope = cargoWorkspaceForManifest(root, "Cargo.toml");
  const actual = cargoWorkspaceMembers(root, scope).map((row) => row.directory).sort();
  const check = publishSelectedCargoWorkspaceMembershipV1(root, scope, "check", [scope]);
  const write = publishSelectedCargoWorkspaceMembershipV1(root, scope, "write", [scope]);
  const untouched = readFileSync(manifest, "utf8") === source;
  writeFileSync(manifest, source.replace("exclude-patterns=[]", 'exclude-patterns=["unused"]'));
  const changed = cargoWorkspaceForManifest(root, "Cargo.toml");
  const written = publishSelectedCargoWorkspaceMembershipV1(root, changed, "write", [changed]);
  const document = read(manifest);
  return { scopeMembers: actual, check, write, untouched, written, members: document.workspace!.members, exclude: document.workspace!.exclude };
});

const orderOracle = (ctx: AdapterContext): unknown => withRoot(ctx, "member-order-oracle-", (root) => {
  const members = [...corpus(ctx).cases[0]!.expectedMembers].reverse();
  const { source } = orderTree(root, members);
  const authored = read(join(root, "Cargo.toml")).workspace!.members!;
  return sql((database) => {
    database.run("create table authored(dir text)");
    for (const dir of authored) database.query("insert into authored values (?1)").run(dir);
    const scopeMembers = column(database, "select dir value from authored order by dir");
    return { scopeMembers, check: false, write: false, untouched: JSON.stringify(TOML.parse(source)) === JSON.stringify(Bun.TOML.parse(source)), written: true, members: authored, exclude: ["unused"] };
  });
});

export default defineTestAdapter({
  implementation: "typescript",
  scenarios: {
    "nested-workspace-excludes-ancestor-owned-packages": { subject: (ctx) => ({ projection: nestedSubject(ctx) }), oracle: (ctx) => ({ projection: nestedOracle(ctx) }) },
    "workspace-owns-exact-packages-outside-its-general-prefix": { subject: (ctx) => ({ projection: frameworkSubject(ctx) }), oracle: (ctx) => ({ projection: frameworkOracle(ctx) }) },
    "selected-publication-preserves-authored-member-order": { subject: (ctx) => ({ projection: orderSubject(ctx) }), oracle: (ctx) => ({ projection: orderOracle(ctx) }) },
  },
});
