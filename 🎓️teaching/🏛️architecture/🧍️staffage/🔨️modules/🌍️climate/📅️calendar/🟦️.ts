/** 📅️ Civil dates shared by the conditions address and export commands. */
import type { CivilCalendar } from "../../../🧬️schema/🌍️climate/🟦️.ts";

/** 🌍️ The site's civil date at an instant, with noon as its reference hour. */
export function localCivilCalendar(timeZone: string, instant: Date = new Date()): CivilCalendar {
  const parts = Object.fromEntries(new Intl.DateTimeFormat("en-GB", { timeZone, year: "numeric", month: "numeric", day: "numeric" }).formatToParts(instant).map(({ type, value }) => [type, Number(value)]));
  return { year: parts.year!, month: parts.month!, day: parts.day!, hour: 12 };
}

/** 🗓️ Check the supported years, hours and the exact day of the civil month. */
export function validCalendar(value: unknown): value is CivilCalendar {
  if (typeof value !== "object" || value === null) return false;
  const { year, month, day, hour, occurrence } = value as CivilCalendar;
  return (occurrence === undefined || occurrence === "earlier" || occurrence === "later") && [year, month, day, hour].every(Number.isInteger) && year >= 1900 && year <= 2100 && month >= 1 && month <= 12 && day >= 1 && day <= new Date(Date.UTC(year, month, 0)).getUTCDate() && hour >= 0 && hour <= 23;
}

/** 🌡️ Index a civil day in a 365-day climatology, with leap day using February 28. */
export function climateOrdinal({ month, day }: Pick<CivilCalendar, "month" | "day">): number {
  const ordinaryDay = month === 2 ? Math.min(day, 28) : day;
  return 1 + (Date.UTC(2001, month - 1, ordinaryDay) - Date.UTC(2001, 0, 1)) / 86400000;
}

/** 🏷️ A filename-safe civil date and hour for house exports. */
export function civilFileTag({ year, month, day, hour, occurrence }: CivilCalendar): string {
  return [year, String(month).padStart(2, "0"), String(day).padStart(2, "0"), `h${String(hour).padStart(2, "0")}`, ...(occurrence === "later" ? ["later"] : [])].join("-");
}
