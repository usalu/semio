import json,sqlite3
from pathlib import Path
p=Path(__file__).parent;cases=json.loads((p/'hub-package-pass-cases.json').read_text(encoding='utf-8'));terminal=json.loads((p/'hub-original-cancel-terminal-cases.json').read_text(encoding='utf-8'));db=sqlite3.connect(':memory:')
for case in cases:
 cursor=passes=0;page=None
 for action in case['actions']:
  if action['op']=='pull':
   ok=db.execute('SELECT :passes<2 AND :offset=:cursor AND :length>0 AND :length<=16384 AND :offset+:length<=:total',{'passes':passes,'offset':action['offset'],'cursor':cursor,'length':action['length'],'total':case['length']}).fetchone()[0]
   assert bool(ok)==action['ok'],case['name']
   if ok:
    end=action['offset']+action['length'];passes+=int(end==case['length']);cursor=0 if end==case['length'] else end;page=(action['pass'],action['offset'],action['length'])
  elif action['op']=='ready':
   ready=page is not None and (page[0]==action['pass'] and page[1]<=action['offset']<page[1]+page[2] or page[1]==0 and page[2]==case['length'] and action['offset']<case['length'])
   assert ready==action['expected'],case['name']
  elif action['op']=='finished':assert (passes==2)==action['expected'],case['name']
for row in terminal:
 result=db.execute("SELECT CASE WHEN :outcome='close-failure' THEN 'unavailable' WHEN :outcome='stale' THEN 'stale' WHEN :outcome='corrupt' THEN 'corrupt' WHEN :cancelled THEN 'closed' WHEN :outcome='missing' THEN 'missing' WHEN :outcome='cancelled' THEN 'canceled' ELSE 'closed' END",row).fetchone()[0];assert result==row['expected'],row
print('SQLite cursor/terminal oracle:',len(cases),'sequences and',len(terminal),'terminal cases passed')
