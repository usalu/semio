/** 📬️ Hands a finished image export batch out: one file as it is, several as one ZIP, `.pdf` items as the pages of one
 * document, `.dxf` items as one CAD drawing each, and clipboard items as PNG image and SVG text. Cancellation prevents further delivery. */
import type { IconRenderResult } from "@semio-tech/ui-react";
import { localeLanguageV1 } from "../../../🏛️ShellHost/📣️replay-refusal/🟦️.ts";
import { writeZip, writeZipCooperatively } from "../../../../../../../../../🔨️modules/🗜️deflate/🎒️zip/🟦️.ts";
import { writeIconDxf } from "../📐️dxf/🟦️.ts";
import { iconPdfPage, writeIconPdf, writeIconPdfCooperatively, type IconPdfPage } from "../📕️pdf/🟦️.ts";
import { iconExportText, runIconExportBatch, type IconExportOutcome } from "../🟦️.ts";

export interface IconExportFile {
  readonly filename: string;
  readonly mimeType: string;
  readonly bytes: Uint8Array;
}

export type IconExportArtifact =
  | ({ readonly kind: "file" } & IconExportFile)
  | { readonly kind: "page"; readonly filename: string; readonly page: IconPdfPage }
  | { readonly kind: "clipboard"; readonly png: Uint8Array; readonly svg: string };

type Rendered = IconRenderResult;
type Request = Readonly<Record<string, unknown>>;

const BUNDLE_STEMS = { en: "images", de: "bilder" } as const;

/** 🔡️ The bytes and media type a data URL carries. */
export function dataUrlBytes(dataUrl: string): Readonly<{ mimeType: string; bytes: Uint8Array }> {
  const match = /^data:([^;,]*)((?:;[^;,]*)*),/.exec(dataUrl);
  if (!match) throw new Error("Image export did not produce a data URL");
  const payload = dataUrl.slice(match[0].length);
  const bytes = match[2]!.split(";").includes("base64") ? Uint8Array.from(atob(payload), (character) => character.charCodeAt(0)) : new TextEncoder().encode(decodeURIComponent(payload));
  return { mimeType: match[1]!, bytes };
}

function iconExportFiles(artifacts: readonly IconExportArtifact[], locale: string): { stem: string; files: IconExportFile[]; pages: Extract<IconExportArtifact, { kind: "page" }>[] } {
  iconExportText("done", locale);
  const stem = BUNDLE_STEMS[localeLanguageV1(locale) as keyof typeof BUNDLE_STEMS];
  const pages = artifacts.flatMap((artifact) => (artifact.kind === "page" ? [artifact] : []));
  const files: IconExportFile[] = artifacts.flatMap((artifact) => (artifact.kind === "file" ? [{ filename: artifact.filename, mimeType: artifact.mimeType, bytes: artifact.bytes }] : []));
  return { stem, files, pages };
}

function iconZipMembers(files: readonly IconExportFile[]): { name: string; bytes: Uint8Array }[] {
  const memberKey = (name: string) => name.normalize("NFC").toLowerCase().normalize("NFC");
  const reserved = new Set(files.map(file => memberKey(file.filename)));
  const emitted = new Set<string>();
  return files.map(({ filename, bytes }) => {
    const key = memberKey(filename);
    if (!emitted.has(key)) {
      emitted.add(key);
      return { name: filename, bytes };
    }
    const dot = filename.lastIndexOf(".");
    const extensionStart = dot > filename.lastIndexOf("/") + 1 ? dot : filename.length;
    const base = filename.slice(0, extensionStart), extension = filename.slice(extensionStart);
    let number = 2, name = `${base} ${number}${extension}`;
    while (reserved.has(memberKey(name))) name = `${base} ${++number}${extension}`;
    reserved.add(memberKey(name));
    return { name, bytes };
  });
}

/** 🎁️ The one file a batch of files and pages downloads as, or null for none. */
export function bundleIconExports(artifacts: readonly IconExportArtifact[], locale: string): IconExportFile | null {
  const { stem, files, pages } = iconExportFiles(artifacts, locale);
  if (pages.length) files.push({ filename: pages.length === 1 ? pages[0]!.filename : stem + ".pdf", mimeType: "application/pdf", bytes: writeIconPdf(pages.map(entry => entry.page)) });
  return files.length < 2 ? files[0] ?? null : { filename: stem + ".zip", mimeType: "application/zip", bytes: writeZip(iconZipMembers(files)) };
}

async function bundleIconExportsCooperatively(artifacts: readonly IconExportArtifact[], locale: string, signal: AbortSignal, yieldToHost: () => Promise<void>): Promise<IconExportFile | null> {
  const { stem, files, pages } = iconExportFiles(artifacts, locale);
  signal.throwIfAborted();
  if (pages.length) files.push({ filename: pages.length === 1 ? pages[0]!.filename : stem + ".pdf", mimeType: "application/pdf", bytes: await writeIconPdfCooperatively(pages.map(entry => entry.page), { signal, yieldToHost }) });
  signal.throwIfAborted();
  return files.length < 2 ? files[0] ?? null : { filename: stem + ".zip", mimeType: "application/zip", bytes: await writeZipCooperatively(iconZipMembers(files), { signal, yieldToHost }) };
}

