"""🧪 Exercise actual retained relationship Store preparation with shaped native owners."""
from pathlib import Path
fixture=Path(__file__).with_name('audit-xlsx-relationship-producer.py')
s=fixture.read_text()
marker="exec(compile(s,str(fixture),'exec'),{'__file__':str(fixture),'__name__':'__main__'})"
assert s.count(marker)==1
injection=Path(__file__).with_name('audit-xlsx-relationship-preparation-injection.py').read_text()
driver="marker='with tempfile.TemporaryDirectory(dir=T/'\nassert s.count(marker)==1\ns=s.replace(marker,"+repr(injection)+"+'\\n'+marker)\n"
s=s.replace(marker,driver+marker)
exec(compile(s,str(fixture),'exec'),{'__file__':str(fixture),'__name__':'__main__'})
print('actual retained relationship preparation: paid selection, decision, inverse and close cuts passed')
