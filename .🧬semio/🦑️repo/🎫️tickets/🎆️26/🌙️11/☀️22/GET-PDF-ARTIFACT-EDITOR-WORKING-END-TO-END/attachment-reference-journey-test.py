import contextlib,io,pathlib,runpy,tempfile
HERE=pathlib.Path(__file__).parent
with contextlib.redirect_stdout(io.StringIO()):
 create=runpy.run_path(str(HERE/'attachment-reference-oracle.py'))['create']
# Avoid executing the journey oracle CLI when importing its functions.
source=(HERE/'attachment-reference-journey-oracle.py').read_text();namespace={'__file__':str(HERE/'attachment-reference-journey-oracle.py'),'__name__':'fixture_test'}
with contextlib.redirect_stdout(io.StringIO()):exec(source[:source.index("if sys.argv[1]=='fixture':")],namespace)
check=namespace['check']
with tempfile.TemporaryDirectory(dir=HERE/'🗑️generated') as d:
 for removed,stage,expect in [(None,'source',True),('sibling.txt','removed',True),(None,'removed',False),('held.txt','removed',False)]:
  path=pathlib.Path(d)/(str(removed)+'.pdf');path.write_bytes(create('annotation',removed)[0])
  try: check(path,stage);accepted=True
  except AssertionError:accepted=False
  assert accepted==expect,(removed,stage)
print('journey parser: 2 matching controls and 2 wrong-inventory negatives passed')
