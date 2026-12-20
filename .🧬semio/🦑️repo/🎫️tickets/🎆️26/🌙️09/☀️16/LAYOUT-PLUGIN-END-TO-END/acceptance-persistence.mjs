/** 💾 Compare the saved document with the reloaded document. */
export function persistenceMatches(before, after, newFrame, newPage) {
  return Boolean(newFrame && newPage && after.frameIds.includes(newFrame) && after.pageIds.includes(newPage)
    && JSON.stringify(before.frameIds) === JSON.stringify(after.frameIds)
    && JSON.stringify(before.pageIds) === JSON.stringify(after.pageIds));
}
