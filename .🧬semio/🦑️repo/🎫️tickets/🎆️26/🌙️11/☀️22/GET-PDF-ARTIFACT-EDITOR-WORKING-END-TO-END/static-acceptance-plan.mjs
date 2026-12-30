export const staticAcceptanceGates = Object.freeze(['startup','large','edges','save','a11y','accessibility-fields','tabs','stale','crash','compare','reconnect','previews','thumbnail','cancel','firefox','forms','inherited-form','radio-unison','multiselect','touch','removal','compare-status','repeat','extraction','paced-export','svg-paced','print-frame','png-repeat','attachments','attachment-boundary','compressed-attachment','attachment-reference','bookmark-expansion','page-organization','find-replace','find-layer','privacy','protected-open','annotations','comments-pagination','merge-pages']);

export function plan(args) {
  const options = {};
  for (let i = 0; i < args.length; i++) {
    const key = args[i];
    if (key === '--dry-run' || key === '--merge-history') { if (options[key]) throw Error('duplicate ' + key); options[key] = true; continue; }
    if (!['--site', '--run', '--gates', '--memory', '--core-proof', '--site-seal'].includes(key) || options[key] !== undefined || !args[i + 1] || args[i + 1].startsWith('--')) throw Error('invalid argument ' + key);
    options[key] = args[++i];
  }
  if (!options['--site'] || !/^[A-Za-z0-9][A-Za-z0-9_-]{0,23}$/.test(options['--run'] ?? '')) throw Error('provide --site and safe --run (1–24 letters, digits, _ or -)');
  const memory = options['--memory'] ?? '1400';
  if (!/^[1-9][0-9]{2,5}$/.test(memory) || Number(memory) < 512 || Number(memory) > 65536) throw Error('memory must be 512–65536 MB');
  const gates = (options['--gates'] ?? 'large,edges,a11y').split(',');
  if (new Set(gates).size !== gates.length || gates.some(gate => !staticAcceptanceGates.includes(gate))) throw Error('invalid or duplicate gate');
  if (gates.some(g => ['find-layer','attachment-boundary','compressed-attachment','attachment-reference','bookmark-expansion','accessibility-fields','comments-pagination','inherited-form','radio-unison','multiselect','paced-export','svg-paced','print-frame','png-repeat'].includes(g)) && !options['--site-seal']) throw Error('boundary gates require --site-seal');
  if (options['--merge-history'] && !gates.includes('merge-pages')) throw Error('merge history requires merge-pages');
  const proof = options['--core-proof'];
  if (gates.includes('repeat') !== Boolean(proof)) throw Error('repeat requires --core-proof, which is only used by repeat');
  const jobs = [];
  for (const gate of gates) {
    if (gate === 'startup') jobs.push({ name: gate, script: 'sweep-startup-transfer.ts', args: [], env: {} });
    if (gate === 'large') for (const size of ['1200k','3m','8m']) jobs.push({ name: 'large-' + size, script: 'sweep-reload-large.ts', args: [size], env: {} });
    if (gate === 'repeat') jobs.push({ name: 'repeat-1200k', script: 'sweep-repeat-restore.ts', args: ['1200k'], env: { PDF_STATIC_CORE_PROOF: proof } });
    if (gate === 'save') for (const kind of ['plain', 'stamped']) jobs.push({ name: 'save-' + kind, script: 'sweep-wide-edit.ts', args: ['wide'], env: { PDF_WIDE_TRACE_HOPS: '1', ...(kind === 'plain' ? { PDF_WIDE_UNSTAMPED: '1' } : {}) } });
    if (gate === 'edges') jobs.push({ name: gate, script: 'sweep-wide-edit.ts', args: ['wide'], env: { PDF_WIDE_PREFLIGHT: '1', PDF_WIDE_UNSTAMPED: '1', PDF_WIDE_CONTROL_COUNT: '200', PDF_WIDE_TREE_EDGES: '1', PDF_WIDE_TRACE_TREE: '0' } });
    if (gate === 'a11y') for (const engine of ['chromium','webkit']) for (const locale of ['en-US','de-DE']) jobs.push({ name: 'a11y-' + engine + '-' + locale, script: 'pages-browser-engines.ts', args: [engine], env: { PDF_CHECK_ACCESSIBILITY: '1', PDF_BROWSER_LOCALES: locale } });
    if (gate === 'accessibility-fields') for (const locale of ['en','de']) jobs.push({ name: gate + '-' + locale, script: 'sweep-accessibility-fields.ts', args: [locale], env: {} });
    if (gate === 'compare' || gate === 'compare-status') for (const locale of ['en','de']) jobs.push({ name: gate + '-' + locale, script: 'sweep-wave3.ts', args: ['compare-' + locale], env: gate === 'compare-status' ? { PDF_EXPECT_COMPARE_STATUS: '1' } : {} });
    if (gate === 'reconnect') for (const locale of ['en','de']) jobs.push({ name: gate + '-' + locale, script: 'static-reconnect.ts', args: [locale], env: {} });
    if (gate === 'previews') for (const locale of ['en','de']) jobs.push({ name: gate + '-' + locale, script: 'sweep-batch2.ts', args: ['spread','present','crop','ink','font','shortcuts','menu','navigation'].map(tool => tool + '-' + locale), env: {} });
    if (gate === 'thumbnail') jobs.push({ name: gate, script: 'thumbnail-journey.ts', args: ['en', 'de'], env: {} });
    if (gate === 'cancel') for (const locale of ['en','de']) jobs.push({ name: gate + '-' + locale, script: 'probe-large-cancel.ts', args: [locale], env: {} });
    if (gate === 'firefox') jobs.push({ name: gate, script: 'pages-firefox-native.mjs', runtime: 'node', args: [], env: { PDF_FIREFOX_RELOAD_DELAY_MS: '0' } });
    if (gate === 'touch') jobs.push({ name: gate, script: 'pdf-pane-journey.ts', args: ['touch-en', 'touch-de'], env: { PDF_JOURNEY_DEVICE: 'iPhone 13' } });
    if (gate === 'removal') jobs.push({ name: gate, script: 'sweep-removal.ts', args: ['picture-en', 'redaction-en', 'picture-de', 'redaction-de'], env: { PDF_JOURNEY_ENGINE: 'webkit' } });
    if (gate === 'print-frame') for (const locale of ['en','de']) jobs.push({ name: gate + '-' + locale, script: 'print-frame-journey.ts', args: [locale], env: {} });
    if (gate === 'svg-paced') for (const locale of ['en','de']) jobs.push({ name: gate + '-' + locale, script: 'svg-paced-journey.ts', args: [locale], env: {} });
    if (gate === 'png-repeat') for (const locale of ['en','de']) jobs.push({ name: gate + '-' + locale, script: 'png-repeat-journey.ts', args: [locale], env: {} });
    if (gate === 'paced-export') for (const locale of ['en','de']) jobs.push({ name: gate + '-' + locale, script: 'paced-export-journey.ts', args: [locale], env: {} });
    if (gate === 'extraction') for (const locale of ['en','de']) jobs.push({ name: gate + '-' + locale, script: 'sweep-image-extraction.ts', args: [locale], env: {} });
    if (gate === 'attachments' || gate === 'page-organization') for (const locale of ['en','de']) jobs.push({ name: gate + '-' + locale, script: gate === 'attachments' ? 'sweep-attachments-draft.ts' : 'sweep-page-organization-draft.ts', args: [locale], env: {} });
    if (gate === 'compressed-attachment') jobs.push({ name: gate, script: 'compressed-attachment-journey.ts', args: [], env: {} });
    if (gate === 'attachment-boundary') for (const locale of ['en','de']) jobs.push({ name: gate + '-' + locale, script: 'sweep-attachment-boundary.ts', args: [locale], env: {} });
    if (gate === 'attachment-reference') for (const locale of ['en','de']) jobs.push({ name: gate + '-' + locale, script: 'attachment-reference-journey.ts', args: [locale], env: {} });
    if (gate === 'bookmark-expansion') for (const locale of ['en','de']) jobs.push({ name: gate + '-' + locale, script: 'sweep-bookmark-expansion.ts', args: [locale], env: {} });
    if (gate === 'merge-pages') for (const locale of ['en','de']) jobs.push({ name: gate + '-' + locale, script: 'sweep-merge-pages-draft.ts', args: [locale], env: options['--merge-history'] ? { PDF_MERGE_HISTORY: '1' } : {} });
    if (gate === 'find-layer') for (const locale of ['en','de']) jobs.push({ name: gate + '-' + locale, script: 'find-layer-journey.ts', args: [locale], env: {} });
    if (gate === 'find-replace') for (const locale of ['en','de']) jobs.push({ name: gate + '-' + locale, script: 'find-replace-journey.ts', args: [locale], env: {} });
    if (gate === 'annotations') for (const locale of ['en','de']) jobs.push({ name: gate + '-' + locale, script: 'sweep-annotations.ts', args: [locale === 'en' ? 'create' : 'create-de'], env: { PDF_STATIC_CREATE_ANNOTATIONS: '1' } });
    if (gate === 'comments-pagination') for (const locale of ['en','de']) jobs.push({ name: gate + '-' + locale, script: 'comments-pagination-journey.ts', args: [locale], env: {} });
    if (gate === 'protected-open') for (const locale of ['en','de']) jobs.push({ name: gate + '-' + locale, script: 'protected-open.ts', args: [], env: { PDF_PROTECTED_STATIC_LOCALE: locale } });
    if (gate === 'privacy') jobs.push({ name: gate, script: 'sweep-file-privacy.ts', args: [], env: {} });
    if (gate === 'multiselect') for (const locale of ['en','de']) jobs.push({ name: gate + '-' + locale, script: 'multiselect-journey.ts', args: [locale], env: {} });
    if (gate === 'radio-unison') for (const locale of ['en','de']) jobs.push({ name: gate + '-' + locale, script: 'radio-unison-journey.ts', args: [locale], env: {} });
    if (gate === 'inherited-form') for (const locale of ['en','de']) jobs.push({ name: gate + '-' + locale, script: 'inherited-form-journey.ts', args: [locale], env: {} });
    if (gate === 'forms') for (const locale of ['en','de']) jobs.push({ name: gate + '-' + locale, script: 'acro-widget-journey.ts', args: [locale], env: {} });
    if (['tabs','stale','crash'].includes(gate)) for (const locale of ['en','de']) jobs.push({ name: gate + '-' + locale, script: 'sweep-persistence.ts', args: [gate + '-' + locale], env: {} });
  }
  return { site: options['--site'], siteSeal: options['--site-seal'], run: options['--run'], memory: Number(memory), dryRun: !!options['--dry-run'], jobs };
}

/** 🧰️ Sets job-specific paths and strips ambient diagnostics and PDF overrides. */
export function jobEnvironment(job, inherited, origin, output, fixtures) {
  const permitted = new Set(["PDF_ACCEPTANCE_PYTHON"]);
  if (job.script === "pages-firefox-native.mjs") permitted.add("PDF_FIREFOX_BINARY");
  const env = Object.fromEntries(Object.entries(inherited).filter(([key]) =>
    (!key.startsWith("PDF_") || permitted.has(key)) && key !== "SEMIO_RUNTIME_DIAGNOSTICS" && key !== "INSERT_WAIT_MS"));
  Object.assign(env, job.env, { PDF_PANE_URL: origin, PDF_JOURNEY_OUT: output });
  if (job.script === "pages-browser-engines.ts") Object.assign(env, { PDF_ENGINE_URL: origin, PDF_ENGINE_OUT: output });
  if (!job.env.PDF_STATIC_CORE_PROOF && job.script !== "sweep-file-privacy.ts") env.PDF_JOURNEY_FIXTURES = fixtures;
  return env;
}
