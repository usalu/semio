"""✋️ The held files of m08 that the landing tool refuses without a word from the main session (contract, repo Rust or Cargo, protected): live's text of now as one stage of its own, base = the text m08 would send. To be landed by hand by the main session, only after m08 has sent it. Usage: guarded-stage.py"""
import hashlib,json,os,re,shutil,sys,time
s=open('m08-answer.py').read();i=s.index('contract=set(');j=s.index('L={};good={}');T0='/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/';exec(s[i:j]);U=os.path.expanduser('~/.local/share/semio/unsealed-2026-12-29/');R='/Users/ueli/Documents/semio/';d=os.path.expanduser('~/.local/share/semio/m08-held-guarded-stage');shutil.rmtree(d,ignore_errors=True);b={}
for k in 'cx':
    for e in json.load(open(U+f'bring-m08/{k}.json')):
        w=guarded(e['path'])
        if e['live'] and w and os.path.isfile(R+e['path']):
            t=d+'/tree/'+e['path'];os.makedirs(os.path.dirname(t),exist_ok=True);shutil.copyfile(R+e['path'],t);b[e['path']]=e['sha256'];print(w,'|',e['written'],'|',e['reason'][:40],'|',e['path'][-110:])
json.dump({"version":1,"id":"m08-held-guarded-stage","lane":"agent","title":"Newer parts back, over old texts of g1-m08: files the tool guards","bases":b,"deletes":[]},open(d+'/stage.json','w'),ensure_ascii=False,indent=1);print(len(b),'files')
