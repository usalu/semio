/** 🧮️ Whether one edit of layer operations fits a shared drawing; twin of the Rust module, whose two byte limits are the store's constants. */

export const OPERATION_MAXIMUM_BYTES = 258_048;
export const EDIT_MAXIMUM_BYTES = 983_040;
export const OPERATION_HEADER_BYTES = 512;
export const EDIT_OPERATIONS = 8_192;

/** ⚖️ Whether the encoded lengths of one edit's operations fit: each alone, all with their headers, and their number. */
export const fits = (lengths: readonly number[]): boolean =>
  lengths.length <= EDIT_OPERATIONS && lengths.every((length) => length <= OPERATION_MAXIMUM_BYTES) && lengths.reduce((total, length) => total + length + OPERATION_HEADER_BYTES, 0) <= EDIT_MAXIMUM_BYTES;
