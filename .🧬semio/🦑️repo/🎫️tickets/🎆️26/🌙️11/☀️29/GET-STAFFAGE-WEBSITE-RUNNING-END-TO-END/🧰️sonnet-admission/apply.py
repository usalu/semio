import json
B='/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⌨️command/🧭️selection/'
p=B+'🧬️schema/🔣️.json';s=open(p,encoding='utf8').read()
desc=json.loads(open(p,encoding='utf8').read())['properties']['capped']['const']
assert '"nesting"' not in s
i=s.index('"capped": {',s.index('"properties"'));j=s.index('"cases": {')
indent=s[s.rfind('\n',0,i)+1:i]
text="EN: The kernels whose commands run other repo commands as children (test-file and typecheck run `repo run`, a task runs `repo exec`, `repo cargo` and `repo graph`): their front door pins every kernel of the table, because a nested front door is admitted strictly to the group its parent pinned and a kernel outside that group is refused (\"Strict inherited partition admission required\"). The leaf kernels (preflight, dependencies, graph queries, cache) run no repo command and pin only their own. DE: Die Kerne, deren Befehle andere repo-Befehle als Kinder starten (test-file und typecheck starten `repo run`, eine Task `repo exec`, `repo cargo` und `repo graph`): ihre Vordertür pinnt jeden Kern der Tabelle, weil eine verschachtelte Vordertür strikt zur Gruppe ihres Elternteils zugelassen wird und ein Kern außerhalb dieser Gruppe verweigert wird (\"Strikte Zulassung der geerbten Partition erforderlich\"). Die Blattkerne (Preflight, Abhängigkeiten, Graphabfragen, Cache) starten keinen repo-Befehl und pinnen nur ihren eigenen."
block=json.dumps({"description":text,"const":{"kinds":["runtime","task","utility"]}},ensure_ascii=False,indent=2).replace('\n','\n'+indent)
s=s[:j]+'"nesting": '+block+',\n'+indent+s[j:]
s=s.replace('"capped",\n','"capped",\n    "nesting",\n',1) if '"capped",\n    "cases"' in s else s
open(p,'w',encoding='utf8').write(s)
json.loads(s)
q=B+'🔣️.json';f=open(q,encoding='utf8').read()
rows=[(["test-file","x/🥒️.feature"],1),(["typecheck","x"],1),(["run","example:test"],1),(["exec","--","cargo","check"],1),(["units","plan"],1),(["cargo","--","check"],1),(["graph"],0),(["show","projects"],0),(["preflight"],0),(["cargo","--help"],0),(["dependencies","sync"],0),(["cache","verify"],0),(["cache","verify","--tasks"],0)]
add='  "nesting": {\n    "kinds": ["runtime", "task", "utility"]\n  },\n  "nestingCases": [\n'+',\n'.join('    {"args": %s, "nests": %s}'%(json.dumps(a,ensure_ascii=False),'true' if n else 'false') for a,n in rows)+'\n  ],\n'
k=f.index('  "cases": [')
f=f[:k]+add+f[k:]
json.loads(f);open(q,'w',encoding='utf8').write(f)
