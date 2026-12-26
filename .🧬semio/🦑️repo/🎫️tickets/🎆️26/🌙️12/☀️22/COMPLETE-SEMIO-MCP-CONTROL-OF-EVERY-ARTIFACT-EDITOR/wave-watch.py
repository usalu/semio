#!/usr/bin/env python3
"""👀️ Follows carried requests that run on workers without the wave script and writes their results into wave.log: python3 wave-watch.py <pid>:<log folder>:<plugin,plugin…>…"""
import os, re, sys, time
G = os.path.dirname(os.path.abspath(__file__)) + '/🗑️generated/live-tree'
def say(*parts): print(time.strftime('%H:%M:%S'), *parts, sep='\t', file=open(f'{G}/wave.log', 'a', encoding='utf8'), flush=True)
jobs = {}
for a in sys.argv[1:]: pid, folder, plugins = a.split(':'); jobs[int(pid)] = [folder, plugins.split(','), 0, time.time()]
while jobs:
    for pid, (folder, plugins, lines, spoke) in list(jobs.items()):
        alive = True
        try: os.kill(pid, 0)
        except ProcessLookupError: alive = False
        with open(f'{folder}/output.log', encoding='utf8', errors='replace') as f: now = sum(not l.startswith('[') for l in f)
        if now != lines: jobs[pid][2:] = [now, time.time()]
        elif alive and time.time() - spoke > 600: say('stalled', 'no compiler output for 10 min', ' '.join(plugins)); jobs[pid][3] = time.time()
        if alive: continue
        del jobs[pid]; full = f'{folder}/cargo.log'; text = open(full if os.path.exists(full) else f'{folder}/output.log', encoding='utf8', errors='replace').read()
        built = set(re.findall(r'"name":"(semio_hub_\w+_component)"', text)); done = [p for p in plugins if f"semio_hub_{p.replace('-', '_')}_component" in built]; rest = [p for p in plugins if p not in done]
        if done: say('ok', 'component compiled', ' '.join(done))
        if rest: say('failed' if 'could not compile' in text else 'lost', ' '.join(sorted(set(re.findall(r'could not compile `([^`]+)`', text)))), ' '.join(rest))
    time.sleep(5)
