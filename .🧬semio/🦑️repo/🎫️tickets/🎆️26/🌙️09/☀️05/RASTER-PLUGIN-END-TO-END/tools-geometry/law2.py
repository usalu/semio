import pathlib,difflib,sys,hashlib
rel='🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🔬️plugin-runtime-plugin-builder-contract-part-3/🧷️composed-checkpoint-commit/🦀️.rs'
f=pathlib.Path(rel); old=f.read_text(encoding='utf-8')
a='            assert_ne!(headed.spr, plain.spr, "{count} edits: the saved pair carries a head");\n'
assert old.count(a)==1
new=old.replace(a,a+'            let saved = store::os_store::text_format::print_document_save(source.stores.test_store().await.envelope(), None).await.expect("a save prints");\n            assert_eq!((&saved.pack, &saved.spr, saved.ops.len()), (&plain.pack, &plain.spr, 0), "{count} edits: a save stores the same binary pair and builds no text log");\n            assert!(!plain.ops.is_empty(), "{count} edits: the document pack still names its log");\n')
f.write_text(new,encoding='utf-8')
t=pathlib.Path(sys.argv[1]); p=t/'save-without-text-log-on-l2n.patch'
p.write_text(p.read_text(encoding='utf-8')+''.join(difflib.unified_diff(old.splitlines(True),new.splitlines(True),'a/'+rel,'b/'+rel)),encoding='utf-8')
z=t/'freeze-l2n-2026-12-24.py'; s=z.read_text(encoding='utf-8'); q='"worker-close-never-stalls-silently-on-l2n"'; assert q in s; s=s.replace(q,q+', "%s"'%p.name[:-6],1)
i=s.index('\n]',s.index('PATCHED = [\n'))
z.write_text(s[:i].rstrip(',')+',\n    ("%s", "%s"),'%(p.name,hashlib.sha256(p.read_bytes()).hexdigest())+s[i:],encoding='utf-8')
print('ok')
