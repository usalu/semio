export type OcrRect = readonly [number, number, number, number];
export type OcrAffine = readonly [number, number, number, number, number, number];
export type OcrCustody = Readonly<{
  version: 1;
  document: string;
  appInstance: number;
  operation: string;
  generation: string;
  revision: readonly number[];
  page: number;
  geometry: Readonly<{
    mediaBox: OcrRect;
    cropBox: OcrRect;
    rotation: 0 | 90 | 180 | 270;
    userUnit: number;
    rasterWidth: number;
    rasterHeight: number;
    pixelToPage: OcrAffine;
  }>;
}>;
export function validOcrCustody(value: unknown): value is OcrCustody;
export function admitOcrCustody(claim: unknown, source: unknown): boolean;
