export function socketFrames(log, socket, kind) {
  return log.filter(entry => entry.socket === socket).map(entry => entry.frame[kind]).filter(Boolean);
}
