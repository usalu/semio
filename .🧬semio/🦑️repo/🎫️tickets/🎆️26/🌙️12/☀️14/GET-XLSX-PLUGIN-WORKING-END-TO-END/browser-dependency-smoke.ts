import { strict as assert } from 'node:assert';
import { join } from 'node:path';
import { session } from './xlsx-window-model-harness';
for (const locale of ['en', 'de'] as const) {
  const s = await session(locale, 'about:blank', join(import.meta.dir, '🗑️generated/browser-dependency-smoke', locale));
  try {
    await s.page.goto('data:text/html,<title>Browser smoke</title>');
    const result = await s.page.evaluate(() => ({ language: navigator.language, suspending: typeof (WebAssembly as any).Suspending, promising: typeof (WebAssembly as any).promising }));
    assert.equal(result.language, locale === 'en' ? 'en-US' : 'de-DE');
    assert.equal(result.suspending, 'function'); assert.equal(result.promising, 'function');
    console.log(`${locale}: browser launch, locale and JSPI passed`);
  } finally { await s.browser.close(); }
}
