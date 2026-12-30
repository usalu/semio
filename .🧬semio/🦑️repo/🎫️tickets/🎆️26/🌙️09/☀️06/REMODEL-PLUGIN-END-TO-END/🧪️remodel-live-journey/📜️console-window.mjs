/** 🪟️ Fatal records since a previously reported step boundary. */
export function fatalConsoleSince(records, start, trapWords) {
  return records.slice(start).filter(row => row.kind === "error" || row.kind === "pageerror" || trapWords.some(word => row.text.includes(word)));
}
