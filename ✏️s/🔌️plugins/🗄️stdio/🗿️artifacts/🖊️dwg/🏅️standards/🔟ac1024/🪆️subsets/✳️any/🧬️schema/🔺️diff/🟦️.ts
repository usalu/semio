export * from '../🟦️.ts';
import type { DwgApplicationHistory, DwgApplicationInfo, DwgAuxiliaryHeader, DwgClass, DwgDependency, DwgHeaderVariables, DwgIndexedPreview, DwgLogicalDrawing, DwgLogicalLayer, DwgLogicalObject, DwgRevisionHistory, DwgSummaryInfo, DwgTemplate } from '../🟦️.ts';

export interface DwgObjectPut {
  at?: number;
  object: DwgLogicalObject;
}

export interface DwgOwnedSplice {
  owner: number;
  at: number;
  remove: number;
  insert: number[];
}

export interface DwgObjectsDiff {
  put: DwgObjectPut[];
  removed: number[];
  owned: DwgOwnedSplice[];
  layers?: DwgLogicalLayer[];
  handleSeed?: number;
  currentLayer?: number;
}

export interface DwgDiff {
  version?: string;
  maintenanceVersion?: number;
  codepage?: number;
  drawing?: DwgLogicalDrawing;
  header?: DwgHeaderVariables;
  classes?: DwgClass[];
  dependencies?: DwgDependency[];
  summary?: DwgSummaryInfo;
  application?: DwgApplicationInfo;
  template?: DwgTemplate;
  auxiliaryHeader?: DwgAuxiliaryHeader;
  revisionHistory?: DwgRevisionHistory;
  preview?: DwgIndexedPreview;
  applicationHistory?: DwgApplicationHistory;
  objects?: DwgObjectsDiff;
}
