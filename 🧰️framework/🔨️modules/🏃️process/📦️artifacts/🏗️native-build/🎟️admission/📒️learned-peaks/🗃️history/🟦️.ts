import { constants } from "node:fs";
import { open } from "node:fs/promises";
import { checkResourceLeaseControl, type ResourceLeaseControl } from "../../../../../🔒️leases/🎛️control/🟦️.ts";
import { LEARNED_PEAKS_POLICY_V1, admitObservationV1, olderObservationShapeV1, type UnitObservationV1 } from "../🟦️.ts";

const policy = LEARNED_PEAKS_POLICY_V1;

type Retained = { firstTime: number; firstIndex: number; rows: UnitObservationV1[] };

/** 🗜️ Keeps one ordered window per key while preserving the insertion order of the earliest original row. */
class UnitHistoryV1 {
  private readonly keys = new Map<string, Retained>();
  private index = 0;

  keep(row: UnitObservationV1): void {
    const index = this.index++;
    const entry = this.keys.get(row.key);
    if (!entry) {
      this.keys.set(row.key, { firstTime: row.atMs, firstIndex: index, rows: [row] });
      return;
    }
    if (row.atMs < entry.firstTime) {
      entry.firstTime = row.atMs;
      entry.firstIndex = index;
    }
    const rows = entry.rows;
    const at = rows.findIndex(before => before.atMs >= row.atMs);
    if (at >= 0 && rows[at]!.atMs === row.atMs) { rows[at] = row; return; }
    if (at === 0 && rows.length === policy.window) return;
    rows.splice(at < 0 ? rows.length : at, 0, row);
    if (rows.length > policy.window) rows.shift();
  }

  finish(): Map<string, UnitObservationV1[]> {
    const keys = [...this.keys].sort(([, left], [, right]) => left.firstTime - right.firstTime || left.firstIndex - right.firstIndex);
    return new Map(keys.map(([key, { rows }]) => [key, rows]));
  }
}

/** 🪟 Keeps the newest observations in timestamp order, taking the last value for each key and timestamp. */
export function compactUnitHistoryV1(rows: readonly UnitObservationV1[]): Map<string, UnitObservationV1[]> {
  const history = new UnitHistoryV1();
  for (const row of rows) history.keep(row);
  return history.finish();
}

function observation(text: string): UnitObservationV1 | undefined {
  if (!text.length) return undefined;
  let row: unknown;
  try { row = JSON.parse(text); } catch (error) { if (error instanceof SyntaxError) return undefined; throw error; }
  return olderObservationShapeV1(row) ? undefined : admitObservationV1(row);
}

/** 📖️ Reads a bounded suffix for forecasts, ignoring the partial record at the start of that suffix. */
export function readUnitHistoryV1(path: string, control?: ResourceLeaseControl): Promise<Map<string, UnitObservationV1[]>> {
  return readHistory(path, false, control);
}

/** 📦️ The store has a larger extent than a replacing writer can inspect. */
export class UnitHistoryExtentV1 extends RangeError {
  constructor(maximum: number) {
    super(`Unit history exceeds its read bound of ${maximum} bytes / Einheitenverlauf überschreitet die Lesegrenze von ${maximum} Bytes`);
    this.name = "UnitHistoryExtentV1";
  }
}

/** 📚️ Reads a complete generation for a replacing writer, refusing any extent it cannot inspect. */
export function readCompleteUnitHistoryV1(path: string, control: ResourceLeaseControl): Promise<Map<string, UnitObservationV1[]>> {
  return readHistory(path, true, control);
}

async function readHistory(path: string, whole: boolean, control?: ResourceLeaseControl): Promise<Map<string, UnitObservationV1[]>> {
  const check = () => { if (control !== undefined) checkResourceLeaseControl(control); };
  check();
  const flags = constants.O_RDONLY | (process.platform === "win32" ? 0 : constants.O_NONBLOCK ?? 0);
  const file = await open(path, flags).catch(error => {
    if ((error as NodeJS.ErrnoException).code === "ENOENT") return undefined;
    throw error;
  });
  const history = new UnitHistoryV1();
  if (file === undefined) { check(); return history.finish(); }
  try {
    check();
    const metadata = await file.stat(), end = metadata.size;
    const maximum = policy.unitHistoryReadMaximumBytes, lineMaximum = policy.unitHistoryReadMaximumLineBytes;
    if (!metadata.isFile() || !Number.isSafeInteger(end) || end < 0) throw new RangeError("Regular unit history with a bounded extent required / Regulärer Einheitenverlauf mit begrenzter Dateigröße erforderlich");
    const incomplete = whole && end > maximum;
    let position = Math.max(0, end - maximum), skipped = position > 0, oversized = false, length = 0;
    const buffer = Buffer.allocUnsafe(Math.min(64 * 1024, end - position)), line = Buffer.allocUnsafe(lineMaximum);
    const keep = (text: string) => {
      const row = observation(text);
      if (row !== undefined && !incomplete) history.keep(row);
    };
    while (position < end) {
      check();
      const { bytesRead } = await file.read(buffer, 0, Math.min(buffer.length, end - position), position);
      check();
      if (bytesRead === 0) {
        if (whole) throw new RangeError("Unit history ended before its observed extent / Einheitenverlauf endete vor der beobachteten Dateigröße");
        break;
      }
      position += bytesRead;
      const bytes = buffer.subarray(0, bytesRead);
      for (let from = 0; from < bytes.length;) {
        const newline = bytes.indexOf(10, from), stop = newline < 0 ? bytes.length : newline;
        const count = stop - from;
        if (!skipped) {
          if (length + count > lineMaximum) {
            skipped = true;
            oversized = true;
          } else if (newline >= 0 && length === 0) {
            keep(bytes.toString("utf8", from, stop));
          } else {
            bytes.copy(line, length, from, stop);
            length += count;
            if (newline >= 0) keep(line.toString("utf8", 0, length));
          }
        }
        if (newline >= 0) {
          if (whole && oversized) throw new RangeError(`Unit history record exceeds its read bound of ${lineMaximum} bytes / Einheitenverlaufseintrag überschreitet die Lesegrenze von ${lineMaximum} Bytes`);
          length = 0;
          skipped = false;
          oversized = false;
        }
        from = newline < 0 ? bytes.length : newline + 1;
      }
    }
    check();
    if (incomplete) throw new UnitHistoryExtentV1(maximum);
    return history.finish();
  } finally { await file.close(); }
}
