import type cases from "./🧬️idiom.cases.json";
import type { AuditResult } from "./📐️audit.mjs";

type Viewport = (typeof cases.geometry.viewports)[number];
export type Measured = Omit<AuditResult, "cells" | "drawn"> & {
  readonly viewport: string; readonly scheme: string; readonly screen: string; readonly cellCount: number;
  readonly boundingBoxMismatch: string[];
  readonly axe: { axeFailOursPass: number; axePassOursFail: number; axeFail: number; judged: number } | null;
};
export interface Stepped { readonly viewport: string; readonly scheme: string; readonly step: number; readonly overlap: number; readonly targets: number }
export interface ProbePage { setContent(html: string): Promise<void>; evaluate<A, R>(fn: (arg: A) => R, arg: A): Promise<R>; close(): Promise<void> }
export interface Browser { close(): Promise<void>; newPage(): Promise<ProbePage> }

export const geometry: typeof cases.geometry;
export const judged: typeof cases.geometry & { judge: string };
export const base: () => string;
export const launch: () => Promise<Browser>;
export const viewports: () => Viewport[];
export const schemes: () => string[];
export const screens: () => string[];
export const played: (browser: Browser) => Promise<unknown>;
export function measure(browser: Browser, vp: Viewport, scheme: string, list?: string[]): Promise<Measured[]>;
export function introduction(browser: Browser, vp: Viewport, scheme: string): Promise<Stepped[]>;
export function counts(entry: Measured): string;
export interface Selected { readonly chosen: number; readonly slowestAction: number; readonly slowestFrame: number; readonly scored: boolean }
export function matchingSelects(browser: Browser, vp: Viewport | { name: string; width: number; height: number; class: string }, mode: string): Promise<Selected>;
