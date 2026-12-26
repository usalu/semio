import pathlib,difflib,sys,hashlib
B='🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/'
done={}
def edit(rel,pairs):
    f=pathlib.Path(B+rel); old=f.read_text(encoding='utf-8'); new=old
    for a,b in pairs:
        assert new.count(a)==1,(rel[-40:],a[:70],new.count(a)); new=new.replace(a,b)
    done[B+rel]=(old,new)
S='🏛️ShellHost/⚡️host-effects/🎟️selected-file-operations/'
edit(S+'🟦️.ts',[('const EARLY_TERMINAL_LIMIT = 64;\n','const EARLY_TERMINAL_LIMIT = 64;\nconst ADMISSION_BUSY = "selected-file.admission-busy";\n\n/** 🗣️ Which notice a refused import shows: one still running has its own words. */\nexport const selectedFileRefusalNoticeV1 = (error: unknown): "import-busy" | "import-failed" => (error instanceof Error && error.message === ADMISSION_BUSY ? "import-busy" : "import-failed");\n'),
 ('if (!lease) throw new Error("selected-file.admission-busy");','if (!lease) throw new Error(ADMISSION_BUSY);')])
L='🛠️ShellHelpers/🧾️transfer-checkin-tutorial/🟦️.ts'
edit(L,[('  | "import-failed"\n','  | "import-failed"\n  | "import-busy"\n'),
 ('  "import-size-limit": { en:','  "import-busy": { en: "Another import is still running. Wait for it or cancel it.", de: "Ein anderer Import läuft noch. Darauf warten oder ihn abbrechen." },\n  "import-size-limit": { en:')])
E='🏛️ShellHost/⚡️host-effects/📥️document-load-effects/🟦️.ts'
t=pathlib.Path(B+E).read_text(encoding='utf-8')
imp=[l for l in t.split('\n') if l.startswith('import') and '🎟️selected-file-operations/🟦️.ts' in l]; assert len(imp)==1
edit(E,[(imp[0],imp[0].replace('import {','import { selectedFileRefusalNoticeV1,',1)),
 ('transfers.notifyDocumentTransfer(cancelled ? "import-cancelled" : "import-failed", picked[0]!.name, cancelled ? "info" : "error");','transfers.notifyDocumentTransfer(cancelled ? "import-cancelled" : selectedFileRefusalNoticeV1(error), picked[0]!.name, cancelled ? "info" : "error");')])
T=S+'🧪️tests/🟦️.test.ts'
test=pathlib.Path(B+T).read_text(encoding='utf-8')
done[B+T]=(test,test+'''
test("a refused import says when another one is still running", async () => {
  const { selectedFileRefusalNoticeV1 } = await import("../🟦️.ts");
  expect(selectedFileRefusalNoticeV1(new Error("selected-file.admission-busy"))).toBe("import-busy");
  expect(selectedFileRefusalNoticeV1(new Error("selected-file.owner-retired"))).toBe("import-failed");
  expect(selectedFileRefusalNoticeV1("selected-file.admission-busy")).toBe("import-failed");
});
''')
diff=''
for rel,(o,n) in done.items():
    pathlib.Path(rel).write_text(n,encoding='utf-8'); diff+=''.join(difflib.unified_diff(o.splitlines(True),n.splitlines(True),'a/'+rel,'b/'+rel))
t=pathlib.Path(sys.argv[1]); p=t/'import-busy-notice-on-l2n.patch'; p.write_text(diff,encoding='utf-8')
z=t/'freeze-l2n-2026-12-24.py'; s=z.read_text(encoding='utf-8'); q='"memory-follows-device-on-l2n-0507"'; assert q in s; s=s.replace(q,q+', "%s"'%p.name[:-6],1)
i=s.index('\n]',s.index('PATCHED = [\n'))
z.write_text(s[:i].rstrip(',')+',\n    ("%s", "%s"),'%(p.name,hashlib.sha256(p.read_bytes()).hexdigest())+s[i:],encoding='utf-8')
print('ok')
