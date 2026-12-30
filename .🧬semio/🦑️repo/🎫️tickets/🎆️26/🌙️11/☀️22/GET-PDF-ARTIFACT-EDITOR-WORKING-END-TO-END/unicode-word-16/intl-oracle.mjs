export function compareWordBreakTest(source, segmenter = new Intl.Segmenter('en', { granularity: 'word' })) {
  const failures = [];
  let cases = 0;
  for (const [index, line] of source.split(/\r?\n/).entries()) {
    const data = line.split('#', 1)[0].trim();
    if (!data) continue;
    const tokens = data.split(/\s+/);
    let text = '';
    const expected = [];
    for (const [position, token] of tokens.entries()) {
      if (position % 2 === 0) {
        if (token !== '÷' && token !== '×') throw new Error(`Invalid boundary at line ${index + 1}`);
        if (token === '÷') expected.push(text.length);
      } else {
        if (!/^[0-9A-F]+$/.test(token)) throw new Error(`Invalid code point at line ${index + 1}`);
        text += String.fromCodePoint(parseInt(token, 16));
      }
    }
    if (tokens.length % 2 !== 1 || tokens[0] !== '÷' || tokens.at(-1) !== '÷') throw new Error(`Invalid case at line ${index + 1}`);
    const actual = [...segmenter.segment(text)].map(segment => segment.index);
    actual.push(text.length);
    cases++;
    if (expected.join(',') !== actual.join(',')) failures.push({ line: index + 1, expected, actual });
  }
  return { cases, failures, locale: segmenter.resolvedOptions().locale };
}
