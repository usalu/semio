import {readFileSync} from "node:fs";
import {expect,test} from "bun:test";
import Ajv from "ajv";
import fixtures from "../../../../../../../🧰️framework/🔨️modules/✍️editor/🧬️scene/🧪️tests/🧫️fixtures/⚙️settings/🔣️.json" with {type:"json"};
import schema from "../../../../../../../🧰️framework/🔨️modules/✍️editor/🧬️scene/🧬️schema/⚙️settings/🔣️.json" with {type:"json"};

test("the editor settings schema and both editor wire codecs close the same records",()=>{
 const accepts=new Ajv().compile(schema);
 for(const {input,accepted} of fixtures.cases)expect(accepts(input)).toBe(accepted);
 const source=readFileSync(new URL("../../../../../../../🧰️framework/🔨️modules/✍️editor/📐️viewport-and-settings-json/🦀️.rs",import.meta.url),"utf8");
 const closed=[...source.matchAll(/#\[serde\(rename_all = "camelCase", deny_unknown_fields\)\]\s*#\[value\(rename_all = "camelCase", deny_unknown_fields\)\]\s*pub\(super\) struct (\w+)/gu)].map(match=>match[1]);
 expect(closed).toEqual(["EditorSettingsJson","SemanticTokenJson","SelectableSpanJson","ByteRangeJson","PlaceholderJson","DiagnosticJson"]);
});
