import os,difflib,sys
S='✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any'
F=S+'/🧬️schema/📢️fault-notices/🦀️.rs'
T=S+'/✏️editor/🎞️reserved-import/🪜️base64/📏️image-storage/🧪️tests/image-storage.test.ts'
TICKET='/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END'
def read(p): return open('/private/tmp/l2/'+p,encoding='utf-8').read()
def law(old):
    a='  test("every case follows the real base64 length", () => {'
    assert old.count(a)==1
    new='''  test("the notices about the document's image limit state the budget", () => {
    const table = readFileSync(resolve(root, "'''+F+'''"), "utf8");
    const pixels = (fixture.imageBytesBudget / 4) * 3 / 4 / 1_000_000;
    for (const [code, extra] of [["raster.image.too-large", true], ["raster.import.image-too-large", false]] as const) {
      const [, en, de] = new RegExp(`\\\\("${code}", LocalizedLabel::native\\\\("([^"]*)", "([^"]*)"\\\\)\\\\)`, "u").exec(table)!;
      for (const [text, locale, unit] of [[en!, "en-US", "million"], [de!, "de-DE", "Millionen"]] as const) {
        expect(text, code).toContain(new Intl.NumberFormat(locale).format(fixture.imageBytesBudget));
        if (extra) expect(text, code).toContain(`${new Intl.NumberFormat(locale, { maximumFractionDigits: 1 }).format(pixels)} ${unit}`);
      }
    }
  });

'''
    return old.replace(a,new+a)
def fix(old):
    lines=old.split('\n'); i=next(k for k,l in enumerate(lines) if '("raster.image.too-large",' in l)
    l=lines[i]
    for a,b in (('12,582,912','62,914,560'),('12.582.912','62.914.560'),('2.3 million','11.8 million'),('2,3 Millionen','11,8 Millionen')):
        assert a in l,(a,l); l=l.replace(a,b)
    lines[i]=l; return '\n'.join(lines)
out=[]
for p,f in ((F,fix),(T,law)):
    old=read(p); out+=difflib.unified_diff(old.splitlines(True),f(old).splitlines(True),'a/'+p,'b/'+p)
open(TICKET+'/raster-image-limit-notice.patch','w',encoding='utf-8').write(''.join(out))
print(''.join(out)[-600:])
