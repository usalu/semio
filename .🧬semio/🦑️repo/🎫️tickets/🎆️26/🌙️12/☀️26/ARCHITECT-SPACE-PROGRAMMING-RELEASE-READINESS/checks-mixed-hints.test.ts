import {test, expect} from "bun:test";
import {readFileSync} from "node:fs";
const root="✏️s/🔌️plugins/🏛️architect/🗿️artifacts/🏛️program/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📌️panels/🩺️checks";
test("mixed unhinted findings require uniqueness across registers",()=>{const source=readFileSync(root+"/🦀️.rs","utf8"),lookup=source.slice(source.indexOf("fn entry_places"),source.indexOf("/// 🎯️ The group"));expect(lookup).toContain("let unhinted = indices.iter().any");expect(lookup).toContain("hint.is_some_and(|hint| hint != register)");expect(lookup).toContain("if *unhinted { places.remove(id); ambiguous.insert(id); }");});
