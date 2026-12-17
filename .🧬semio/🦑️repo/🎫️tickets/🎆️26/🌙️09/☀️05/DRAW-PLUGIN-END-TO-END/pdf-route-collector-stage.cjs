// Guarded, opt-in browser collector stage; checks without writing by default.
const fs = require('fs');
const replacements = [
  [
    "✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser/🕹️edit.mjs",
    " const observeConsole = message => {\n  const text = message.text();\n  const pdf = text.match(/\\bdraw-pdf calls=\\d+ phase=\\S+[^\\n]*/u)?.[0];\n  if (pdf) {\n   if (nativePdf && nativePdf.last !== pdf) {\n    nativePdf.count++;\n    nativePdf.first ??= pdf.slice(0, 2048);\n    nativePdf.last = pdf.slice(0, 2048);\n    if (nativePdf.samples.length < 24) nativePdf.samples.push(nativePdf.last);\n   }\n   return;\n  }\n  if (message.type() === \"error\" || message.type() === \"warning\" && text.includes(\"refused: dispatch-failed\")) report.errors.push(text);\n };",
    " const observeConsole = message => {\n  const text = message.text();\n  const pdf = text.match(/\\bdraw-pdf (?:calls=\\d+ phase=\\S+|stage=(?:work-demand|work|vector)\\b)[^\\n]*/u)?.[0];\n  if (pdf) {\n   if (nativePdf) {\n    const stage = pdf.match(/\\bdraw-pdf stage=(work-demand|work|vector)\\b/u)?.[1];\n    const bucket = stage ? ((nativePdf.stages ??= {})[stage] ??= {count:0,samples:[]}) : nativePdf;\n    const sample = pdf.slice(0, 2048);\n    if (bucket.last !== sample) {\n     bucket.count++;\n     bucket.first ??= sample;\n     bucket.last = sample;\n     if (bucket.samples.length < 24) bucket.samples.push(sample);\n    }\n   }\n   return;\n  }\n  if (message.type() === \"error\" || message.type() === \"warning\" && text.includes(\"refused: dispatch-failed\")) report.errors.push(text);\n };"
  ],
  [
    "✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser/🕹️edit.mjs",
    "  worker.on(\"console\",message=>{if(message.text().includes(\"draw-pdf calls=\"))observeConsole(message);});",
    "  worker.on(\"console\",message=>{if(message.text().includes(\"draw-pdf \"))observeConsole(message);});"
  ]
];
const files = new Map();
for (const [file, before, after] of replacements) {
 const text = files.has(file) ? files.get(file) : fs.readFileSync(file, 'utf8');
 const at = text.indexOf(before);
 if (at < 0 || text.indexOf(before, at + before.length) >= 0) throw new Error('Anchor missing or ambiguous: ' + file);
 files.set(file, text.slice(0, at) + after + text.slice(at + before.length));
}
if (process.argv.includes('--apply')) for (const [file, text] of files) fs.writeFileSync(file, text);
console.log((process.argv.includes('--apply') ? 'Applied' : 'Checked') + ' ' + replacements.length + ' unique anchors in ' + files.size + ' files');
