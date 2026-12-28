import type { FileChooser, Locator, Page } from "playwright";

interface SvgTreeLocator {
  first(): SvgTreeLocator;
  locator(selector: string): SvgTreeLocator;
  isVisible(): Promise<boolean>;
  waitFor(options: { state: "visible"; timeout: number }): Promise<void>;
  getAttribute(name: string): Promise<string | null>;
  click(options: { timeout: number }): Promise<void>;
}

interface SvgTreePage {
  locator(selector: string): SvgTreeLocator;
  waitForFunction(test: (count: number) => boolean, count: number, options: { timeout: number }): Promise<unknown>;
}

interface ImportedSvgTree<T> {
  panel: T;
  root: T;
  child: T;
}

interface SvgImportEvidence {
  count: number;
  file: string;
  size: number;
  selected: { name: string; size: number }[];
  observation: {
    expanded: string | null;
    logicalCount: string | null;
    encodedCommands: number;
    guestTurns: number;
    commandPageBytes: number;
    committedFrames: number;
  } | null;
}

export function waitImportedSvgTree(page: SvgTreePage, count: number, timeout?: number): Promise<ImportedSvgTree<SvgTreeLocator>>;
export function uploadSvgAndWaitForTree(
  page: Page,
  chooser: FileChooser,
  file: { name: string; mimeType: string; buffer: Buffer },
  count: number,
  record: (evidence: SvgImportEvidence) => void,
): Promise<ImportedSvgTree<Locator>>;
