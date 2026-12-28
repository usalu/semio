import type { XlsxCellValue, XlsxSheet } from '../📸️snapshot/🟦️.ts';
import type { XmlDocument, XmlNode } from '@semio-tech/stdio-xml/standards/1.0/subsets/base/schema/snapshot';
import type { XmlDiff } from '@semio-tech/stdio-xml/standards/1.0/subsets/base/schema/diff';
export type { XlsxCellAddress } from './🧭️cell-address/🟦️.ts';
export type { XlsxCellVacancyAddress, XlsxWorksheetAddress } from './🧭️cell-vacancy-address/🟦️.ts';
import type { XlsxCellAddress } from './🧭️cell-address/🟦️.ts';
import type { XlsxCellVacancyAddress, XlsxWorksheetAddress } from './🧭️cell-vacancy-address/🟦️.ts';

/** 🧩️ Everything the workbook holds for one sheet beyond its typed cells; written verbatim so a removed sheet returns exactly as it stood. */
export interface XlsxSheetSlot {
  readonly entry: XmlNode;
  readonly relationship: { readonly id: string; readonly relType: string; readonly target: string; readonly targetMode: 'internal' | 'external' };
  readonly part_path: string;
  readonly content_type: string;
  readonly document: XmlDocument;
  readonly part_relationships: readonly { readonly id: string; readonly relType: string; readonly target: string; readonly targetMode: 'internal' | 'external' }[];
  readonly workbook_metadata?: readonly { readonly index: number; readonly before: XmlNode; readonly after: XmlNode }[];
  readonly placement?: { readonly sheet_child_index: number; readonly relationship_index: number; readonly part_index: number; readonly override_index?: number; readonly override_content_type?: string; readonly owner_index?: number };
}

type SetCellPayload = { address: XlsxCellAddress; value: XlsxCellValue; node?: XmlNode };
type InsertCellPayload = { address: XlsxCellVacancyAddress; value: XlsxCellValue; node?: XmlNode };
type SharedFormulaMember = { row: number; column: number };
type SharedFormulaAnchor = { setAnchor: Required<SetCellPayload>; insertAnchor?: never } | { setAnchor?: never; insertAnchor: Required<InsertCellPayload> };

/** 🧬️ Records the dynamic-array metadata one anchor creation added. */
export interface XlsxDynamicMetadataReceipt {
  partPath: string;
  relationshipId: string;
  cmIndex: number;
  partIndex: number | null;
  relationshipIndex: number | null;
  overrideIndex: number | null;
  typeIndex: number | null;
  futureIndex: number | null;
  cellIndex: number | null;
}

/** 🧬️ Canonical XLSX mutation union. */
export type XlsxMutation =
  | { mutation: 'insertSheet'; sheet: XlsxSheet; index?: number; slot?: XlsxSheetSlot }
  | { mutation: 'removeSheet'; name: string }
  | { mutation: 'renameSheet'; name: string; newName: string }
  | { mutation: 'moveSheet'; name: string; index: number }
  | { mutation: 'setWorksheetPane'; worksheet: XlsxWorksheetAddress; workbookViewId: number; revision: string; freeze: boolean; restore?: { revision: string; document: XmlDiff } }
  | ({ mutation: 'setCell' } & SetCellPayload)
  | ({ mutation: 'insertCell' } & InsertCellPayload)
  | { mutation: 'removeCell'; address: XlsxCellAddress; keepRow?: boolean }
  | { mutation: 'insertSharedString'; value: string; index?: number; node?: XmlNode }
  | { mutation: 'removeSharedString'; index: number }
  | { mutation: 'setSharedString'; index: number; value: string; node?: XmlNode }
  | { mutation: 'setRelationship'; owner: string; id: string; relType: string; target: string; external?: boolean; index?: number }
  | { mutation: 'removeRelationship'; owner: string; id: string }
  | { mutation: 'setContentType'; isOverride?: boolean; name: string; contentType: string; index?: number }
  | { mutation: 'removeContentType'; isOverride?: boolean; name: string }
  | { mutation: 'setCalculationProperties'; partPath: string; node?: XmlNode; index?: number }
  | { mutation: 'replaceArrayCells'; worksheet: XlsxWorksheetAddress; firstRow: number; firstCol: number; lastRow: number; lastCol: number; cells: readonly { row: number; column: number; value: XlsxCellValue }[]; restore?: XmlNode }
  | { mutation: 'updateArrayFormula'; address: XlsxCellAddress; formula?: string; cache?: readonly XlsxCellValue[]; restore?: readonly { path: readonly number[]; node: XmlNode }[] }
  | { mutation: 'createArrayFormula'; worksheet: XlsxWorksheetAddress; firstRow: number; firstCol: number; lastRow: number; lastCol: number; formula: string }
  | { mutation: 'setArrayAnchor'; worksheet: XlsxWorksheetAddress; firstRow: number; firstCol: number; lastRow: number; lastCol: number; rowIndex?: number; childIndex: number; resultRevision: string; formula?: string; metadataCell?: number; metadataEdit?: XlsxDynamicMetadataReceipt }
  | ({ mutation: 'restoreSharedFormula'; followers: readonly [Required<SetCellPayload>, ...Required<SetCellPayload>[]]; members: readonly [SharedFormulaMember, ...SharedFormulaMember[]] } & SharedFormulaAnchor);
