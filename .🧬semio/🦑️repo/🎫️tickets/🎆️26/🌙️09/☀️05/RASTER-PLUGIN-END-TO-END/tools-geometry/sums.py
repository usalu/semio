import re,sys
for d in ['🧵️job/🛬️receiving/🪙️budget','🧵️job/🛬️receiving/🎟️native-turn','🧵️job/⏱️context/🛫️encoding','🎭️actor/🎟️retained-turn/📦️batch','🎭️actor/🎟️retained-turn','🎭️actor/🎟️retained-turn/🎟️context','🧵️job/🏃️headless/🎟️caller']:
    s=open(d+'/🦀️.rs',encoding='utf-8').read();print('==',d)
    for m in list(re.finditer(r'pub[^\n]{0,12}struct \w+|(submitted|fresh_spent|\bspent)( ?=[^=]|:|\.checked_add)',s))[:8]:
        print('  ',s.count('\n',0,m.start())+1,s[max(0,m.start()-70):m.end()+90].replace('\n',' '))
