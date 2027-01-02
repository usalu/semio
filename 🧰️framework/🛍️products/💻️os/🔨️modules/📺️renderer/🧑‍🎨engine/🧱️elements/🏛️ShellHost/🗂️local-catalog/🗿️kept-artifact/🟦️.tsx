import * as React from "../../../⚛️react-port/🟦️.ts";
import { artifactRefUri, dialectCoordinate, parseSurfaceAppId, type AppDefinition } from "@semio-tech/framework";
import type { LocalDocument } from "@semio-tech/framework/config/mutations";
import { compareLocalFileOrderV1 } from "../file-order.ts";
import { SharedBorderRow, sharedBorderlessBoxProps, type UIDialogFieldBinding } from "@semio-tech/ui-react";
import { localizedLabelTextV1 } from "../../📣️replay-refusal/🟦️.ts";

export type KeptArtifactPluginV1 = Readonly<{ handle: Readonly<{ pluginId: string }>; manifest: Readonly<{ apps: readonly AppDefinition[] }>; catalogModule?: unknown }>;
export type KeptArtifactChoiceV1 = Readonly<{ document: LocalDocument; plugin: KeptArtifactPluginV1; value: string }>;

/** 🗂️ Only uniquely retained rows with an exact loaded app and dialect can become choices. */
export function keptArtifactChoicesV1(documents: readonly LocalDocument[], plugins: readonly KeptArtifactPluginV1[], retiring: ReadonlySet<string>, coordinate: string): KeptArtifactChoiceV1[] {
  const bounded = (text: string, maximum: number) => text.length > 0 && text.trim() === text && new TextEncoder().encode(text).length <= maximum && !/[\p{Cc}]/u.test(text);
  const counts = new Map<string, number>();
  for (const document of documents) counts.set(document.documentId, (counts.get(document.documentId) ?? 0) + 1);
  return documents.flatMap((document) => {
    const surface = document.surface;
    if (!surface || counts.get(document.documentId) !== 1 || retiring.has(surface.pluginId) || !bounded(document.documentId, 1024) || /[!\s\p{Cc}]/u.test(document.documentId) || !bounded(document.schema, 1024) || !bounded(document.target, 4096) || (document.name !== "" && !bounded(document.name, 1024)) || !bounded(surface.pluginId, 256)) return [];
    const owners = plugins.filter((entry) => entry.catalogModule === undefined && entry.handle.pluginId === surface.pluginId);
    if (owners.length !== 1) return [];
    const plugin = owners[0]!;
    const apps = plugin.manifest.apps.filter((entry) => entry.id === surface.appId);
    if (apps.length !== 1 || !(apps[0]!.role === "editor" || apps[0]!.role === "viewer") || apps[0]!.io?.artifactSchema !== document.schema || !apps[0]!.dialect) return [];
    try {
      const parsed = parseSurfaceAppId(surface.appId);
      if (parsed.role !== apps[0]!.role) return [];
      const dialect = parsed.dialect;
      if (dialectCoordinate(dialect) !== coordinate || dialectCoordinate(apps[0]!.dialect!) !== coordinate) return [];
      return [{ document, plugin, value: artifactRefUri({ artifactId: document.documentId, dialect }) }];
    } catch { return []; }
  }).sort((a, b) => compareLocalFileOrderV1(a.document, b.document));
}

/** 🔒️ Compares the selected row and plugin generation with current host authority. */
export function sameKeptArtifactChoiceV1(before: KeptArtifactChoiceV1, after: KeptArtifactChoiceV1): boolean {
  const a = before.document, b = after.document;
  return before.value === after.value && before.plugin.handle === after.plugin.handle && a.documentId === b.documentId && a.schema === b.schema && a.name === b.name && a.storage === b.storage && a.target === b.target && a.admittedAtMs === b.admittedAtMs && a.surface?.pluginId === b.surface?.pluginId && a.surface?.appId === b.surface?.appId;
}

