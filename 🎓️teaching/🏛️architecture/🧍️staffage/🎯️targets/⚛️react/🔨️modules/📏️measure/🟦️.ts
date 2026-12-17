/** 📏️ Localized, human-scale display of model measurements. */
import type { Language } from "@teaching/staffage";

type Unit = readonly [threshold: number, factor: number, symbol: string];
const LENGTH: readonly Unit[] = [[1000, 0.001, "km"], [1, 1, "m"], [0.01, 100, "cm"], [0, 1000, "mm"]];
const MASS: readonly Unit[] = [[1000, 0.001, "t"], [1, 1, "kg"], [0.001, 1000, "g"], [0, 1000000, "mg"]];
const POWER: readonly Unit[] = [[1000000, 0.000001, "MW"], [1000, 0.001, "kW"], [0, 1, "W"]];

const display: Record<Language, Intl.NumberFormat> = {
  en: new Intl.NumberFormat("en", { maximumSignificantDigits: 3 }),
  de: new Intl.NumberFormat("de", { maximumSignificantDigits: 3 }),
};

function measurement(value: number, language: Language, units: readonly Unit[]): string {
  const rounded = Number(Math.abs(value).toPrecision(3));
  const [, factor, symbol] = value === 0 ? units.find(([, factor]) => factor === 1)! : units.find(([threshold]) => rounded >= threshold)!;
  return `${display[language].format(value * factor)} ${symbol}`;
}

/** 📐️ A length supplied in metres. */
export const length = (metres: number, language: Language): string => measurement(metres, language, LENGTH);
/** ⚖️ A mass supplied in kilograms. */
export const mass = (kilograms: number, language: Language): string => measurement(kilograms, language, MASS);
/** 🔌️ A power supplied in watts. */
export const power = (watts: number, language: Language): string => measurement(watts, language, POWER);
