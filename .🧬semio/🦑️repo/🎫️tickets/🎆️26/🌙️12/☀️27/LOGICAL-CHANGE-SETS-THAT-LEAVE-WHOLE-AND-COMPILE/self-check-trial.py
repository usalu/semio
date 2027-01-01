#!/usr/bin/env python3
"""🩺️ Does the program pass its own self-check in an empty folder outside any checkout, inside the fence? TRIAL=self-check-trial.py zsh base-trial.sh <program> <new scratch folder> --expect=today"""
import os,shutil,subprocess,sys,time
T=os.path.dirname(os.path.abspath(__file__));src=open(T+'/base-trial.py',encoding='utf8').read();exec(src[:src.index("if not preflight()")])
if not preflight():sys.exit(3)
R=S+'/room';os.makedirs(R);os.makedirs(S+'/tmp');shutil.copy(binary,R+'/repo');os.chmod(R+'/repo',0o755);env={k:v for k,v in os.environ.items() if not k.startswith('SEMIO')};env.update(HOME=S+'/home',TMPDIR=S+'/tmp/',SEMIO_LANGUAGE='en');os.makedirs(S+'/home');t=time.time()
r=subprocess.run(['./repo','replica','self-check'],cwd=R,env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,timeout=900);print('exit',r.returncode,f'{time.time()-t:.0f} s');print(r.stdout.decode('utf8','replace')[-900:])
