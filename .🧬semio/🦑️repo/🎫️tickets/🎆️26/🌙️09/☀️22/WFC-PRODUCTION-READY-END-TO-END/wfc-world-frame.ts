/** 🎨️ Requires at least two distinct RGBA pixels in a visible world frame. */
export function paintedWorldFrame(bytes: Uint8Array): boolean {
  if (bytes.length < 8 || bytes.length % 4 !== 0) return false;
  for (let i = 4; i < bytes.length; i += 4) if (bytes[i] !== bytes[0] || bytes[i + 1] !== bytes[1] || bytes[i + 2] !== bytes[2] || bytes[i + 3] !== bytes[3]) return true;
  return false;
}
