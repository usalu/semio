import os
T=os.path.expanduser('~/.cache/semio-wfc/tree2/✏️s/🔌️plugins/🀄️wfc/🗿️artifacts')
L='/Users/ueli/Documents/semio/✏️s/🔌️plugins/🀄️wfc/🗿️artifacts'
S='/🏅️standards/🔖️1/🪆️subsets/✳️any/'
def rep(root,f,old,new,count=1):
    p=root+'/'+f
    t=open(p,encoding='utf-8').read()
    assert t.count(old)==count,(f,old,t.count(old))
    open(p,'w',encoding='utf-8').write(t.replace(old,new))
rep(T,'🧱️grid3d'+S+'✏️editor/📌️panels/🔍️inspection/🦀️.rs','Anheftungen und Einschränkungen lösen','Anheftungen und Einschränkungen freigeben')
w='🧊️3d'+S
rep(T,w+'✏️editor/📌️panels/🔍️inspection/🦀️.rs','Kacheln und Einschränkungen lösen','Kacheln und Einschränkungen freigeben')
rep(L,'🖼️bitmap'+S+'✏️editor/📌️panels/🔍️inspection/🦀️.rs','Anheftungen und Einschränkungen lösen','Anheftungen und Einschränkungen freigeben')
rep(T,w+'✏️editor/🎭️modes/✏️edit/🪟️windows/🕸️graph/🦀️.rs','"Seed ändern"','"Startwert ändern"')
rep(T,w+'✏️editor/🎭️modes/✏️edit/🪟️windows/🕸️graph/🦀️.rs','LocalizedLabel::native("Seed", "Seed")','LocalizedLabel::native("Seed", "Startwert")')
rep(T,w+'✏️editor/🎭️modes/✏️edit/🛠️tools/📑️fill/🦀️.rs','Commit wird materialisiert','Ergebnis wird übernommen')
g=w+'✏️editor/🔗️graph-view-and-editor/🦀️.rs'
rep(T,g,'Gib eine ganze Zahl zwischen 0 und 9007199254740991 als Startwert ein.','Eine ganze Zahl zwischen 0 und 9007199254740991 als Startwert eingeben.')
rep(T,g,'Wählen Sie zuerst mindestens einen Slot aus.','Zuerst mindestens einen Slot auswählen.')
rep(T,g,'Öffnen Sie ein Fenster dieses Dokuments, um den Löser zu starten.','Zum Starten des Lösers ein Fenster dieses Dokuments öffnen.')
rep(T,g,'Diese Aktion kann gerade nicht ausgeführt werden. Versuchen Sie es erneut.','Diese Aktion kann gerade nicht ausgeführt werden. Erneut versuchen.')
for f in ['📚️examples/🗼️tower-stack/🟦️.ts','📚️examples/🗼️tower-stack/🦀️.rs','🧪️tests/🧩️mount-contract/🦀️.rs','🧪️tests/🧫️fixtures/🧩️mount-contract/🔣️.json']:
    rep(T,w+f,'Tower With A Cantilever','Tower with a Cantilever')
