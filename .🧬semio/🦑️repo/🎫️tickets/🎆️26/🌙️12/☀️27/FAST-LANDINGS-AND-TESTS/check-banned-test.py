"""🧪️ Laws of `check-banned.py`: folder, suite, pattern and neighbour with one banned file each, and their counter-examples. Starts nothing."""
import importlib.util,os
s=importlib.util.spec_from_file_location('c',os.path.join(os.path.dirname(os.path.abspath(__file__)),'check-banned.py'));c=importlib.util.module_from_spec(s);s.loader.exec_module(c)
T='🧰️framework/a/🧪️tests/';BAD=T+'🟦️.ts';ban={BAD:'a'};tables={'suite-a':['🧰️framework/a'],'suite-b':['🧰️framework/b']}
for name,text,want in [
 ('named',f"repo test-file -- '{BAD}'",'named'),('another file',f"repo test-file -- '{T}x/🟦️.ts'",None),
 ('folder above',"repo test-file -- '🧰️framework/a'",'folder'),('its own folder',f"repo test-file -- {T}",'folder'),('a name is no prefix',"repo test-file -- '🧰️framework/ab'",None),
 ('suite','repo test suite-a --language=en','suite'),('suite by option','repo test --suite=suite-a','suite'),('another suite','repo test suite-b',None),
 ('pattern',"repo test-file -- '🧰️framework/a/**/*.ts'",'pattern'),('double star at the top',"repo test-file -- '🧰️framework/**/🟦️.ts'",'pattern'),('another pattern',"repo test-file -- '🧰️framework/b/**/*.ts'",None),
 ('data file beside',f"repo test-file -- '{T}🔣️.json'",'beside'),('variable',f"L='🧰️framework/a'\nrepo test-file -- \"$L/🧪️tests/🟦️.ts\"",'named'),('absolute path',f"repo test-file -- '/Users/x/semio/{BAD}'",'named'),
 ('variable never used',"L='🧰️framework/a'\necho done",None),('list in a variable',f"FILES='{T}x/🟦️.ts {BAD}'\nrepo test-file -- $FILES",'named'),('array',f"A=('{BAD}' b)\nrepo test-file -- \"${{A[@]}}\"",'named'),
 ('type check starts no test',f"repo stage typecheck x -- '{BAD}'",None),('test after a type check',f"repo stage typecheck x; repo stage test x -- '{BAD}'",'named'),('a word that only looks like it',f"repo test-file -- typecheck '{BAD}'",'named'),
 ('line continued',f"repo test-file -- \\\n '{BAD}'",'named'),('comment',f"# never '{BAD}'",None)]:
    found,unread=c.hits(text,ban,tables);got=found[0][1] if found else None
    assert (got is None)==(want is None) and (want is None or want in got) and not unread and all(p==BAD for p,_ in found),(name,got,unread);print('ok',name)
f,u=c.hits('repo test-file -- "$UNKNOWN/🧪️tests/🟦️.ts"',ban,tables);assert not f and len(u)==1;print('ok a variable nobody set is said')
