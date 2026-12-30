const width = 16;
const phases = ['prepare', 'render', 'encode', 'package', 'extract'];
const ranks = [0, 2, 3, 4, 1];

export function readPageExportProgress(bytes) {
  if (bytes?.byteLength !== width) return undefined;
  const data = new DataView(bytes.buffer, bytes.byteOffset, width);
  if (data.getUint32(0, false) !== 0x53504731 || bytes[5] || bytes[6] || bytes[7]) return undefined;
  const phase = bytes[4], completedPages = data.getUint32(8, true), totalPages = data.getUint32(12, true);
  if (!totalPages ||
      !(phase === 0 && completedPages === 0 ||
        (phase === 1 || phase === 2 || phase === 4) && completedPages < totalPages ||
        phase === 3 && completedPages === totalPages)) return undefined;
  return {phase: phases[phase], phaseIndex: phase, completedPages, totalPages};
}

export function acceptsPageExportProgress(current, previous) {
  return current !== undefined && (previous === undefined ||
    current.totalPages === previous.totalPages &&
    (current.completedPages > previous.completedPages ||
     current.completedPages === previous.completedPages && ranks[current.phaseIndex] > ranks[previous.phaseIndex]));
}