const labels = { results: { en: "Saved files", de: "Gespeicherte Dateien" }, search: { en: "Search saved files", de: "Gespeicherte Dateien suchen" }, previous: { en: "Previous", de: "Zurück" }, next: { en: "Next", de: "Weiter" }, empty: { en: "No matching saved files", de: "Keine passenden gespeicherten Dateien" }, page: { en: "Page", de: "Seite" } } as const;

/** 🔎️ A bounded keyboard-accessible local file selector. */
export function KeptArtifactFieldV1({ choices, locale, value, field, onChange }: Readonly<{ choices: readonly KeptArtifactChoiceV1[]; locale: string; value: unknown; field?: UIDialogFieldBinding; onChange: (value: string) => void }>): React.ReactElement {
  const groupName = React.useId();
  const [query, setQuery] = React.useState("");
  const [page, setPage] = React.useState(0);
  const text = (key: keyof typeof labels) => localizedLabelTextV1(labels[key], locale);
  const search = query.replace(/^\p{White_Space}+|\p{White_Space}+$/gu, "").toLowerCase();
  const matched = choices.filter(({ document }) => document.name.toLowerCase().includes(search) || document.documentId.toLowerCase().includes(search));
  const pageSize = 20;
  const last = Math.max(0, Math.ceil(matched.length / pageSize) - 1);
  const current = Math.min(page, last);
  const pageButton = "min-h-7 min-w-0 flex-auto px-single py-1 [overflow-wrap:anywhere] pointer-coarse:min-h-11";
  const updateQuery = (input: string) => {
    const encoder = new TextEncoder();
    let value = "";
    for (const character of input) {
      if (encoder.encode(value + character).length > 256) break;
      value += character;
    }
    setQuery(value);
    setPage(0);
  };
  return <SharedBorderRow orientation="vertical" className="text-sm">
    <input {...sharedBorderlessBoxProps} data-shared-border-cell="" type="search" maxLength={256}
      className="min-h-7 min-w-0 bg-transparent px-single py-1 pointer-coarse:min-h-11"
      aria-label={text("search")} value={query} onChange={(event) => updateQuery(event.currentTarget.value)} />
    <SharedBorderRow framed={false} orientation="vertical" role="radiogroup"
      scrollable={{ frameClassName: "max-h-[min(30vh,16rem)]", frameData: { "data-shared-border-cell": "" } }}
      aria-label={field ? undefined : text("results")} aria-labelledby={field?.labelledBy} aria-required={field?.required} id={field?.id}>
      {matched.slice(current * pageSize, (current + 1) * pageSize).map((choice) =>
        <label key={choice.value} data-shared-border-cell="" className="flex min-h-7 min-w-0 items-center px-single py-1 pointer-coarse:min-h-11">
          <input type="radio" name={field?.id ?? groupName} value={choice.value} checked={value === choice.value}
            className="me-single shrink-0" onChange={() => onChange(choice.value)} />
          <span className="min-w-0 [overflow-wrap:anywhere]">{choice.document.name || choice.document.documentId}</span>
        </label>
      )}
      {matched.length === 0 && <p role="status" data-shared-border-cell="" className="px-single py-1">{text("empty")}</p>}
    </SharedBorderRow>
    {last > 0 && <SharedBorderRow framed={false} wrap data-shared-border-cell="">
      <button {...sharedBorderlessBoxProps} data-shared-border-cell="" className={pageButton} type="button" disabled={current === 0} onClick={() => setPage(current - 1)}>{text("previous")}</button>
      <span data-shared-border-cell="" aria-live="polite" className="flex min-w-0 flex-auto items-center justify-center px-single py-1">{text("page")} {current + 1} / {last + 1}</span>
      <button {...sharedBorderlessBoxProps} data-shared-border-cell="" className={pageButton} type="button" disabled={current === last} onClick={() => setPage(current + 1)}>{text("next")}</button>
    </SharedBorderRow>}
  </SharedBorderRow>;
}
