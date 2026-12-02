import sys,os
D,T=sys.argv[1:]
A=os.path.abspath(D)
s=open(f'{D}/🟦️.mjs').read()
a=s.index('  await picker.click({ timeout: 15000 });\n  await page.getByRole("option", { name: fixture.example.label')
b=s.index('  await note("blank");\n')+len('  await note("blank");\n')
s=s[:a]+s[b:]
s=s.replace('await picker.click({ timeout: 15000 });\n  await page.getByRole("option", { name: fixture.example.label, exact: true }).click({ timeout: 15000 });\n  await waitLayers(before);\n  await waitSelected(0);','await waitLayers(before);')
s=s.replace('const root = dirname(fileURLToPath(import.meta.url));','const root = resolve("%s");'%A)
for n in ('🔮️oracle.mjs','🎛️commands.mjs'): s=s.replace('"./'+n+'"','"%s/%s"'%(A,n))
s=s.replace('assert.deepEqual(report.steps.map(row => row.step), fixture.steps);','')
open(f'{T}/acceptance-no-blank-diagnostic.mjs','w').write(s)
