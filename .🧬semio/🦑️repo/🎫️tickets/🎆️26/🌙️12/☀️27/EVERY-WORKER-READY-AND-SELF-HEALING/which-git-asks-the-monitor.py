"""🔎️ Shows in a throwaway repository which git questions ask the file monitor: the questions of the installed sync program against `git status`. Touches no other repository. Usage: which-git-asks-the-monitor.py"""
import os,subprocess,tempfile
d=tempfile.mkdtemp();r=d+'/r';log=d+'/asked';hook=d+'/hook.sh'
env={'PATH':os.environ['PATH'],'HOME':d,'GIT_CONFIG_GLOBAL':'/dev/null','GIT_CONFIG_NOSYSTEM':'1'}
git=lambda *a,i=None:subprocess.run(['git',*a],cwd=r,env=env,capture_output=True,text=True,timeout=20,input=i)
asked=lambda:open(log).read().count('x') if os.path.exists(log) else 0
os.mkdir(r);git('init','-q');open(r+'/a','w').write('a');git('add','a');print('commit',git('-c','user.name=x','-c','user.email=x@example.invalid','commit','-qm','a').returncode)
open(hook,'w').write(f'#!/bin/sh\nprintf x >> {log}\nprintf "t\\0/\\0"\n');os.chmod(hook,0o755);git('config','core.fsmonitor',hook)
for name,a,i in(('log, names of the whole history',['--no-optional-locks','-c','core.quotepath=false','log','--format=','--name-only','--no-renames','--no-color','-z','HEAD'],None),('log of one path',['--no-optional-locks','log','--format=%H','--raw','--no-abbrev','--no-renames','--no-color','HEAD','--','a'],None),('rev-parse',['--no-optional-locks','rev-parse','--verify','--quiet','HEAD'],None),('cat-file',['cat-file','--batch-check'],'HEAD:a\n'),('status (control)',['status'],None)):
    b=asked();o=git(*a,i=i);print(f'{name}: exit {o.returncode}, output {len(o.stdout)} bytes, asked the monitor {asked()-b} time(s)')
