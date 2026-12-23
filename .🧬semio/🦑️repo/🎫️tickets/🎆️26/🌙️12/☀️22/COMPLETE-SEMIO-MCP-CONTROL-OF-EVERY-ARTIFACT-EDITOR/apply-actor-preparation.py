# 🧊️ Makes the actor preparation the only form of `plugin_exports!`, so no composition can ship without it: edits the macro and drops the former `prepare` argument where it was written: python3 apply-actor-preparation.py [tree root, default .]
import glob,os,re,sys
root=sys.argv[1] if len(sys.argv)>1 else '.'
macro=os.path.join(root,'🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📣️macros/⚛️wp4-reactor/🦀️.rs')
source=open(macro).read()
if '$role' not in source:
    print('macro already has the one form')
else:
    def rep(pattern,replacement,count):
        global source
        source,found=re.subn(pattern,replacement,source)
        assert found==count,(pattern,found,'apply by hand')
    rep(r'    \(\$mounted_policy:expr, \$bundle_fn:expr, \$app:ty, prepare\) => \{\n        \$crate::__semio_plugin_actor_exports!\([^\n]*\n    \};\n','',1)
    rep(r'\|\| \{\}, on_open\);',r'|| {});',1)
    rep(r'#\[doc\(hidden\)\]\n#\[macro_export\]\nmacro_rules! __semio_actor_preparation_export \{\n    \(on_open, [^\n]*\n    \(prepare, \$runtime:ident, \$ensure:ident\) => \{',
        '/// 🧊️ Exports the import-free constructor whose memory the describe step ships as the actor image: a host restores it instead of assembling the plugin at every open.\n#[doc(hidden)]\n#[macro_export]\nmacro_rules! __semio_actor_preparation_export {\n    ($runtime:ident, $ensure:ident) => {',1)
    rep(r'\$refresh:expr, \$role:ident\) => \{','$refresh:expr) => {',1)
    rep(r'__semio_actor_preparation_export!\(\$role, ','__semio_actor_preparation_export!(',1)
    rep(r',\n            on_open\n        \);','\n        );',1)
    open(macro+'.next','w').write(source); os.replace(macro+'.next',macro)
    print('macro: one form')
for path in glob.glob(os.path.join(root,'🌎️hub/🧩️compositions/**/🧩️component/🦀️.rs'),recursive=True):
    text=open(path).read()
    changed=re.sub(r'^(semio_plugin::plugin_exports!\(.*), prepare\);$',r'\1);',text,flags=re.M)
    if changed!=text:
        open(path+'.next','w').write(changed); os.replace(path+'.next',path); print('dropped the argument in',path)
