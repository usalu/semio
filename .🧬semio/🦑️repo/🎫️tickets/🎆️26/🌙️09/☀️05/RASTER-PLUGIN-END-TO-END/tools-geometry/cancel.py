import pathlib,difflib,sys,hashlib
E='🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/'
done={}
def edit(rel,pairs):
    f=pathlib.Path(E+rel); old=f.read_text(encoding='utf-8'); new=old
    for a,b in pairs:
        assert new.count(a)==1,(a[:70],new.count(a)); new=new.replace(a,b)
    done[E+rel]=(old,new)
M='⚡️host-effects/🛟️document-recovery/'
edit(M+'🟦️.ts',[('(route: "opened" | "failed" | "aside",','(route: "opened" | "failed" | "cancelled" | "aside",'),
 ('/** ❌️ Reports a load that failed,','/** ⏹️ Reports a load the person cancelled: nothing is set aside and nothing counts as opened. */\nexport async function reportCancelledOpenV1(ports: Pick<RecoveryPorts, "fetch">, path: string, documentId: string): Promise<void> {\n  await ports.fetch(address("cancelled", path, documentId), { method: "POST" });\n}\n\n/** ❌️ Reports a load that failed,')])
edit(M+'🧪️tests/🟦️.ts',[('import { confirmOpenedV1, reportFailedOpenV1 }','import { confirmOpenedV1, reportCancelledOpenV1, reportFailedOpenV1 }'),
 ('  expect(failed).toEqual(["POST /semio-backbone/failed?uri=folder%3A%2F%2Fa&documentId=d"]);\n','  expect(failed).toEqual(["POST /semio-backbone/failed?uri=folder%3A%2F%2Fa&documentId=d"]);\n  const cancelled: string[] = [];\n  await reportCancelledOpenV1({ fetch: async (input, init) => (cancelled.push(`${init?.method} ${input}`), new Response()) }, "a", "d");\n  expect(cancelled).toEqual(["POST /semio-backbone/cancelled?uri=folder%3A%2F%2Fa&documentId=d"]);\n')])
H='🧵️backbone-worker/📬️document-event-messages/🟦️.ts'
edit(H,[('import { confirmOpenedV1, reportFailedOpenV1 }','import { confirmOpenedV1, reportCancelledOpenV1, reportFailedOpenV1 }'),
 ('          if (!held()) return;\n          if (failure !== null && folder !== undefined) {\n','          if (!held()) return;\n          if (failure === null && folder !== undefined) await reportCancelledOpenV1({ fetch: (input, init) => fetch(input, init) }, folder.path, message.documentId);\n          if (failure !== null && folder !== undefined) {\n'),
 ('        if (outcome !== "held") return;\n','        if (outcome === "cancelled" && folder !== undefined) void reportCancelledOpenV1({ fetch: (input, init) => fetch(input, init) }, folder.path, message.documentId);\n        if (outcome !== "held") return;\n')])
diff=''
for rel,(o,n) in done.items():
    pathlib.Path(rel).write_text(n,encoding='utf-8'); diff+=''.join(difflib.unified_diff(o.splitlines(True),n.splitlines(True),'a/'+rel,'b/'+rel))
t=pathlib.Path(sys.argv[1]); p=t/'document-recovery-cancelled-on-l2n.patch'; p.write_text(diff,encoding='utf-8')
z=t/'freeze-l2n-2026-12-24.py'; s=z.read_text(encoding='utf-8'); q='"document-recovery-page-on-l2n"'; assert q in s; s=s.replace(q,q+', "%s"'%p.name[:-6],1)
i=s.index('\n]',s.index('PATCHED = [\n'))
z.write_text(s[:i].rstrip(',')+',\n    ("%s", "%s"),'%(p.name,hashlib.sha256(p.read_bytes()).hexdigest())+s[i:],encoding='utf-8')
print('ok')
