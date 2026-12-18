import type cases from "./🧬️idiom.cases.json";
import type { AuditResult } from "./📐️audit.mjs";

type Viewport = (typeof cases.geometry.viewports)[number];
export type Measured = Omit<AuditResult, "cells"> & {
  readonly viewport: string; readonly scheme: string; readonly screen: string; readonly cellCount: number;
  readonly boundingBoxMismatch: string[];
  readonly axe: { axeFailOursPass: number; axePassOursFail: number; axeFail: number; judged: number } | null;
};
export interface Stepped { readonly viewport: string; readonly scheme: string; readonly step: number; readonly overlap: number; readonly targets: number }
export interface Browser { close(): Promise<void> }

export const geometry: typeof cases.geometry;
export const base: () => string;
export const launch: () => Promise<Browser>;
export const viewports: () => Viewport[];
export const schemes: () => string[];
export const screens: () => string[];
export function measure(browser: Browser, vp: Viewport, scheme: string, list?: string[]): Promise<Measured[]>;
export function introduction(browser: Browser, vp: Viewport, scheme: string): Promise<Stepped[]>;
export function counts(entry: Measured): string;
