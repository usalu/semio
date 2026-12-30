function releaseDiskReady(disk) {
  if (!disk?.enabled || disk.mode !== "enforce") return true;
  const { freeBytes, freeFiles } = disk.volume ?? {};
  const { hardBytes, hardFiles } = disk.thresholds ?? {};
  if (!Number.isSafeInteger(freeBytes) || !Number.isSafeInteger(hardBytes)) return disk.level !== "hard";
  return freeBytes >= hardBytes && (!Number.isSafeInteger(freeFiles) || !Number.isSafeInteger(hardFiles) || freeFiles >= hardFiles);
}

exports.releaseDiskReady = releaseDiskReady;
