/** 📬️ Hands a finished image export batch out: one file as it is, several as one ZIP, `.pdf` items as the pages of one
 * document, `.dxf` items as one CAD drawing each, and clipboard items as PNG image and SVG text. A cancelled batch hands out nothing. */
import { localeLanguageV1 } from "../../../🏛️ShellHost/📣️replay-refusal/🟦️.ts";
import { writeZip } from "../../../../../../../../../🔨️modules/🗜️deflate/🎒️zip/🟦️.ts";
import { writeIconDxf } from "../📐️dxf/🟦️.ts";
import { iconPdfPage, writeIconPdf, type IconPdfPage } from "../📕️pdf/🟦️.ts";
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

type Rendered = Readonly<{ dataUrl: string; svgMarkup?: string }>;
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

/** 🎁️ The one file a batch of files and pages downloads as, `null` for none. */
export function bundleIconExports(artifacts: readonly IconExportArtifact[], locale: string): IconExportFile | null {
  iconExportText("done", locale);
  const stem = BUNDLE_STEMS[localeLanguageV1(locale) as keyof typeof BUNDLE_STEMS];
  const pages = artifacts.flatMap((artifact) => (artifact.kind === "page" ? [artifact] : []));
  const files: IconExportFile[] = artifacts.flatMap((artifact) => (artifact.kind === "file" ? [{ filename: artifact.filename, mimeType: artifact.mimeType, bytes: artifact.bytes }] : []));
  if (pages.length > 0) files.push({ filename: pages.length === 1 ? pages[0]!.filename : `${stem}.pdf`, mimeType: "application/pdf", bytes: writeIconPdf(pages.map((entry) => entry.page)) });
  if (files.length < 2) return files[0] ?? null;
  return { filename: `${stem}.zip`, mimeType: "application/zip", bytes: writeZip(files.map((file) => ({ name: file.filename, bytes: file.bytes }))) };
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

/** 📋️ Puts one drawing on the system clipboard, as image for pictures and as SVG source for text. */
export async function writeDrawingToClipboard(png: Uint8Array, svg: string): Promise<void> {
  if (typeof ClipboardItem === "undefined" || !globalThis.navigator?.clipboard?.write) throw new Error("This browser cannot write images to the clipboard");
  await navigator.clipboard.write([new ClipboardItem({ "image/png": new Blob([png.slice()], { type: "image/png" }), "text/plain": new Blob([svg], { type: "text/plain" }) })]);
}

/** 🚚️ Runs one export batch as a visible cancellable task and delivers its result. */
export async function deliverIconExport(
  items: readonly Readonly<{ filename: string; request: unknown }>[],
  host: Readonly<{
    owner: string;
    locale: () => string;
    render: (request: Request, signal: AbortSignal) => Promise<Rendered>;
    download: (file: IconExportFile) => void;
    copy: (png: Uint8Array, svg: string) => Promise<void>;
    yieldToHost: () => Promise<void>;
    announce?: (text: string, outcome?: IconExportOutcome) => void;
  }>,
): Promise<IconExportOutcome> {
  const artifacts: IconExportArtifact[] = [];
  const copies = items.some((item) => (item.request as Request | null)?.delivery === "clipboard");
  const { outcome } = await runIconExportBatch(items.map((item) => ({ filename: item.filename, request: item })), {
    owner: host.owner,
    locale: host.locale,
    render: (item, signal) =>
      renderIconExport(item.filename, item.request as Request, (request) => {
        signal.throwIfAborted();
        return host.render(request, signal);
      }),
    deliver: (_filename, artifact) => void artifacts.push(artifact),
    yieldToHost: host.yieldToHost,
    announce: (text, ended) => {
      if (ended !== "done") host.announce?.(text, ended);
    },
  });
  if (outcome === "cancelled") return outcome;
  const locale = host.locale();
  try {
    const file = bundleIconExports(artifacts, locale);
    if (file) {
      host.download(file);
      if (outcome === "done") host.announce?.(iconExportText("delivered", locale).replace("{file}", () => file.filename), "done");
    }
    for (const artifact of artifacts) {
      if (artifact.kind !== "clipboard") continue;
      await host.copy(artifact.png, artifact.svg);
      host.announce?.(iconExportText("copied", locale), "done");
    }
    return outcome;
  } catch (error) {
    host.announce?.(`${iconExportText(copies ? "copyFailed" : "failed", locale)}: ${error instanceof Error ? error.message : String(error)}`, "failed");
    return "failed";
  }
}
