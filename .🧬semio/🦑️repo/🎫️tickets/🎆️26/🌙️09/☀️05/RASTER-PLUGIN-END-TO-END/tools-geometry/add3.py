import os,re,difflib,collections
T='/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END'
F='✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📢️fault-notices/🦀️.rs'
os.chdir('/private/tmp/l2')
lines=open(F,encoding='utf-8').read().splitlines(True)
at=next(i for i,l in enumerate(lines) if l.strip().startswith('("raster.import.png",'))
rows=[('raster.import.json','This JSON file cannot be opened: it is damaged, or it is not an image document exported as JSON. Export the image as JSON again and choose that file.','Diese JSON-Datei kann nicht geöffnet werden: Sie ist beschädigt oder kein als JSON exportiertes Bilddokument. Das Bild erneut als JSON exportieren und diese Datei wählen.'),
      ('raster.import.json-too-many-layers','This JSON document brings more than 512 changes, too many to add in one step. Merge or delete layers in the source document, export it again and import that file.','Dieses JSON-Dokument bringt mehr als 512 Änderungen mit, zu viele für einen Schritt. Im Quelldokument Ebenen vereinen oder löschen, erneut exportieren und diese Datei importieren.'),
      ('raster.import.image-too-large','The images in this JSON document are too large: together they may take 62,914,560 bytes (60 MiB). Make the images or the canvas smaller in the source document, export it again and import that file.','Die Bilder in diesem JSON-Dokument sind zu groß: Zusammen dürfen sie 62.914.560 Bytes (60 MiB) belegen. Im Quelldokument die Bilder oder die Arbeitsfläche verkleinern, erneut exportieren und diese Datei importieren.')]
new=lines[:at+1]+[f'            ("{c}", LocalizedLabel::native("{e}", "{d}")),\n' for c,e,d in rows]+lines[at+1:]
open(F,'w',encoding='utf-8').write(''.join(new))
open(T+'/raster-json-import-notices-on-l2.patch','w',encoding='utf-8').write(''.join(difflib.unified_diff(lines,new,'a/'+F,'b/'+F)))
t=''.join(new)
r=re.findall(r'\(\s*"((?:\\.|[^"\\])*)",\s*LocalizedLabel::\w+\(\s*"((?:\\.|[^"\\])*)",\s*"((?:\\.|[^"\\])*)"',t)
def norm(i):
    n=0;o=''
    for c in i:
        if c in '.-': n+=1;o+='.' if n<=2 else c
        else:o+=c
    return o
def seg(s): return all(p and all(c.islower() or c.isdigit() for c in p) and (i>0 or p[0].islower()) for i,p in enumerate(s.split('-')))
ph=lambda x:sorted(re.findall(r'\{([^}]*)\}',x))
print('rows',len(r),'dup',[c for c,n in collections.Counter(x[0] for x in r).items() if n>1],'collide',[c for c,n in collections.Counter(norm(x[0]) for x in r).items() if n>1],
'blank',[x[0] for x in r if not x[1].strip() or not x[2].strip()],'drift',[x[0] for x in r if ph(x[1])!=ph(x[2])],'grammar',[x[0] for x in r if not(len(x[0].split('.'))>=3 and all(seg(s) for s in x[0].split('.')))])
