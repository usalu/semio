"""apply.py live | apply.py copy. Batch 4: stale laws only (history panel built pages, 7 KB progress records against 4096-byte fixture grants), and the preview law that drove the preview unlike the reactor goes."""
import os,sys,re; T=os.path.dirname(os.path.dirname(os.path.abspath(__file__))); sys.path.insert(0,T+'/runtime-preview'); from rt_edit import ROOT, COPY
BASE={'live':ROOT,'copy':COPY}[sys.argv[1]]
def edit(path,old,new,count=1):
    p=os.path.join(BASE,path); s=open(p,encoding='utf8').read()
    if s.count(new)>=count and (old in new or s.count(old)==0): return
    assert s.count(old)==count,(p,old[:80],s.count(old))
    open(p,'w',encoding='utf8').write(s.replace(old,new)); print('edited',path)
P='🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/'
R=P+'🧪️tests/🔬️plugin-runtime-plugin-builder-contract-part-7/🧭️ribbon-menus-and-surface-context/🦀️.rs'
for base in (BASE,):
    path=os.path.join(base,R); text=open(path,encoding='utf8').read()
    start=text.find('    /// 🪜️ LAW: a pending preview keeps its turns'); end=text.find('    /// 🎯️ M1 decision: an `ActionId.version` beyond one')
    if start>=0 and end>start: open(path,'w',encoding='utf8').write(text[:start]+text[end:]); print('dropped preview law',base==COPY)
H=P+'🧪️tests/🔬️plugin-runtime-plugin-builder-contract-part-7/🗒️peers-clipboard-and-history-panel/🦀️.rs'
arena='        let _arena = semio_plugin_testing_laws::FixtureUiArena::admit();\n'
helper='''    /// 🧺️ Retires the built-node pages a dropped panel handed back, as the reactor's turns do, before its UI arena closes.
    struct RetiredBuiltPages;

    impl Drop for RetiredBuiltPages {
        fn drop(&mut self) {
            while !semio_ui_contract::close_built_node_page_one() {}
        }
    }

    #[semio_framework_async_macros::async_test]
    async fn ui_history_panel_filters_rows_and_gates_the_backwards_action() {'''
for base in (BASE,):
    path=os.path.join(base,H); text=open(path,encoding='utf8').read()
    if 'RetiredBuiltPages' in text: continue
    head='    #[semio_framework_async_macros::async_test]\n    async fn ui_history_panel_filters_rows_and_gates_the_backwards_action() {'
    assert text.count(head)==1 and text.count(arena)>=4, path
    open(path,'w',encoding='utf8').write(text.replace(head,helper).replace(arena,arena+'        let _pages = RetiredBuiltPages;\n')); print('drained pages',base==COPY)
U=P+'🖥️host/🔀️post-turn-relay/🎟️unit/'
edit(U+'🌱️canonical.rs','pub(crate) const FIXTURE_TURN_BOUND:usize=2*4096;\n','''pub(crate) const FIXTURE_TURN_BOUND:usize=2*4096;
#[cfg(test)]
/// 📏️ Copy bytes one fixture turn supplies: one page of payload beside the unit's own progress record and birth metadata.
pub(crate) fn fixture_turn_copy_bytes()->usize{4096+crate::SourceJsonEncoder::minimum_birth_metadata_copy_bytes()+std::mem::size_of::<Option<semio_plugin_host_guest_runtime::OwnedOriginalCallProgress>>()+std::mem::size_of::<Option<semio_framework_job::OriginalSourceBinding>>()+std::mem::size_of::<usize>()}
''')
old='maximum_copy_bytes:4096+crate::SourceJsonEncoder::minimum_birth_metadata_copy_bytes(),'
for name,count in (('🦀️.rs',1),('📥️input.rs',2),('🏷️job.rs',1)): edit(U+name,old,'maximum_copy_bytes:crate::original_unit_flow::fixture_turn_copy_bytes(),',count)
edit(P+'🖥️host/🔀️post-turn-relay/🌱️native-admission/🔐️query-lease-tests.rs',
 'maximum_copy_bytes: 4096, maximum_capacity_bytes: 4096,','maximum_copy_bytes: 4096+2*std::mem::size_of::<OriginalTurnFailure>(), maximum_capacity_bytes: 4096,')
