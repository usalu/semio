import assert from "node:assert/strict";

export function socketFrames(log, socket, kind) {
  return log.filter(entry => entry.socket === socket).map(entry => entry.frame[kind]).filter(Boolean);
}

/** 🪪️ Checks exact ordered pages and complete passes without printing the source. */
export function exactOriginalPages(pages, requestId, original, { maximumPageBytes = 16_384, readLoan = false } = {}) {
  assert.ok(original.length > 0, "the selected source is empty");
  let offset = 0, passes = 0;
  const ranges = [];
  for (const page of pages) {
    if (page.request_id !== requestId) continue;
    assert.ok(passes < (readLoan ? 2 : 1), "original stream exceeded its pass limit");
    const length = page.bytes?.length;
    assert.ok(length > 0 && length <= maximumPageBytes, "original page length is outside the wire bound");
    assert.equal(page.offset, offset, "original pages are contiguous and ordered");
    const end = offset + length;
    assert.ok(end <= original.length && original.subarray(offset, end).equals(Buffer.from(page.bytes)), "original page differs from the selected source range");
    ranges.push({ offset, length });
    offset = end;
    if (offset === original.length) {
      offset = 0;
      passes++;
    }
  }
  assert.ok(passes > 0 || readLoan, "original upload did not deliver the complete source");
  return { ranges, passes };
}

/** 📦 Checks one Package-scoped Original read without accepting prior socket traffic. */
export function packageOriginalRead(outbound, inbound, anchors, { linkId, documentId, original, address }) {
  const sent = outbound.slice(anchors.outbound), received = inbound.slice(anchors.inbound);
  const reads = sent.flatMap(({ socket, frame, sequence }, index) => frame.OriginalOpen && frame.OriginalOpen.link_id === linkId && frame.OriginalOpen.frontier.document_id === documentId ? [{ socket, value: frame.OriginalOpen, index, sequence }] : []);
  for (const { socket, value, index, sequence } of reads) {
    const requestId = value.request_id;
    assert.ok(Number.isSafeInteger(sequence), "Package read has ordered wire evidence");
    const priorOpen = outbound.slice(0, anchors.outbound).filter(entry => entry.socket === socket && entry.frame.OriginalOpen?.request_id === requestId).at(-1);
    if (priorOpen) assert.ok(inbound.slice(0, anchors.inbound).some(entry => entry.socket === socket && entry.sequence > priorOpen.sequence && entry.frame.OriginalClosed?.request_id === requestId), "prior matching read closed before Package window");
    assert.equal(sent.filter(entry => entry.socket === socket && entry.frame.OriginalOpen?.request_id === requestId).length, 1, "Package read request is unique within its window");
    const openedIndex = received.findIndex(entry => entry.sequence > sequence && entry.socket === socket && entry.frame.OriginalOpened?.request_id === requestId);
    if (openedIndex < 0) continue;
    const opened = received[openedIndex].frame.OriginalOpened;
    assert.equal(opened.length, original.length, "Package opened the expected source length");
    assert.equal(Buffer.from(opened.hash).toString("hex"), address.slice(7), "Package opened the expected source address");
    const closedIndex = received.findIndex((entry, at) => at > openedIndex && entry.socket === socket && entry.frame.OriginalClosed?.request_id === requestId);
    if (closedIndex < 0) continue;
    const { ranges, passes } = exactOriginalPages(socketFrames(received.slice(openedIndex + 1, closedIndex), socket, "OriginalPage"), requestId, original, { readLoan: true });
    if (passes === 0) continue;
    const requested = socketFrames(sent.slice(index + 1).filter(entry => entry.sequence < received[closedIndex].sequence), socket, "OriginalRead").filter(item => item.request_id === requestId).map(({ offset, length }) => ({ offset, length }));
    assert.deepEqual(requested.slice(0, ranges.length), ranges, "Hub delivered the requested ranges in order");
    assert.ok(requested.length <= ranges.length + 1, "at most one pending page can be cancelled on close");
    const pending = requested[ranges.length];
    if (pending) {
      const last = ranges.at(-1);
      assert.equal(pending.offset, (last.offset + last.length) % original.length, "cancelled page follows the accepted range");
      assert.ok(passes < 2 && pending.length > 0 && pending.offset + pending.length <= original.length, "cancelled page belongs to an admitted read pass");
    }
    return { requestId, pages: ranges.length, passes };
  }
  return null;
}
