import { resolveLanguageV1, type LanguageEnvironmentV1, type OsLanguageListV1 } from "../../../../../../../🔨️modules/⚙️runtime/🗣️language/🟦️.ts";

/** 🗣️ Picks a build language by the shared rule (`--language`, `SEMIO_LANGUAGE`, `LANGUAGE`, the locale variables, the operating system language list) and never assumes one: when nothing names an offered language the bilingual refusal is thrown. */
export function resolveBuildHelpLanguageV1(languages:readonly string[],args:readonly string[],environment:LanguageEnvironmentV1,osLanguages?:OsLanguageListV1):string{
 return resolveLanguageV1(languages,args,environment,osLanguages).language;
}
