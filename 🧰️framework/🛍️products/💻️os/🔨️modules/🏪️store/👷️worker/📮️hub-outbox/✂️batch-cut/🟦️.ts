/** 📨️ One envelope waiting for the hub: `edit` is the transaction ref id its commit stamped, or null for an edit of one
 * operation. `alone` marks a row whose edit shares its batch with no other; `held` marks a row that may not leave yet. */
export type HubBatchRow = Readonly<{ edit: string | null; bytes: number; alone?: boolean; held?: boolean }>;

/** 📏️ What one batch of several edits is filled up to. */
export type HubBatchLimits = Readonly<{ envelopes: number; bytes: number }>;

function* editsOf<Row extends HubBatchRow>(rows: Iterable<Row>): Generator<Row[]> {
  let edit: Row[] = [];
  for (const row of rows) {
    if (edit.length > 0 && (row.edit === null || row.edit !== edit[0]!.edit)) {
      yield edit;
      edit = [];
    }
    edit.push(row);
  }
  if (edit.length > 0) yield edit;
}

/** ✂️ The leading rows of the next `Commands` batch. An edit is never cut, so the hub accepts or refuses all of its
 * operations together: the first edit leaves whole whatever the limits say, a further one only if it fits them whole. The
 * TS twin of the store's `document_backbone_batches`. */
export function nextHubBatch<Row extends HubBatchRow>(rows: Iterable<Row>, limits: HubBatchLimits): Row[] {
  const batch: Row[] = [];
  let bytes = 0;
  let closed = false;
  for (const edit of editsOf(rows)) {
    const size = edit.reduce((sum, row) => sum + row.bytes, 0);
    const alone = edit.some((row) => row.alone === true);
    if (edit.some((row) => row.held === true)) break;
    if (batch.length > 0 && (closed || alone || batch.length + edit.length > limits.envelopes || bytes + size > limits.bytes)) break;
    batch.push(...edit);
    bytes += size;
    closed = alone;
  }
  return batch;
}
