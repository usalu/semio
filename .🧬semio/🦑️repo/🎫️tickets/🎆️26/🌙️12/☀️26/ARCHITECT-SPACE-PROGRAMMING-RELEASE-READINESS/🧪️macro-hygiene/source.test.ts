import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
const macro="🧰️framework/🔨️modules/🔀️dispatch/🦀️.rs";
const owner="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔌️app/🦀️.rs";
const manifest="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔌️app/📦️packages/🦀️rust/Cargo.toml";
test("dispatch source rewrites the owner-root path in captured output",()=>{
 const src=readFileSync(macro,"utf8"),item=readFileSync(owner,"utf8"),toml=readFileSync(manifest,"utf8");
 expect(toml).toContain('path = "../../🦀️.rs"');
 expect(item).toContain('pub struct TypedEffectHandoff');
 expect(item).toMatch(/#\[dyn_enum\(delegate\)\]\s*pub trait PluginApp/);
 expect(item).toMatch(/fn take_typed_effect_handoff\([^\n]+->Option<crate::TypedEffectHandoff>/);
 expect(src).toContain('let body = hygienic_crate_paths(analyze_and_build_body(item_trait));');
 expect(src).toContain('TokenTree::Ident(name) if name == "crate"');
 expect(src).toContain("TokenTree::Punct(Punct::new('$', Spacing::Alone))");
 expect(src).toContain('hygienic_crate_paths(group.stream())');
 expect(src).toContain('let declared_output = &sig.output;');
});
