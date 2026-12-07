/** 📊️ Xlsx viewer (ecma-376/🌉️transitional) — sparse worksheet-grid view model. */
export interface XlsxWorksheetGrid {
  sheetName: string;
  rowCount: number;
  columnCount: number;
}

export interface XlsxMainViewModel {
  windowKindId: "framework.window.table";
  bodyKey: "framework.window.table";
  sheet: XlsxWorksheetGrid | null;
}

export const XLSX_MAIN_WINDOW_KIND_ID = "framework.window.table" as const;
export const XLSX_MAIN_BODY_KEY = "framework.window.table" as const;

/** 🗂️ The separate worksheet navigator. */
export interface XlsxNavigatorViewModel {
  readonly windowKindId: "framework.window.tree";
  readonly bodyKey: "framework.window.tree";
  readonly sheets: readonly string[];
}

export const XLSX_NAVIGATOR_WINDOW_KIND_ID = "framework.window.tree" as const;
export const XLSX_NAVIGATOR_BODY_KEY = "framework.window.tree" as const;
