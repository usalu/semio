import json,pathlib,random,subprocess,os
S=pathlib.Path('/private/tmp/claude-501/s/021920679700/scratchpad/todo/st')
review=dict(json.loads((S/'all.json').read_text())['analysis']['review'])
rng=random.Random(20261222)
out={}
for statute,count in sorted(review.items()):
    indices=sorted(rng.sample(range(count),min(20,count)))
    pages={}
    for i in indices:
        page=i//100+1
        if page not in pages:
            done=subprocess.run([os.path.expanduser('~/.local/bin/repo'),'analyze','--format','json',f'--statute={statute}',f'--page={page}'],capture_output=True,text=True,env={**os.environ,'SEMIO_LANGUAGE':'en'},cwd='/Users/ueli/Documents/semio',check=True)
            pages[page]=json.loads(done.stdout)['analysis']['statutes'][0]['places']
        if i%100<len(pages[page]): out.setdefault(statute,[]).append(pages[page][i%100])
    print(statute,count,len(out.get(statute,[])),flush=True)
(S/'sample.json').write_text(json.dumps(out,ensure_ascii=False,indent=1))
