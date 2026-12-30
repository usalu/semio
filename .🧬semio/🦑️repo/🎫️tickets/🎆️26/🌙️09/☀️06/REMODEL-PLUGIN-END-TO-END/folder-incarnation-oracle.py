import json,sqlite3
from pathlib import Path
fixture=json.loads(Path(__file__).with_name("folder-incarnation-traces.json").read_text());db=sqlite3.connect(":memory:")
query="""select case
 when :action='begin' and :phase='intake' and :challenge=:held and :seal=:seal_held then 'admitted'
 when :action='begin' and (:phase<>'empty' or :challenge<=:frontier or :challenge>=4611686018427387904 or :exhausted or :collision) then 'refused'
 when :action='begin' and not :funded then 'pending'
 when :action='begin' then 'admitted'
 when :lifetime<>:live or :challenge<>:held or :incarnation<>:serial then 'refused'
 when :action='page' and :phase='intake' then 'accepted'
 when :action='publish' and :phase='intake' then 'submitted'
 when :action='commit' and :phase='submitted' then 'committed'
 when :action='cancel' and :phase='intake' then 'closed'
 when :action='cancel' and :phase in ('submitted','cancelling') then 'pending'
 when :action='terminal-cancel' and :phase='cancelling' then 'closed'
 when :action='cancel' and :phase='closed' then 'closed'
 else 'refused' end"""
n=0
for case in fixture['cases']:
 phase='empty';frontier=0;serial=case.get('serial',0);held=0;seal=''
 for event in case['events']:
  action=event['action'];challenge=event['challenge'];incarnation=event.get('incarnation',0);live=fixture['lifetime'];lifetime=event.get('lifetime',live);funded=event.get('funded',True);collision=event.get('collision',False);in_seal=event.get('seal','')
  old=(phase,frontier,serial,held,seal)
  if action=='begin':
   if phase=='intake' and challenge==held and in_seal==seal: outcome='admitted'
   elif phase not in ('empty','closed') or challenge<=frontier or challenge>=1<<62 or serial==(1<<64)-1 or collision: outcome='refused'
   elif not funded: outcome='pending'
   else: phase='intake';frontier=challenge;held=challenge;seal=in_seal;serial+=1;outcome='admitted'
  elif lifetime!=live or challenge!=held or incarnation!=serial:outcome='refused'
  elif action=='page' and phase=='intake':outcome='accepted'
  elif action=='publish' and phase=='intake':phase='submitted';outcome='submitted'
  elif action=='commit' and phase=='submitted':phase='committed';outcome='committed'
  elif action=='cancel' and phase=='intake':phase='closed';outcome='closed'
  elif action=='cancel' and phase in ('submitted','cancelling'):phase='cancelling';outcome='pending'
  elif action=='terminal-cancel' and phase=='cancelling':phase='closed';outcome='closed'
  elif action=='cancel' and phase=='closed':outcome='closed'
  else:outcome='refused'
  oldphase,oldfrontier,oldserial,oldheld,oldseal=old
  sqlphase='empty' if oldphase=='closed' and action=='begin' else oldphase
  actual=db.execute(query,{'action':action,'phase':sqlphase,'challenge':challenge,'held':oldheld,'seal':in_seal,'seal_held':oldseal,'frontier':oldfrontier,'exhausted':int(oldserial==(1<<64)-1),'collision':int(collision),'funded':int(funded),'lifetime':lifetime,'live':live,'incarnation':incarnation,'serial':oldserial if oldserial<(1<<63) else -1}).fetchone()[0]
  assert actual==outcome==event['expect'],(case['name'],event,outcome,actual,old)
  n+=1
print(f"{len(fixture['cases'])} traces, {n} transitions match Python and SQLite")
