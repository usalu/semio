import sys,json,os
B=sys.argv[1]+"/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/"
def load(p): return open(B+p).read()
def save(p,t):
    os.makedirs(os.path.dirname(B+p),exist_ok=True); open(B+p,'w').write(t)
def sub(t,old,new):
    assert t.count(old)==1,(old[:90],t.count(old)); return t.replace(old,new)

w=load("🪟️window/🦀️.rs")
anchor="/// 🧩️ Admits a dynamic text root into the fixed-capacity UI tree and preserves admission\n"
w=sub(w,anchor,'''/// 🩹️ The notice that takes the place of a view the guest cannot assemble: it says that the work is safe and names the view
/// and the refusal, so one view over its capacity never takes the guest and its unsaved work with it.
pub fn refused_view_tree(body_key: &str, locale: semio_ui_locale::Locale, refusal: &PluginAssemblyError) -> UiAssemblyResult<ComponentTree> {
    let sentence = LocalizedLabel::native("This view cannot be shown. Your work is safe and the other views keep working.", "Diese Ansicht kann nicht angezeigt werden. Deine Arbeit ist sicher und die anderen Ansichten funktionieren weiter.");
    let sentence = sentence.resolve(semio_ui_locale::Terminology::Native, locale);
    built_text_to_component_tree(semio_ui_locale::Label::data(format!("{sentence} ({body_key}: {})", refusal.code)))
}

'''+anchor)
w=w.rstrip("\n")+'''

#[cfg(test)]
#[path = "🧪️tests/🩹️refused-view/🦀️.rs"]
mod refused_view_tests;
'''
save("🪟️window/🦀️.rs",w)
save("🪟️window/🧪️tests/🧫️fixtures/🩹️refused-view/🔣️.json",json.dumps({"body":"raster.play.selection","code":"ui.fixed-capacity","cases":[
 {"locale":"en","notice":"This view cannot be shown. Your work is safe and the other views keep working. (raster.play.selection: ui.fixed-capacity)"},
 {"locale":"de","notice":"Diese Ansicht kann nicht angezeigt werden. Deine Arbeit ist sicher und die anderen Ansichten funktionieren weiter. (raster.play.selection: ui.fixed-capacity)"}]},ensure_ascii=False,indent=2)+"\n")
save("🪟️window/🧪️tests/🩹️refused-view/🦀️.rs",'''//! 🧪️ A refused view becomes a localized notice that names the view and the refusal.
use super::*;

#[test]
fn a_refused_view_is_replaced_by_a_localized_notice_that_names_it() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🩹️refused-view/🔣️.json")).unwrap();
    let refusal = PluginAssemblyError::new(fixture["code"].as_str().unwrap(), "fixed UI admission failed at ui-node-list.admission");
    for case in fixture["cases"].as_array().unwrap() {
        let locale = if case["locale"] == "de" { semio_ui_locale::Locale::De } else { semio_ui_locale::Locale::En };
        let tree = refused_view_tree(fixture["body"].as_str().unwrap(), locale, &refusal).unwrap();
        let Component::Text(props) = &tree.root.component else { panic!("a refused view is a text notice") };
        assert_eq!(props.value.0.as_str(), case["notice"].as_str().unwrap());
    }
}
''')

r="🧵️instance/🪢️members/📥️staging/🖼️render-surface/🦀️.rs"
s=load(r)
s=sub(s,"""        }) else{return Ok(None)};
        self.pending.retain_pending_render_tree(node);
        X::after_app_render""","""        }) else{return Ok(None)};
        if node.native_resources.is_none()&&semio_ui_runtime::surface_subtree_cost(&node.root).is_err(){return Err(semio_plugin_ownership::sdk_fault::PluginAssemblyError::new("ui.fixed-capacity",format!("fixed UI admission failed at ui-document.nodes ({UI_DOCUMENT_NODES})")).into())}
        self.pending.retain_pending_render_tree(node);
        X::after_app_render""")
s=sub(s,"Ok(tree)=>Ok(tree),Err(semio_plugin_ownership::sdk_fault::OriginalRenderFailure::Original(failure))","Ok(tree)=>Ok(tree),Err(semio_plugin_ownership::sdk_fault::OriginalRenderFailure::Assembly(refusal)) if self.pending.pending_render_tree.is_none()=>self.refuse_view(body_key,view_state,refusal,cx),Err(semio_plugin_ownership::sdk_fault::OriginalRenderFailure::Original(failure))")
s=sub(s,"""    /// 🕰️ Framework-owned, snapshot-independent""","""    /// 🩹️ A view the guest cannot assemble fails alone: the refusal is logged under its body key and a notice takes the view's place.
    fn refuse_view(&mut self,body_key:&str,view_state:&ViewModel,refusal:semio_plugin_ownership::sdk_fault::PluginAssemblyError,cx:&mut semio_framework_job::StepContext<'_>)->Result<Option<()>,semio_framework_job::OriginalTurnFailure>{
        semio_plugin_abi::pure::log("error",&format!("view.refused {body_key}: {}: {}",refusal.code,refusal.message));
        let Ok(notice)=semio_plugin_window_transient::refused_view_tree(body_key,view_state.locale,&refusal) else{return self.pending.retain_render_failure(semio_plugin_ownership::sdk_fault::OriginalRenderFailure::Assembly(refusal),cx)};
        self.pending.retain_pending_render_tree(notice);
        self.pending.pending_render_tree_ready=self.pending.close_pending_render_work_on_original(cx)?==Some(true);
        Ok(self.pending.pending_render_tree_ready.then_some(()))
    }

    /// 🕰️ Framework-owned, snapshot-independent""")
save(r,s)

c="🧵️instance/🪢️members/📦️packages/🦀️rust/Cargo.toml"
t=load(c)
t=sub(t,"semio-plugin-interaction = {",'semio-plugin-abi = { path = "../../../../🚪️io/📦️packages/🦀️rust" }\nsemio-plugin-interaction = {')
save(c,t)

L=sys.argv[1]+"/Cargo.lock"
if os.path.exists(L):
    t=open(L).read(); i=t.index('name = "semio-plugin-instance-members"'); j=t.index(']\n',i)
    block=t[i:j]
    if ' "semio-plugin-abi",\n' not in block:
        lines=block.split('\n'); k=lines.index('dependencies = [')+1
        deps=[l for l in lines[k:] if l.strip()]; deps=sorted(deps+[' "semio-plugin-abi",'],key=lambda l:l.strip().strip(',').strip('"'))
        block='\n'.join(lines[:k]+deps)+'\n'
        open(L,'w').write(t[:i]+block+t[j:])
