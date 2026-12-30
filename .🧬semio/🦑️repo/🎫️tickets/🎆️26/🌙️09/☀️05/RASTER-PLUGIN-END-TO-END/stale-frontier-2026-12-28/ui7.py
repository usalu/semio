import sys,re
B=sys.argv[1]+"/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/"
def sub(p,a,b,n=1):
    s=open(B+p).read(); assert s.count(a)==n,(p[-60:],a[:70],s.count(a)); open(B+p,'w').write(s.replace(a,b))
R="🛟️browser-recovery/🟦️.ts"
sub(R,'''  const language = locale.toLowerCase().startsWith("de") ? "de" : "en";
  const recent''','''  const text = (key: keyof typeof BROWSER_RECOVERY_TEXT_V1) => localizedLabelTextV1(BROWSER_RECOVERY_TEXT_V1[key], locale);
  const recent''')
sub(R,"if (recent.length < 2) return BROWSER_RECOVERY_TEXT_V1.once[language];",'if (recent.length < 2) return text("once");')
sub(R,'return `${BROWSER_RECOVERY_TEXT_V1[lead][language]} ${BROWSER_RECOVERY_TEXT_V1[restorable ? "keptRestorable" : "kept"][language]}`;','return `${text(lead)} ${text(restorable ? "keptRestorable" : "kept")}`;')
sub(R,'''  const language = locale.toLowerCase().startsWith("de") ? "de" : "en";
  return DOCUMENT_OPENING_TEXT_V1[part][language].replace("{done}", new Intl.NumberFormat(language).format(state.completed));''','''  const written = (language: "en" | "de") => DOCUMENT_OPENING_TEXT_V1[part][language].replace("{done}", new Intl.NumberFormat(language).format(state.completed));
  return localizedLabelTextV1({ en: written("en"), de: written("de") }, locale);''')
s=open(B+R).read()
if "localizedLabelTextV1 }" not in s and "import { localizedLabelTextV1" not in s:
    i=s.index("import ")
    s=s[:i]+'import { localizedLabelTextV1 } from "../📣️replay-refusal/🟦️.ts";\n'+s[i:]
    open(B+R,'w').write(s)
sub("🎯️input-ledger/🟦️.ts",'return locale.toLowerCase().startsWith("de") ? `Die letzte Änderung wurde nicht durchgeführt (${code}).` : `The last change was not made (${code}).`;',
    'return localizedLabelTextV1({ en: `The last change was not made (${code}).`, de: `Die letzte Änderung wurde nicht durchgeführt (${code}).` }, locale);')
if "documentSwitchesV1" in open(B+"🔎️command-bar/🔶️scope/🧪️tests/🟦️.tsx").read() and "sessionRef" not in open(B+"🔎️command-bar/🔶️scope/🧪️tests/🟦️.tsx").read(): sub("🔎️command-bar/🔶️scope/🧪️tests/🟦️.tsx","    documents: { documentSwitchesV1: createDocumentSwitchesV1() },\n","    documents: { documentSwitchesV1: createDocumentSwitchesV1() }, sessionRef: { current: null },\n")
T="🗃️browser-documents/🧪️tests/🧩️component/🟦️.tsx"
s=open(B+T).read()
a='  it("does not forget or reload when deleting the active copy lacks a safe cross-store operation"'
i=s.index(a); j=s.index("\n  });\n",i)+len("\n  });\n")
new='''  it("forgets the active copy only after a confirmation and leaves its removal for the next page", async () => {
    const reload = vi.fn(), onForget = vi.fn(), onNew = vi.fn();
    vi.stubGlobal("location", { reload });
    sessionStorage.clear();
    const view = show("en", "one", vi.fn(), onForget, onNew);
    try {
      await waitFor(() => expect(button(view, "forget")).not.toBeNull());
      await userEvent.click(button(view, "forget")!);
      expect(onForget).not.toHaveBeenCalled(); expect(reload).not.toHaveBeenCalled(); expect(sessionStorage.length).toBe(0);
      await userEvent.click(button(view, "confirm-delete")!);
      expect(onForget).toHaveBeenCalledExactlyOnceWith("one"); expect(reload).toHaveBeenCalledOnce(); expect(onNew).not.toHaveBeenCalled();
      expect(JSON.parse(sessionStorage.getItem(sessionStorage.key(0)!)!)).toMatchObject({ documentId: "one" });
    } finally { sessionStorage.clear(); view.unmount(); vi.unstubAllGlobals(); }
  });
'''
open(B+T,'w').write(s[:i]+new+s[j:])
