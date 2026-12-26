import pathlib,difflib,sys,json
B='🧰️framework/🔨️modules/🎭️actor/🎟️retained-turn/🔁️succession/🧪️tests/'
diff=''
def put(rel,new):
    global diff
    f=pathlib.Path(B+rel); old=f.read_text(encoding='utf-8'); assert new!=old
    f.write_text(new,encoding='utf-8'); diff+=''.join(difflib.unified_diff(old.splitlines(True),new.splitlines(True),'a/'+B+rel,'b/'+B+rel))
F='🧫️fixtures/🔣️.json'; s=pathlib.Path(B+F).read_text(encoding='utf-8'); assert s.count('"stocks": 6')==1
put(F,s.replace('"stocks": 6','"stocks": 30'))
C='🐘️cumulative/🟦️.ts'; s=pathlib.Path(B+C).read_text(encoding='utf-8')
put(C,s+'''
test("twenty jobs of 700 MB each in a row survive, the stock renewed only between jobs", () => {
  const stock = new KernelOriginalBootstrapStock(originalBootstrapStockFromWire(shipped)), admission = stock.admit();
  let now = 0n;
  const source = new OriginalOperationSource(admission, () => now++);
  for (let job = 0; job < 20; job += 1) {
    const successor = source.lowWater ? stock.succeed(admission) : undefined;
    for (let index = successor ? -1 : 0; index < 700 * 1024 * 1024 / PAGE; index += 1) {
      source.requireStock();
      const issued = source.issue(), bytes = index < 0 ? 0 : PAGE, next = index < 0 ? successor : undefined;
      const receipt = { input: issued.input, spent: { copiedItems: 1, copiedBytes: bytes, retainedCapacityBytes: bytes, releasedBytes: bytes }, workUnitsSpent: 1, ...(next ? { successor: next.operation } : {}) };
      if (next) source.succeed(receipt, next); else source.receive(receipt);
      stock.receive(admission, receipt);
    }
  }
  expect(() => source.requireStock()).not.toThrow();
});
''')
p=pathlib.Path(sys.argv[1])/'stock-renewal-early-on-l2n.patch'; p.write_text(p.read_text(encoding='utf-8')+diff,encoding='utf-8'); print('ok')
