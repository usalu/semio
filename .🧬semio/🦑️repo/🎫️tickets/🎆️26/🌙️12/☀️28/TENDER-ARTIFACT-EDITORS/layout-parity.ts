import { readFileSync, writeFileSync } from 'node:fs';
const root = process.env.SEMIO_WORKSPACE_ROOT!;
const { layout, readLayout } = await import(root + '/✏️s/🔌️plugins/📑️tender/formats/pages.ts');
const out = process.env.TENDER_LAYOUT_OUTPUT!;
const doc = JSON.parse(readFileSync(root + '/✏️s/🔌️plugins/📑️tender/🗿️artifacts/tendering/📚️examples/🎬️lakeside-pavilion/🔣️.json', 'utf8'));
for (const de of [false, true]) {
  const value = layout(doc, de);
  for (const [id, content] of Object.entries({ 'tender-title': 'Revised title', 'tender-client': 'Edited client', 'tender-date': de ? '31.12.2025' : '31/12/2025', 'row-1-code': '1.23', 'row-1-title': 'Changed', 'row-1-description': 'A description', 'row-1-unit': 'm²', 'row-1-quantity': de ? '1.234,5' : '1,234.5', 'row-1-price': '25.125' })) {
    value.stories.find(s => s.id === id)!.content = content;
  }
  const name = de ? 'de' : 'en';
  writeFileSync(out + '/ts-layout-' + name + '.json', JSON.stringify(value));
  writeFileSync(out + '/ts-tender-' + name + '.json', JSON.stringify(readLayout(value)));
}
