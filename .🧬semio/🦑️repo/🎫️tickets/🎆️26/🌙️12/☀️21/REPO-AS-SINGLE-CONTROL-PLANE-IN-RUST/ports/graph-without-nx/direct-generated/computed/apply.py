"""📦️ Places the computed-import walk, the sealer's answers, the reader of the direct route, their cases and one declaration beside every loader into a tree.

usage: python3 -I apply.py <tree root>   (the tree holds the five edited files, with ports/native-execution/5-run.patch in place)
"""
import collections
import json
import pathlib
import shutil
import sys

here, tree = pathlib.Path(__file__).resolve().parent, pathlib.Path(sys.argv[1])
build = tree / "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build"
walk, tests, queries = build / "🕸️graph/🎲️computed-imports", build / "🧪️tests/🕸️graph/🎲️computed-imports", build / "🗂️queries"
placed = [("module.ts", walk / "🟦️.ts"), ("🧬️schema/🔣️.json", walk / "🧬️schema/🔣️.json"), ("answers.ts", walk / "🔏️answers/🟦️.ts"),
          ("test.ts", tests / "🟦️.ts"), ("cases.json", tests / "🔣️.json"), ("answers.test.ts", tests / "🔏️answers/🟦️.ts"),
          ("direct_answer.rs", queries / "direct_answer.rs"), ("direct-answer.rs", queries / "🧪️tests/direct-answer.rs"), ("direct-answer.json", queries / "🧪️tests/direct-answer.json")]
for source, target in placed:
    target.parent.mkdir(parents=True, exist_ok=True)
    shutil.copy(here / source, target)


def edit(path, old, new):
    text = path.read_text(encoding="utf-8")
    assert text.count(old) == 1, (path.name, old[:80], text.count(old))
    path.write_text(text.replace(old, new), encoding="utf-8")


route = queries / "current_plan.rs"
edit(route, '#[path = "direct_lane.rs"]\n', '#[path = "direct_answer.rs"]\nmod direct_answer;\n\n#[path = "direct_lane.rs"]\n')
edit(route, '    let Ok(executable) = std::env::current_exe() else { step_aside(phase, language, "executable", noted); return None; };\n    let Some(executable) = executable.to_str()',
     '''    for step in &steps {
        let of = |key: &str| step.env.iter().find(|(name, _)| name == key).map_or("", |(_, value)| value.as_str());
        let task = format!("{}:{}", of("SEMIO_TASK_PROJECT"), of("SEMIO_TASK_TARGET"));
        let cwd = step.cwd.strip_prefix(root).ok().and_then(Path::to_str).filter(|path| !path.is_empty()).unwrap_or(".").replace('\\\\', "/");
        match direct_answer::verdict(root, &task, &step.argv, &cwd) {
            direct_answer::Verdict::Free => {}
            direct_answer::Verdict::Generated => { step_aside(phase, language, "generated", noted); return None; }
            direct_answer::Verdict::Unanswered => { step_aside(phase, language, "unanswered", noted); return None; }
            direct_answer::Verdict::Stale => { step_aside(phase, language, "stale", noted); return None; }
        }
    }
    let Ok(executable) = std::env::current_exe() else { step_aside(phase, language, "executable", noted); return None; };
    let Some(executable) = executable.to_str()''')

policy = build / "🔣️policy.json"
for before, rows in [('        "generator": "a project is owned by a generator",\n', {"generated": "the script of a task can load generated files", "unanswered": "no sealed answer says what the script of a task can load", "stale": "the sealed answer of a task is older than the files it was read from"}),
                     ('        "generator": "ein Projekt gehört einem Generator",\n', {"generated": "das Skript einer Aufgabe kann erzeugte Dateien laden", "unanswered": "keine versiegelte Antwort sagt, was das Skript einer Aufgabe laden kann", "stale": "die versiegelte Antwort einer Aufgabe ist älter als die Dateien, aus denen sie gelesen wurde"})]:
    edit(policy, before, before + "".join(f"        {json.dumps(key)}: {json.dumps(value, ensure_ascii=False)},\n" for key, value in rows.items()))

reasons = queries / "🧪️tests/direct-declined.json"
listed = json.loads(reasons.read_text(encoding="utf-8"))["reasons"]
for name in ("generated", "stale", "unanswered"):
    following = min(row for row in listed if row > name)
    edit(reasons, f'  "{following}"', f'  "{name}",\n  "{following}"')
    listed.append(name)

host = build / "🕸️graph/🕰️host/🟦️.ts"
edit(host, "      return result;\n    },\n    storeOptions:", '      if(rebuilding)await sealDirectAnswersAfterBuildV1(root,invocation);\n      return result;\n    },\n    storeOptions:')
edit(host, "/** 🧹️ After a build, removes the observation blocks", '''/** 🔏️ After a build, renews the answers the direct route reads; a script without a current one takes the sealed route, so a failure costs only the direct start. */
async function sealDirectAnswersAfterBuildV1(root:string,invocation:ScriptInvocation):Promise<void>{
  try{
    const {runOwnedCommand}=await import("../../../../../../../🔨️modules/🏃️process/🎛️owned-execution/🟦️.ts");
    const language=resolveLanguageV1(CATALOG_LANGUAGES_V1,[],process.env).language;
    await runOwnedCommand(process.execPath,[join(import.meta.dirname,"../🎲️computed-imports/🔏️answers/🟦️.ts"),root,language],root,"graph:direct-answers",600000,{env:process.env,signal:invocation.control.signal});
  }catch(error){if(invocation.control.signal.aborted)throw error;process.stderr.write("graph: "+String((error as Error).message)+"\\n");}
}


/** 🧹️ After a build, removes the observation blocks''')

closed = build / "🏃️execution/🧬️schema/🚀️direct-run.json"
text = closed.read_text(encoding="utf-8")
for before, after in [('        "executable",\n', '        "generated",\n        "stale",\n        "unanswered",\n        "executable",\n'),
                      ('        "executable": {\n         "type": "string",\n         "minLength": 1\n        },\n', "".join(f'        "{name}": {{\n         "type": "string",\n         "minLength": 1\n        }},\n' for name in ("generated", "stale", "unanswered", "executable")))]:
    assert text.count(before) == 2, (closed.name, before)
    text = text.replace(before, after)
closed.write_text(text, encoding="utf-8")

folders = collections.defaultdict(dict)
for loader, declaration in json.loads((here / "declarations.json").read_text(encoding="utf-8")).items():
    path = pathlib.PurePosixPath(loader)
    folders[path.parent][path.name] = declaration
for folder, rows in folders.items():
    target = tree / folder / "🎲️computed-imports/🔣️.json"
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_text(json.dumps(rows, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")
print(f"placed {len(folders)} declarations")
