import {readFactoryShardRosterV1} from "../../../../../../../💻️os/🔨️modules/🔌️plugin/📇️registry/🔎️discovery/🧩️factory-shards/🟦️.ts";

/** 🧩️ Keeps the authored factory owner while checking every colliding deployable shard. */
export function playgroundFactoryOwnersV1(candidates) {
  const groups = new Map();
  for (const candidate of candidates) {
    const id = candidate.manifest.package.metadata.component.package.slice(6);
    const group = groups.get(id) ?? [];
    group.push(candidate);
    groups.set(id, group);
  }
  const owners = [];
  for (const [id, group] of groups) {
    if (group.length === 1) { owners.push(group[0]); continue; }
    const reject = () => { throw Error(`Duplicate component identity: ${id}`); };
    const declared = group.map(candidate => ({candidate, roster: readFactoryShardRosterV1(candidate.manifest)})).filter(item => item.roster !== undefined);
    if (declared.length !== 1) reject();
    const {candidate: owner, roster} = declared[0];
    const ownerMetadata = owner.manifest.package.metadata.semio;
    if (/[\\:\x00-\x1f]/u.test(owner.path) || !owner.path.endsWith("/Cargo.toml") || owner.path.split("/").some(part => !part || part === "." || part === "..") || roster.length !== group.length - 1) reject();
    for (const row of roster) {
      const matches = group.filter(candidate => candidate.path === row.manifest);
      if (matches.length !== 1 || matches[0] === owner) reject();
      const shard = matches[0], pkg = shard.manifest.package, meta = pkg.metadata.semio;
      if (shard.buildCatalog !== owner.buildCatalog || pkg.name !== row.package || pkg.metadata.component.package !== owner.manifest.package.metadata.component.package || meta.role !== ownerMetadata.role || meta["component-kind"] !== ownerMetadata["component-kind"] || meta.playground?.length || !Array.isArray(shard.manifest.lib?.["crate-type"]) || !shard.manifest.lib["crate-type"].includes("cdylib")) reject();
    }
    owners.push(owner);
  }
  return owners;
}
