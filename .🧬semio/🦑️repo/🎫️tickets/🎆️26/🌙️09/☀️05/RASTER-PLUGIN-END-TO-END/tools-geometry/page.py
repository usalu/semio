import pathlib,difflib,sys,json,hashlib
B='🧰️framework/🛍️products/💻️os/🔨️modules/'
E=B+'📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/'
done={}
def edit(rel,pairs):
    f=pathlib.Path(rel); old=f.read_text(encoding='utf-8'); new=old
    for a,b in pairs:
        assert new.count(a)==1,(rel[-50:],a[:70],new.count(a)); new=new.replace(a,b)
    done[rel]=(old,new)
M=E+'⚡️host-effects/🛟️document-recovery/'
done[M+'🟦️.ts']=('','''/** 🛟️ The website keeps earlier copies of a document: the page says whether a load worked, and tells the person when an
 * earlier copy took the place of one that did not open. */
export type RecoveryPorts = Readonly<{ fetch: (input: string, init?: RequestInit) => Promise<Response>; storage: Pick<Storage, "getItem" | "setItem">; locale: string }>;

const address = (route: "opened" | "failed" | "aside", path: string, documentId: string): string => `/semio-backbone/${route}?uri=${encodeURIComponent(`folder://${path}`)}&documentId=${encodeURIComponent(documentId)}`;

/** 🗣️ The notice, with the time the failed copy was set aside. */
export function recoveryNoticeV1(locale: string, at: number): string {
  const german = locale.startsWith("de");
  const time = new Intl.DateTimeFormat(german ? "de-DE" : "en-GB", { hour: "2-digit", minute: "2-digit" }).format(at);
  return german ? `Die letzte Änderung konnte nicht wiederhergestellt werden (${time}). Alles davor ist wiederhergestellt.` : `The last change could not be restored (${time}). Everything before it was.`;
}

/** ✅️ Confirms a load and returns the notice to show once for every copy that was set aside since the person was last told. */
export async function confirmOpenedV1(ports: RecoveryPorts, path: string, documentId: string): Promise<string | null> {
  await ports.fetch(address("opened", path, documentId), { method: "POST" });
  const reply = await ports.fetch(address("aside", path, documentId));
  if (!reply.ok) return null;
  const latest = Math.max(0, ...((await reply.json()) as readonly { readonly at: number }[]).map((row) => row.at));
  const seen = `semio.recovery-told.${path}/${documentId}`;
  if (latest <= Number(ports.storage.getItem(seen) ?? 0)) return null;
  ports.storage.setItem(seen, String(latest));
  return recoveryNoticeV1(ports.locale, latest);
}

/** ❌️ Reports a load that failed, so the next page start opens an earlier copy. */
export async function reportFailedOpenV1(ports: Pick<RecoveryPorts, "fetch">, path: string, documentId: string): Promise<void> {
  await ports.fetch(address("failed", path, documentId), { method: "POST" });
}
''')
T=M+'🧪️tests/'
law={"cases":[{"name":"nothing was set aside","aside":[],"told":None,"notice":False},{"name":"a new set-aside copy is told once","aside":[{"at":1000}],"told":None,"notice":True},{"name":"an already told one stays quiet","aside":[{"at":1000}],"told":"1000","notice":False},{"name":"a newer failure is told again","aside":[{"at":1000},{"at":2000}],"told":"1000","notice":True}]}
done[T+'🔣️.json']=('',json.dumps(law)+'\n')
done[T+'🟦️.ts']=('','''/** 🛟️ A load is confirmed or reported, and each set-aside copy is told to the person once, in English and German. */
import { expect, test } from "bun:test";
import { confirmOpenedV1, reportFailedOpenV1 } from "../🟦️.ts";
import law from "./🔣️.json" with { type: "json" };

test("the person hears once about every copy that was set aside", async () => {
  for (const row of law.cases) {
    for (const [locale, words] of [["en", "could not be restored"], ["de", "konnte nicht wiederhergestellt werden"]] as const) {
      const calls: string[] = [], told = new Map<string, string>(row.told === null ? [] : [["semio.recovery-told.a/d", row.told]]);
      const fetch = async (input: string, init?: RequestInit) => {
        calls.push(`${init?.method ?? "GET"} ${input.split("?")[0]}`);
        return new Response(JSON.stringify(row.aside), { status: 200 });
      };
      const notice = await confirmOpenedV1({ fetch, storage: { getItem: (key) => told.get(key) ?? null, setItem: (key, value) => void told.set(key, value) }, locale }, "a", "d");
      expect([row.name, notice?.includes(words) ?? false]).toEqual([row.name, row.notice]);
      expect(calls).toEqual(["POST /semio-backbone/opened", "GET /semio-backbone/aside"]);
    }
  }
  const failed: string[] = [];
  await reportFailedOpenV1({ fetch: async (input, init) => (failed.push(`${init?.method} ${input}`), new Response()) }, "a", "d");
  expect(failed).toEqual(["POST /semio-backbone/failed?uri=folder%3A%2F%2Fa&documentId=d"]);
});
''')
H=E+'🧵️backbone-worker/📬️document-event-messages/🟦️.ts'
t=pathlib.Path(H).read_text(encoding='utf-8')
first=[l for l in t.split('\n') if l.startswith('import ')][0]
edit(H,[(first,'import { confirmOpenedV1, reportFailedOpenV1 } from "../../⚡️host-effects/🛟️document-recovery/🟦️.ts";\nimport { staticSiteV1 } from "../../../🛠️ShellHelpers/🧊️static-site/🟦️.ts";\n'+first),
 ('        const file = resolveManifestLabel(entry.session.app.label, uiTerminologyRef.current, uiLocaleRef.current) || entry.session.app.id;\n','        const file = resolveManifestLabel(entry.session.app.label, uiTerminologyRef.current, uiLocaleRef.current) || entry.session.app.id;\n        const folder = staticSiteV1() ? entry.persistenceBindings.find((binding) => binding.kind === "folder") : undefined;\n'),
 ('          if (!held()) return;\n          if (failure !== null) {\n','          if (!held()) return;\n          if (failure !== null && folder !== undefined) {\n            console.error("[os-shell] the document did not open; an earlier copy takes its place", message.documentId, failure.error instanceof Error ? failure.error.message : String(failure.error));\n            await reportFailedOpenV1({ fetch: (input, init) => fetch(input, init) }, folder.path, message.documentId);\n            globalThis.location.reload();\n            return;\n          }\n          if (failure !== null) {\n'),
 ('        if (outcome !== "held") return;\n','        if (outcome !== "held") return;\n        if (folder !== undefined) {\n          void confirmOpenedV1({ fetch: (input, init) => fetch(input, init), storage: globalThis.localStorage, locale: uiLocaleRef.current }, folder.path, message.documentId).then((notice) => {\n            if (notice !== null) showTransientNoticeRef.current(notice, "warning", "document.recovered");\n          });\n        }\n')])
