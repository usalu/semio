/** 🧩️ What installed flow extensions say to people: translated operator names, summaries and channels, and one palette row per problem an extension has.
 *
 * 🧱️ Child module of {@link ../🟦️.tsx | NodeGraph}. The data rides the app catalogue.
 */

import { localizedLabelTextV1 } from "../../🏛️ShellHost/📣️replay-refusal/🟦️.ts";
import { type AppCatalogue, type AppCatalogueText, type AppCatalogueTranslation } from "@semio-tech/framework";
import type { FlowCatalogueGroup, FlowCatalogueSection } from "../🪄️catalogue-spotlight/🟦️.tsx";

export type CatalogueProblem = { readonly sectionId: string; readonly title: string; readonly message: string };

/** 🌐️ The text in the language of the interface. */
export function catalogueText(text: AppCatalogueText, language: string): string {
  return localizedLabelTextV1({ en: text.en, de: text.de }, language);
}

/** 🗂️ Every installed extension's translations by operator, schema or template id. */
export function catalogueTranslations(catalogue: AppCatalogue | undefined): ReadonlyMap<string, AppCatalogueTranslation> {
  return new Map((catalogue?.extensions ?? []).flatMap((extension) => Object.entries(extension.translations ?? {})));
}

/** 📨️ The operator-table payload part that carries the extensions' translations to a canvas, which installs no manifests. */
export function presentedTranslationParts(catalogue: AppCatalogue | undefined): string[] {
  const translations = catalogueTranslations(catalogue);
  return translations.size === 0 ? [] : [JSON.stringify(Object.fromEntries(translations))];
}

/** 🔑️ The id a palette row is translated under: its operator, its export format, or its widget kind. */
export function catalogueItemKey(item: { readonly kind: string; readonly neuronKind?: string; readonly format?: string }): string {
  return item.neuronKind ?? (item.format ? `${item.kind}:${item.format}` : item.kind);
}

/** 🔤️ The sections with each title, name and summary in the language of the interface. */
export function localizeCatalogueSections(sections: readonly FlowCatalogueSection[], catalogue: AppCatalogue | undefined, language: string): readonly FlowCatalogueSection[] {
  const translations = catalogueTranslations(catalogue);
  if (translations.size === 0) return sections;
  const group = <T extends FlowCatalogueGroup>(entry: T): T => {
    const title = translations.get(`section:${entry.id}`)?.name;
    return {
      ...entry,
      title: title ? catalogueText(title, language) : entry.title,
      items: entry.items?.map((item) => {
        const translation = translations.get(catalogueItemKey(item));
        return translation ? { ...item, name: translation.name ? catalogueText(translation.name, language) : item.name, summary: translation.summary ? catalogueText(translation.summary, language) : item.summary } : item;
      }),
      groups: entry.groups?.map(group),
    };
  };
  return sections.map(group);
}

/** 🩺️ One row per extension problem, under the first section of that extension, whether or not it has items. */
export function catalogueProblems(sections: readonly FlowCatalogueSection[], catalogue: AppCatalogue | undefined, language: string): readonly CatalogueProblem[] {
  return (catalogue?.diagnostics ?? []).map((diagnostic) => {
    const section = sections.find((entry) => entry.id === diagnostic.extensionId || entry.id.startsWith(`${diagnostic.extensionId}/`));
    const extension = catalogue?.extensions?.find((entry) => entry.id === diagnostic.extensionId);
    return { sectionId: section?.id ?? diagnostic.extensionId, title: extension?.name ?? section?.title ?? diagnostic.extensionId, message: catalogueText(diagnostic.message, language) };
  });
}
