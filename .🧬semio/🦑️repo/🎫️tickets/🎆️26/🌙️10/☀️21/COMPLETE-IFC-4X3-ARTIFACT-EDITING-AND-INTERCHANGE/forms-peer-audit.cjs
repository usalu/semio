const fs = require('fs');
const Ajv = require('ajv');
const schema = JSON.parse(fs.readFileSync('🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/🧬️schema/🔣️.json'));
const validate = new Ajv({ allErrors: true, strict: false }).compile(schema);
for (const [peer, run, entries] of [
  ['m11', '20261228T015033728Z-13369-tckmfd', ['forms.svg']],
  ['m20', '20261228T015010335Z-9213-1mtsve', ['forms.svg', 'icon.svg']],
  ['m22', '20261228T015019640Z-10998-7jn53k', ['icon.svg']],
]) {
  const line = fs.readFileSync(`.cache/f/runs/${run}/output.log`, 'utf8').split('\n').find((value) => value.startsWith('{'));
  const descriptor = JSON.parse(Buffer.from(JSON.parse(line).result.rows[0].base64, 'base64'));
  const valid = validate(descriptor);
  const references = [descriptor.icon, ...descriptor.editors.map((editor) => editor.picture)];
  console.log(JSON.stringify({ peer, valid, errors: validate.errors, references, missing: references.filter((name) => !entries.includes(name)), descriptor }));
}
