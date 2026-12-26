s=open('live.ts',encoding='utf-8').read()
s=s.split("for (const [name, extra] of cases)")[0]+'''
for (const count of [1000, 10000]) {
  const stroke = new LiveStroke({ width: SIDE, height: SIDE, size: SIZE, opacity: 1, ...cases[0][1] }, new Uint8ClampedArray(SIDE * SIDE * 4));
  for (let index = 0; index < count; index++) stroke.extend(point(index));
  stroke.extend([150, 1350]);
  console.log(count, point(count - 1), JSON.stringify(stroke.takeChanged()));
  for (let index = 1; index <= 101; index++) { stroke.extend([150 + index * 8, 1350]); const c = stroke.takeChanged(); if (index % 20 === 1) console.log(index, JSON.stringify(c)); }
}
'''
open('dbg.ts','w',encoding='utf-8').write(s)
