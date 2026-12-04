"""🔎 Differential cold translation corpus against OpenPyXL."""
from pathlib import Path
import runpy,subprocess,shutil,tempfile
from openpyxl.formula.translate import Translator
T=Path(__file__).parent
p=runpy.run_path(str(T/"audit-xlsx-axis-format.py"))
cases=["SUM(D5:F9)","SUM($D5:F$9)","SUM(D:F)","SUM($D:F)","SUM(3:9)","SUM($3:9)","D5 F9","D5,F9","SUM(D5,F9)","D5 Sheet1!F9","Sheet1!D5:F9","Sheet1!D5:Sheet2!F9","Sheet1:Sheet2!D5", "'It''s Data'!D5", "'It''s Data'!D5:F9", "'S 1':'S 2'!D5", "'[book.xlsx]S 1'!D5", "[book.xlsx]Sheet1!D5", "[book.xlsx]Sheet1:Sheet2!D5", "1.5E3+D5","5E-2+D5","D5+1E+3","D5+3.1e-2","LOG10(D5)","FOO1+D5","A1_foo+D5","A1.name+D5","A1[Value]+D5","R1C1+D5","A1B2+D5","$D5+F$9","Table1[[#Data],[A1]]+D5"]
qualifiers=["", "S1!", "Sheet1!", "'O''Brien'!", "'Q 2'!", "[Book.xlsx]Sheet1!", "'[Book.xlsx]S 1'!"]
references=["D5","$D5","D$5","$D$5","D5:F9","$D5:F$9","D:F","$D:F","3:9","$3:9"]
cases += [q+ref for q in qualifiers for ref in references]
cases += [a+"D5:"+b+"F9" for a in qualifiers for b in qualifiers]
cases += [a+":"+b+"!D5" for a in ["S1","Q1","'Q 1'","Sheet1"] for b in ["S2","Q2","'Q 2'","Sheet2"]]
cases += ["SUM("+x+")" for x in ["D5 F9","D5,F9","D:F","$3:9","Sheet1!D5:F9","1.0:2","5E-2","D5+1E+3"]]
cases += [a+":"+b for a in ["D5","$D5"] for b in ["[Book.xlsx]Sheet1!F9","'[Book.xlsx]S 1'!F9","[Book.xlsx]Sheet1!F:H","[Book.xlsx]Sheet1!4:9"]]
cases += ["#N/A+D5", "#REF!+D5", "#DIV/0!+D5", "D5#", "D5%", "D5^F9", "SUM(D5:F9 F10:G12)", "A1!D5", "R1C1!D5", "_xlfn.SINGLE(D5)", "Sheet1!D5:Sheet2!F9", "D5:Sheet2!F9", "D5:D5 Sheet2!F9", "1E10+D5", "1000+D5", "D5+'hello'!F9", '"D5"&D5']
main=r"""fn main(){use std::io::{self,BufRead};for line in io::stdin().lock().lines(){println!("{}",translate_formula(&line.unwrap(),1,1))}}"""
with tempfile.TemporaryDirectory(prefix="translation-corpus-",dir=T/"🗑️generated") as d:
 d=Path(d);src=d/"law.rs";exe=d/"law";src.write_text(p["helpers"]+p["cold"]+main);subprocess.run([shutil.which("rustc"),"--edition=2021","-Awarnings",str(src),"-o",str(exe)],check=True,timeout=60)
 result=subprocess.run([str(exe)],input="\n".join(cases)+"\n",text=True,capture_output=True,check=True,timeout=30).stdout.splitlines()
 mismatches=[];errors=[]
 for formula,actual in zip(cases,result):
  try: expected=Translator("="+formula,origin="D2").translate_formula("E3")[1:]
  except Exception as e: errors.append((formula,type(e).__name__));continue
  if actual!=expected: mismatches.append((formula,actual,expected))
 assert not mismatches, mismatches
 assert not errors, errors
 print("cold/OpenPyXL corpus passed",len(cases),"cases")