/** 🧩️ Renders one request into what its delivery needs. */
export async function renderIconExport(filename: string, request: Request, render: (request: Request) => Promise<Rendered>): Promise<IconExportArtifact> {
  const vector = async () => {
    const { svgMarkup } = await render({ ...request, format: "svg" });
    if (!svgMarkup) throw new Error("Image export did not produce a drawing");
    return svgMarkup;
  };
  if (request.delivery === "clipboard") {
    const svg = await vector();
    return { kind: "clipboard", svg, png: dataUrlBytes((await render({ ...request, format: "png" })).dataUrl).bytes };
  }
  if (filename.toLowerCase().endsWith(".pdf")) return { kind: "page", filename, page: iconPdfPage(await vector()) };
  if (filename.toLowerCase().endsWith(".dxf")) return { kind: "file", filename, mimeType: "image/vnd.dxf", bytes: writeIconDxf(await vector()) };
  return { kind: "file", filename, ...dataUrlBytes((await render(request)).dataUrl) };
}

/** 🚚️ Runs one export batch as a visible cancellable task and delivers its result. */
export async function deliverIconExport(
  items: readonly Readonly<{ filename: string; request: unknown }>[],
  host: Readonly<{
    owner: string;
    locale: () => string;
    current?: () => boolean;
    render: (request: Request, signal: AbortSignal) => Promise<Rendered>;
    download: (file: IconExportFile) => void;
    copy: (png: Uint8Array, svg: string) => Promise<void>;
    yieldToHost: () => Promise<void>;
    announce?: (text: string, outcome?: IconExportOutcome, warning?: boolean) => void;
  }>,
): Promise<IconExportOutcome> {
  type Code = NonNullable<IconRenderResult["diagnostics"]>[number]["code"];
  const artifacts: { artifact: IconExportArtifact; diagnostics: ReadonlySet<Code> }[] = [];
  const delivered = new Set<Code>();
  const current = host.current ?? (() => true);
  const copies = items.some((item) => (item.request as Request | null)?.delivery === "clipboard");
  const notices = (locale: string) => [
    delivered.has("source-mesh-approximation") && iconExportText("approximate", locale),
    delivered.has("native-bore-fallback") && iconExportText("nativeBoreFallback", locale),
    delivered.has("texture-mask-approximation") && iconExportText("textureMaskApproximation", locale),
  ].filter(Boolean).join(" ");
  const announce = (text: string, state: IconExportOutcome, locale: string) => {
    const notice = notices(locale);
    if (current()) host.announce?.(text + (notice ? " " + notice : ""), state, notice ? true : undefined);
  };
  let finalized = false;
  const { outcome } = await runIconExportBatch(items.map((item) => ({ filename: item.filename, request: item })), {
    owner: host.owner, locale: host.locale,
    render: async (item, signal) => {
      const diagnostics = new Set<Code>();
      const artifact = await renderIconExport(item.filename, item.request as Request, (request) => {
        signal.throwIfAborted();
        if (!current()) throw new DOMException("Export owner retired", "AbortError");
        return host.render(request, signal).then(result => {
          for (const diagnostic of result.diagnostics ?? []) diagnostics.add(diagnostic.code);
          return result;
        });
      });
      return { artifact, diagnostics };
    },
    deliver: (_filename, result) => void artifacts.push(result),
    yieldToHost: host.yieldToHost,
    finalize: async (outcome, reason, signal) => {
      const active = () => !signal.aborted && current();
      const locale = host.locale();
      try {
        await host.yieldToHost();
        if (!active()) return "cancelled";
        const file = await bundleIconExportsCooperatively(artifacts.map(row => row.artifact), locale, signal, host.yieldToHost);
        await host.yieldToHost();
        if (!active()) return "cancelled";
        if (file) {
          host.download(file);
          for (const row of artifacts) if (row.artifact.kind !== "clipboard") for (const code of row.diagnostics) delivered.add(code);
          if (outcome === "done") announce(iconExportText("delivered", locale).replace("{file}", () => file.filename), "done", locale);
        }
        for (const row of artifacts) {
          const artifact = row.artifact;
          if (artifact.kind !== "clipboard") continue;
          if (!active()) return "cancelled";
          await host.copy(artifact.png, artifact.svg);
          if (!active()) return "cancelled";
          for (const code of row.diagnostics) delivered.add(code);
          if (outcome === "done") announce(iconExportText("copied", locale), "done", locale);
        }
        if (outcome === "failed") announce(iconExportText("failed", locale) + (reason ? ": " + reason : ""), "failed", locale);
        finalized = true;
        return outcome;
      } catch (error) {
        if (!active()) return "cancelled";
        announce(iconExportText(copies ? "copyFailed" : "failed", locale) + ": " + (error instanceof Error ? error.message : String(error)), "failed", locale);
        finalized = true;
        return "failed";
      }
    },
    announce: (text, ended) => {
      if ((!ended || ended === "cancelled" || !finalized) && current()) host.announce?.(text, ended);
    },
  });
  return outcome;
}
