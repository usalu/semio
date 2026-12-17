import pathlib, subprocess, openpyxl
p=pathlib.Path(__file__).parent/'🗑️generated'/'countif-probe'; (p/'in').mkdir(parents=True,exist_ok=True); (p/'out').mkdir(exist_ok=True)
w=openpyxl.Workbook(); s=w.active
for c,v in {'A1':0,'A2':1,'A3':'1','A4':'Alpha','A5':'ALPHA','A6':True,'A7':'','A9':'=1/0','A10':'=""','A11':'a*','A12':'alphaBeta','A13':-2}.items(): s[c]=v
expr=['0','"0"','"=0"','"<>0"','""','"="','"<>"','"*"','"?"','"a*"','"a~*"','"~?"','"<>a*"','"1"','1','TRUE','"TRUE"','"#DIV/0!"','">0"','"<2"','"<>1"','"a"','"<alpha"','"="&1','B99']
for i,c in enumerate(expr,1): s.cell(i,3,'=COUNTIF(A1:A13,'+c+')')
w.save(p/'in'/'input.xlsx'); subprocess.run(['soffice','-env:UserInstallation='+ (p/'profile').resolve().as_uri(),'--headless','--convert-to','xlsx','--outdir',str(p/'out'),str(p/'in'/'input.xlsx')],check=True,stdout=subprocess.DEVNULL)
r=openpyxl.load_workbook(p/'out'/'input.xlsx',data_only=True).active
for i,c in enumerate(expr,1): print(c,repr(r.cell(i,3).value))
import formulas
model = formulas.ExcelModel().loads(str(p/'in'/'input.xlsx')).finish()
results = model.calculate()
for i,c in enumerate(expr,1):
    value = next(value.value.item() for key,value in results.items() if key.endswith(f'!C{i}'))
    print('formulas',c,repr(value))
