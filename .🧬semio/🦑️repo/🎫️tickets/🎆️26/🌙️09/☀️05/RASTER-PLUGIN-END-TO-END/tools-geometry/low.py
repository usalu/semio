import pathlib,difflib,sys,json,re,math,hashlib
B='🧰️framework/🔨️modules/🎭️actor/🎟️retained-turn/'
done={}
def edit(rel,pairs):
    f=pathlib.Path(B+rel); old=f.read_text(encoding='utf-8'); new=old
    for a,b in pairs:
        assert new.count(a)>=1,(rel,a); new=new.replace(a,b)
    done[B+rel]=(old,new)
edit('🔁️succession/📋️policy.json',[('"lowWaterDivisor": 4,','"lowWaterNumerator": 7,\n  "lowWaterDenominator": 8,')])
edit('🔁️succession/🧬️schema/🔣️.json',[('        "lowWaterDivisor",\n','        "lowWaterNumerator",\n        "lowWaterDenominator",\n'),
 ('        "lowWaterDivisor": {\n          "type": "integer",\n          "minimum": 1,\n          "maximum": 9007199254740991\n        },\n',
  ''.join('        "%s": {\n          "type": "integer",\n          "minimum": 1,\n          "maximum": 9007199254740991\n        },\n'%n for n in ('lowWaterNumerator','lowWaterDenominator')))])
edit('🟦️.ts',[('#below(divisor:number):readonly [OriginalStockAxis,number,number]|undefined{for(const [axis] of currencies){const floor=Math.ceil(this.#tenure.grant[axis]/divisor);','#below(numerator:number,denominator:number):readonly [OriginalStockAxis,number,number]|undefined{for(const [axis] of currencies){const floor=Math.ceil(this.#tenure.grant[axis]*numerator/denominator);'),
 ('const floor=Math.ceil(this.#tenure.fuel/divisor);return this.#fuel<floor?','const floor=Math.ceil(this.#tenure.fuel*numerator/denominator);return this.#fuel<floor?'),
 ('this.#below(ORIGINAL_STOCK_LOW_WATER)','this.#below(ORIGINAL_STOCK_LOW_WATER_NUMERATOR,ORIGINAL_STOCK_LOW_WATER_DENOMINATOR)'),
 ('this.#below(ORIGINAL_STOCK_FLOOR)','this.#below(1,ORIGINAL_STOCK_FLOOR)'),
 ('const ORIGINAL_STOCK_LOW_WATER:number=stockPolicy.lowWaterDivisor;','const ORIGINAL_STOCK_LOW_WATER_NUMERATOR:number=stockPolicy.lowWaterNumerator;\nconst ORIGINAL_STOCK_LOW_WATER_DENOMINATOR:number=stockPolicy.lowWaterDenominator;'),
 ('const ORIGINAL_STOCK_LOW_WATER=${ORIGINAL_STOCK_LOW_WATER};','const ORIGINAL_STOCK_LOW_WATER_NUMERATOR=${ORIGINAL_STOCK_LOW_WATER_NUMERATOR};const ORIGINAL_STOCK_LOW_WATER_DENOMINATOR=${ORIGINAL_STOCK_LOW_WATER_DENOMINATOR};')])
edit('🔁️succession/🧪️tests/🟦️.ts',[('SELECT ?1 < (?2 + ?3 - 1) / ?3 AS low, ?1 < (?2 + ?4 - 1) / ?4 AS gone','SELECT ?1 < (?2 * ?3 + ?4 - 1) / ?4 AS low, ?1 < (?2 + ?5 - 1) / ?5 AS gone'),('policy.lowWaterDivisor, policy.floorDivisor)','policy.lowWaterNumerator, policy.lowWaterDenominator, policy.floorDivisor)')])
F='🔁️succession/🧪️tests/🧫️fixtures/🔣️.json'
old=pathlib.Path(B+F).read_text(encoding='utf-8'); new=old
rows=json.loads(old)['thresholds']
rows+= [{"granted":20,"remaining":18,"lowWater":False,"exhausted":False},{"granted":20,"remaining":17,"lowWater":True,"exhausted":False},{"granted":2147483648,"remaining":1879048192,"lowWater":False,"exhausted":False},{"granted":2147483648,"remaining":1879048191,"lowWater":True,"exhausted":False}]
for r in rows: r["lowWater"]=r["remaining"]<-(-r["granted"]*7//8)
i=new.index('"thresholds"'); a=new.index('[',i); depth=0
for j in range(a,len(new)):
    depth+={'[':1,']':-1}.get(new[j],0)
    if depth==0: break
new=new[:a]+'[\n    '+',\n    '.join(json.dumps(r) for r in rows)+'\n  ]'+new[j+1:]
json.loads(new); done[B+F]=(old,new)
diff=''
for rel,(o,n) in done.items():
    pathlib.Path(rel).write_text(n,encoding='utf-8'); diff+=''.join(difflib.unified_diff(o.splitlines(True),n.splitlines(True),'a/'+rel,'b/'+rel))
(pathlib.Path(sys.argv[1])/'stock-renewal-early-on-l2n.patch').write_text(diff,encoding='utf-8'); print('ok')
