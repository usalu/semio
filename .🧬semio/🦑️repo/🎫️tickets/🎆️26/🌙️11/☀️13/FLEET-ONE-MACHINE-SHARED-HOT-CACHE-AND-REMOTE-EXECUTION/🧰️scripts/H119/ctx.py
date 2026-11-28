#!/usr/bin/env python3
"""ctx.py <jsonl> <path-fragment> [lines]: print each unobserved test of the matching files with its source."""
import json,sys
rows=[json.loads(l) for l in open(sys.argv[1])]; n=int(sys.argv[3]) if len(sys.argv)>3 else 12
for r in rows:
    if r['unobserved'] and sys.argv[2] in r['file']:
        src=open(r['file']).read().split("\n"); print("###",r['file'])
        for name in r['unobserved'][:2]:
            short=name.split(" > ")[-1]
            for i,l in enumerate(src):
                if short[:50] in l:
                    print("\n".join(x[:240] for x in src[i:i+n])); print("--"); break