F=B+'🏪️store/👷️worker/📁️folder/🟦️.ts'
edit(F,[('(await fetchWithTimeout(folderEnvelopeUrl(binding, state.config.documentId), undefined, {','(await fetchWithTimeout(`${folderEnvelopeUrl(binding, state.config.documentId)}${state.folderBootstrapped ? "" : "&attempt=1"}`, undefined, {')])
diff=''
for rel,(o,n) in done.items():
    p=pathlib.Path(rel); p.parent.mkdir(parents=True,exist_ok=True); p.write_text(n,encoding='utf-8')
    diff+=''.join(difflib.unified_diff(o.splitlines(True),n.splitlines(True),('a/'+rel) if o else '/dev/null','b/'+rel))
t=pathlib.Path(sys.argv[1]); p=t/'document-recovery-page-on-l2n.patch'; p.write_text(diff,encoding='utf-8')
z=t/'freeze-l2n-2026-12-24.py'; s=z.read_text(encoding='utf-8'); q='"guard-counts-replaced-pixels-on-l2n"'; assert q in s; s=s.replace(q,q+', "%s"'%p.name[:-6],1)
i=s.index('\n]',s.index('PATCHED = [\n'))
z.write_text(s[:i].rstrip(',')+',\n    ("%s", "%s"),'%(p.name,hashlib.sha256(p.read_bytes()).hexdigest())+s[i:],encoding='utf-8')
print('ok')
