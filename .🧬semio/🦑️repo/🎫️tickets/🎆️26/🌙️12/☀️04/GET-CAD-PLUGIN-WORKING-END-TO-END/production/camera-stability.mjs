/** 🎥️ Normalizes the equivalent default up vector when comparing the live perspective viewport. */
export function sameViewportCameraV1(a, b) {
  const pose = value => value?.projection === "perspective" && value.up === null ? {...value, up:[0, 0, 1]} : value;
  return JSON.stringify(pose(a)) === JSON.stringify(pose(b));
}

/** 📍️ Requires every observed viewport pose to match the one before selection. */
export function viewportCameraStayedV1(expected, samples) {
  return expected != null && samples.length > 0 && samples.every(sample => sameViewportCameraV1(sample, expected));
}
