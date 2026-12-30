from calendar import monthrange
from datetime import datetime
from pathlib import Path
import subprocess
from openpyxl.utils.datetime import to_excel, WINDOWS_EPOCH, MAC_EPOCH
base=Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🗣️vocabulary/📅️iso-date');ticket=Path(__file__).parent
source=(base/'🦀️.rs').read_text().split('\n#[cfg(test)]')[0];checks=[]
for year in [1,4,100,400,1582,1899,1900,1904,2000,2100,9999]:
 for month in range(1,13):
  for day in [1,monthrange(year,month)[1]]:
   value=datetime(year,month,day);text=value.strftime('%Y-%m-%d') if year>=1000 else f'{year:04}-{month:02}-{day:02}'
   a,b=to_excel(value,WINDOWS_EPOCH),to_excel(value,MAC_EPOCH)
   checks.append(f'{{let v=parse_xlsx_iso_date("{text}").unwrap();assert_eq!(v.serial(XlsxIsoEpoch::Calendar1900),{a!r}f64);assert_eq!(v.serial(XlsxIsoEpoch::Calendar1904),{b!r}f64);}}')
text=source+'\n#[test]fn calendar_oracle(){'+''.join(checks)+'}';out=ticket/'🗑️generated/iso-date-calendar-openpyxl';r=subprocess.run(['rustc','--crate-name','iso_date_calendar','--edition','2021','--test','-','-o',str(out)],input=text,text=True,capture_output=True)
if r.returncode:print(r.stderr);raise SystemExit(r.returncode)
r=subprocess.run([str(out)],text=True,capture_output=True);print(r.stdout);print(r.stderr);r.check_returncode();print(f'{len(checks)} Gregorian boundary cases matched openpyxl in both epochs')
