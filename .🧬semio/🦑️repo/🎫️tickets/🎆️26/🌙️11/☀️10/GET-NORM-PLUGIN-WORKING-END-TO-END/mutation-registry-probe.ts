import { mutationFixtureBreaches, loadOracleRegistry, repoRootFromHere } from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/🧪️test/📦️packages/🟦️typescript/🟦️.ts";
const slug = process.argv[2] ?? "";
const registry = loadOracleRegistry(repoRootFromHere()) as any;
const mine = (x: any) => JSON.stringify(x).includes(slug);
console.log("catalogs", registry.mutationCatalogs.filter(mine).map((c: any) => [c.id, c.vectors.length]));
console.log("manifests", registry.mutationManifests?.filter(mine).map((m: any) => m.mutations.length));
const breaches = mutationFixtureBreaches(registry).filter(mine);
console.log("breaches", breaches.length, breaches.slice(0, 2).map((b: any) => b.summary));
