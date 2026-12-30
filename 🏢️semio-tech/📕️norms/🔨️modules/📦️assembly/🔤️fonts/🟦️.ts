import type {BrowserArtifactSource} from "../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/📦️distribution/🟦️.ts";
import type {RepositoryArtifactV1} from "../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/📦️artifacts/🟦️.ts";
import fontSchema from "../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🔤️fonts/👓️reading/🧬️schema/🔣️.json" with {type:"json"};

export const NORMS_FONT_ARTIFACT_OWNER = fontSchema.definitions.Protocol.const.owner;

/** 🔤️ Routes the held cut font output to the font mount already declared by the browser distribution. */
export function normsReleaseFontSourcesV1(sources:readonly BrowserArtifactSource[], font:Pick<RepositoryArtifactV1,"owner"|"path">):readonly BrowserArtifactSource[] {
  const fonts = sources.filter(source => source.owner === NORMS_FONT_ARTIFACT_OWNER);
  if (font.owner !== NORMS_FONT_ARTIFACT_OWNER || fonts.length !== 1 || sources.filter(source => source.destination === fonts[0]!.destination).length !== 1)
    throw Error("The Norms release requires exactly one owned font mount");
  return sources.map(source => source === fonts[0] ? {...source,root:font.path} : source);
}
