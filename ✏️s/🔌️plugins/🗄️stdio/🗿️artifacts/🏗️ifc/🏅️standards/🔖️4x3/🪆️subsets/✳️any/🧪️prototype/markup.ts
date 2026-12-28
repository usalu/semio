/** 🔗 List declared editor controls that the paired static markup does not supply. */
export function missingPrototypeIds(source: string, markup: string): string[] {
  const declared = new Set([...markup.matchAll(/\sid\s*=\s*["']([a-z][a-z0-9-]*)["']/gu)].map(match => match[1]!));
  const required = new Set([...source.matchAll(/\belement(?:<[^>]+>)?\(\s*["']([a-z][a-z0-9-]*)["']\s*\)/gu)].map(match => match[1]!));
  return [...required].filter(id => !declared.has(id));
}
