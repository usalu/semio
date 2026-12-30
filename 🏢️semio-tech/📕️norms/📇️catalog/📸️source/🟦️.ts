import { join, posix } from "node:path";
import { parseComponentSourceOwnerV1 } from "../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🔎️discovery/🟦️.ts";
import { readArtifactBytesV1 } from "../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/📦️distribution/📋️inventory/🟦️.ts";
import { artifactsStorageSchema } from "../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/📦️artifacts/🟦️.ts";
import { withVerifiedCheckoutSnapshotV1 } from "../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";
import { normsCatalogPublicationV1, requireNormsCatalogDeclarationV1 } from "../🟦️.ts";

export const NORMS_RELEASE_LICENSE_PATH = "LICENSE.md";

type NormsSource = Readonly<{
  root: string;
  digest: string;
  requireFiles: (paths: readonly string[]) => Promise<void>;
  publication: ReturnType<typeof requireNormsCatalogDeclarationV1>;
  components: readonly (ReturnType<typeof parseComponentSourceOwnerV1> & { directoryName: string })[];
}>;

/** 🧭️ Locates the Cargo manifests in the authored Norms publication. */
export function normsComponentManifestPathsV1(publication = normsCatalogPublicationV1()): string[] {
  return publication.contributions.flatMap(row => row.packageRoots).map(root => posix.join(root, "📦️packages", "🦀️rust", "Cargo.toml"));
}

/** 📸️ Holds one verified checkout and resolves the declared Norms owners from its regular manifests. */
export function withNormsReleaseSourceV1<T>(workspace: string, digest: string, signal: AbortSignal, body: (source: NormsSource) => Promise<T>): Promise<T> {
  return withVerifiedCheckoutSnapshotV1({ workspace, digest, signal }, async cut => {
    const declaration = posix.join(normsCatalogPublicationV1().ownerRoot, "🔣️.json");
    await cut.requireFiles([declaration, NORMS_RELEASE_LICENSE_PATH]);
    const bytes = await readArtifactBytesV1(join(cut.root, declaration), artifactsStorageSchema.definitions.Protocol.const.maximumManifestBytes, signal);
    const publication = requireNormsCatalogDeclarationV1(JSON.parse(new TextDecoder("utf-8", { fatal: true }).decode(bytes)));
    const manifests = normsComponentManifestPathsV1(publication);
    await cut.requireFiles(manifests);
    const components = manifests.map(manifest => {
      const owner = parseComponentSourceOwnerV1(join(cut.root, manifest), cut.root);
      if (!owner.directoryName) throw Error(`${owner.pluginId}: a deployed Norms component directory is required`);
      return Object.freeze({ ...owner, directoryName: owner.directoryName });
    });
    if (new Set(components.map(owner => owner.pluginId)).size !== components.length) throw Error("The Norms release requires one package per component");
    return body(Object.freeze({ root: cut.root, digest: cut.digest, requireFiles: cut.requireFiles, publication, components: Object.freeze(components) }));
  });
}
