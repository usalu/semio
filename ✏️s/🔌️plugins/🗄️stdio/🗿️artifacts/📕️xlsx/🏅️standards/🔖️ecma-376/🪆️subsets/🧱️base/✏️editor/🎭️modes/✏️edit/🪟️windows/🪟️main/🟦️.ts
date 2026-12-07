/** 📊️ One worksheet grid projected from canonical SpreadsheetML. */
export interface XlsxWorksheetGrid {
  readonly sheetName: string;
  readonly rowCount: number;
  readonly columnCount: number;
}

/** ✏️ The worksheet window exposes the selected windowed A1 grid, including blank coordinates. */
export interface XlsxMainViewModel {
  readonly windowKindId: 'framework.window.table';
  readonly bodyKey: 'framework.window.table';
  readonly sheet: XlsxWorksheetGrid | null;
}

/** ✏️ Revision-bound occupied-cell update or vacant-cell insertion. */
export interface XlsxSetCell {
  readonly sheetName: string;
  readonly row: number;
  readonly column: number;
  readonly revision: string;
  readonly value: string;
}

export const XLSX_MAIN_WINDOW_KIND_ID = 'framework.window.table' as const;
export const XLSX_MAIN_BODY_KEY = 'framework.window.table' as const;

/** 🗂️ The separate worksheet navigator. */
export interface XlsxNavigatorViewModel {
  readonly windowKindId: "framework.window.tree";
  readonly bodyKey: "framework.window.tree";
  readonly sheets: readonly string[];
}

export const XLSX_NAVIGATOR_WINDOW_KIND_ID = "framework.window.tree" as const;
export const XLSX_NAVIGATOR_BODY_KEY = "framework.window.tree" as const;
