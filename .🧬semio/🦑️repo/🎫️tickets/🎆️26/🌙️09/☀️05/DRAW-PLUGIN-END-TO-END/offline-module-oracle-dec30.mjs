/** 🧾️ Accepts only a controlled offline module whose stored and served bytes match its release inventory. */
export function validateOfflineModuleV1(entry, result) {
  const representations = [entry, entry.content].filter(Boolean);
  const valid = response => !!response && response.status === 200 && /^text\/javascript(?:;|$)/i.test(response.mime ?? "") && representations.some(file => response.bytes === file.bytes && response.sha256 === file.sha256);
  return result.controlled === true && valid(result.cache) && valid(result.fetch) && result.import === true;
}
