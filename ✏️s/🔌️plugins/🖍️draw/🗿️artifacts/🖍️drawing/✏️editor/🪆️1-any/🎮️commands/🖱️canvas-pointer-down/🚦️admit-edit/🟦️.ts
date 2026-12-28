/** 🚦️ How many layers one edit of a shared drawing carries; twin of the Rust module. */

import { EDIT_MAXIMUM_BYTES, EDIT_OPERATIONS, OPERATION_HEADER_BYTES, OPERATION_MAXIMUM_BYTES } from "../../../../../🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🎛️edit-selection/🧵️region-job/🧮️edit-limits/🟦️.ts";

/** 🔢️ How many layers fit one edit when each layer takes operations of these encoded lengths. */
export const layersThatFit = (perLayer: readonly number[]): number =>
  perLayer.length === 0 || perLayer.some((length) => length > OPERATION_MAXIMUM_BYTES)
    ? 0
    : Math.min(Math.floor(EDIT_MAXIMUM_BYTES / perLayer.reduce((total, length) => total + length + OPERATION_HEADER_BYTES, 0)), Math.floor(EDIT_OPERATIONS / perLayer.length));
