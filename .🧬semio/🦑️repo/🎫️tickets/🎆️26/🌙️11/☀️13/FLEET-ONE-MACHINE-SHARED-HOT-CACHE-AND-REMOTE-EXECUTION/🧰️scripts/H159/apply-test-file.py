import sys,os
sys.path.insert(0,os.path.dirname(__file__))
from lib import *
B=LIB+"🏗️build/🔬️test-file/"
S="stage-1"
edit(S,B+"🧬️schema/🔣️.json",'        "result",\n        "launcherScript",','        "result",\n        "needs",\n        "launcherScript",')
NEED_PROPS='''
        "needs": {
          "type": "object",
          "additionalProperties": false,
          "required": ["system", "conditions", "files"],
          "properties": {
            "system": {"type": "object", "additionalProperties": {"type": "object", "additionalProperties": false, "required": ["arguments"], "properties": {"arguments": {"type": "array", "items": {"type": "string"}}, "platforms": {"type": "array", "items": {"enum": ["darwin", "linux", "win32"]}}}}},
            "conditions": {"type": "object", "additionalProperties": {"type": "object", "additionalProperties": false, "required": ["kind"], "properties": {"kind": {"enum": ["case-sensitive-file-system", "volume-headroom"]}, "platforms": {"type": "array", "items": {"enum": ["darwin", "linux", "win32"]}}, "reference": {"type": "object", "additionalProperties": false, "required": ["file", "pointer"], "properties": {"file": {"type": "string", "minLength": 1}, "pointer": {"type": "string", "pattern": "^(/[A-Za-z0-9_-]+)+$"}}}, "extraGibibytes": {"type": "integer", "minimum": 0}}}},
            "files": {"type": "array", "items": {"$ref": "#/definitions/Need"}}
          }
        },'''
edit(S,B+"🧬️schema/🔣️.json",'''          "properties": {"variable": {"type": "string", "pattern": "^[A-Z][A-Z0-9_]*$"}}
        },''','''          "properties": {"variable": {"type": "string", "pattern": "^[A-Z][A-Z0-9_]*$"}}
        },'''+NEED_PROPS)
edit(S,B+"🧬️schema/🔣️.json",'''    "Policy": {
      "type": "object",''','''    "Need": {
      "type": "object",
      "additionalProperties": false,
      "required": ["file"],
      "properties": {
        "file": {"type": "string", "minLength": 1},
        "managed": {"type": "array", "items": {"type": "string", "pattern": "^[a-z][a-z0-9-]*$"}},
        "system": {"type": "array", "items": {"type": "string", "pattern": "^[a-z][a-z0-9-]*$"}},
        "conditions": {"type": "array", "items": {"type": "string", "pattern": "^[a-z][a-z0-9-]*$"}}
      }
    },
    "Unmet": {
      "type": "object",
      "additionalProperties": false,
      "required": ["kind", "id"],
      "properties": {"kind": {"enum": ["managed", "system", "condition"]}, "id": {"type": "string", "minLength": 1}}
    },
    "Policy": {
      "type": "object",''')
edit(S,B+"🧬️schema/🔣️.json",'''        "ranOn": {
          "type": "string",
          "minLength": 1
        }''','''        "ranOn": {
          "type": "string",
          "minLength": 1
        },
        "ranHere": {
          "type": "string",
          "minLength": 1
        },
        "unverified": {
          "type": "array",
          "minItems": 1,
          "items": {"$ref": "#/definitions/Unmet"}
        }''')
edit(S,B+"🔣️.json",'  "result": {"variable": "SEMIO_TEST_FILE_RESULT"},','''  "result": {"variable": "SEMIO_TEST_FILE_RESULT"},
  "needs": {
    "system": {
      "hdiutil": {"arguments": ["help"], "platforms": ["darwin"]}
    },
    "conditions": {
      "dependency-image-headroom": {"kind": "volume-headroom", "platforms": ["darwin"], "reference": {"file": "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🔣️policy.json", "pointer": "/partitions/dependencies/needBytes/darwin"}, "extraGibibytes": 10}
    },
    "files": [
      {"file": "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🧪️tests/🏎️nextest-configuration/🟦️.ts", "managed": ["cargo-nextest"]},
      {"file": "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🔍️discovery/🕸️runtime/🧪️tests/🟦️.ts", "managed": ["rust"]},
      {"file": "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️tests/🐹️executable-owners/🟦️.ts", "managed": ["go"]},
      {"file": "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🩺️doctor/🧪️tests/💽️storage-grow-image/🟦️.ts", "system": ["hdiutil"], "conditions": ["dependency-image-headroom"]}
    ]
  },''')
edit(S,B+"🟦️.ts",'ranOn?:string}>;\n/** 📤️','ranOn?:string;ranHere?:string;unverified?:readonly TestFileUnmetV1[]}>;\n/** 🚫️ One declared need of a test file that no machine could meet: a managed tool, a system tool or a condition of the machine. */\nexport type TestFileUnmetV1=Readonly<{kind:"managed"|"system"|"condition";id:string}>;\n/** 🧰️ What one test file declares it needs to run at all: managed tools (provisioned through `repo tools setup` when missing), system tools (only found) and conditions of the machine.\n * @see ./🧬️schema/🔣️.json */\nexport type TestFileNeedV1=Readonly<{file:string;managed?:readonly string[];system?:readonly string[];conditions?:readonly string[]}>;\n/** 📤️')
edit(S,B+"🟦️.ts",'''/** 🧮️ Counts the rows of a run by status. */''','''/** 🧰️ The declared needs of one test file (root-relative path), `undefined` when it declares none. */
export function testFileNeedV1(file:string,rules:TestFilePolicyV1=toolPolicy):TestFileNeedV1|undefined{
 return (rules.needs.files as readonly TestFileNeedV1[]).find(row=>row.file===file);
}

/** 🧮️ Counts the rows of a run by status. */''')
# texts
edit(S,B+"📖️texts/🔣️.json",'''    "row.not-run": {''','''    "row.not-verified": {
      "en": "NOT VERIFIED (no capable worker)  {file} ({suite}): {missing}",
      "de": "NICHT VERIFIZIERT (kein fähiger Worker)  {file} ({suite}): {missing}"
    },
    "row.ran-here": {
      "en": ", ran HERE (not on a worker): {reason}",
      "de": ", lief HIER (nicht auf einem Worker): {reason}"
    },
    "needs.managed": {
      "en": "managed tool {id}",
      "de": "verwaltetes Werkzeug {id}"
    },
    "needs.system": {
      "en": "system tool {id}",
      "de": "Systemwerkzeug {id}"
    },
    "needs.condition": {
      "en": "condition {id}",
      "de": "Bedingung {id}"
    },
    "run.not-verified": {
      "en": "[test-file] {file} is not verified: no machine has {missing}",
      "de": "[test-file] {file} ist nicht verifiziert: keine Maschine hat {missing}"
    },
    "run.provisioned": {
      "en": "[test-file] {file}: provisioned {tools} through the repository tool setup",
      "de": "[test-file] {file}: {tools} über das Werkzeug-Setup des Repositorys bereitgestellt"
    },
    "row.not-run": {''')
