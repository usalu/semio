import { test, expect } from 'bun:test';
import fixture from './preview-lifecycle-witness-fixture.json';
import { selectWarmOnlyFontV1, classifyPreviewResponseV1 } from './preview-lifecycle-witness.mjs';

test('selects only a closure font absent from the initial render', () => {
  expect(selectWarmOnlyFontV1(fixture.closure, fixture.initial)).toBe(fixture.expected);
  expect(() => selectWarmOnlyFontV1(fixture.closure, [...fixture.initial, fixture.expected])).toThrow();
  expect(() => selectWarmOnlyFontV1(['/poc/../outside.woff2'], [])).toThrow();
});

test('classifies listing and worker separately from startup and unrelated paths', () => {
  expect(classifyPreviewResponseV1('/poc/', fixture.closure).kind).toBe('startup');
  expect(classifyPreviewResponseV1('/poc/🔣️site.json', fixture.closure).kind).toBe('listing');
  expect(classifyPreviewResponseV1('/poc/sw.js', fixture.closure).kind).toBe('worker-update');
  expect(classifyPreviewResponseV1('/poc/other', fixture.closure).kind).toBe('unrelated');
});
