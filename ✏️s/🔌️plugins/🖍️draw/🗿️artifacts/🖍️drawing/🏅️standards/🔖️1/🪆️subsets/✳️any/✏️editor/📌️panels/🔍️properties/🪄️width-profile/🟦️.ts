/** 🪄️ The rows of the inspector's width stop section; twin of the Rust module. */
import { MAXIMUM_WIDTH_STOPS, type WidthStop } from "../../../../🧬️schema/🧮️geometry/🪄️width-profile/🟦️.ts";

/** 🧾️ One row of numbers per stop; positions show in percent. */
export const widthProfileRows = (stops: readonly WidthStop[]): [string, number][][] => stops.slice(0, MAXIMUM_WIDTH_STOPS).map(stop => [["at", stop.at * 100], ["left", stop.left], ["right", stop.right]]);
