p='🟦️.tsx'
s=open(p,encoding='utf-8').read()
def edit(old,new):
    global s
    assert s.count(old)==1,(old,s.count(old))
    s=s.replace(old,new)
edit('import { TransformOverlay } from "./✍️editing/🔄️transform/🟦️.tsx";','import { TransformOverlay, useTransformPreview } from "./✍️editing/🔄️transform/🟦️.tsx";')
edit('import { hidePreviewed, isTransformTool } from','import { isTransformTool } from')
a=s.index('  const documentRef = useRef(scene.documentSyncJson);\n'); b=s.index('  const dispatch = useCallback(',a)
assert 'hidePreview' in s[a:b] and s[a:b].count('const ')==3, s[a:b]
s=s[:a]+'  const showPreview = useTransformPreview(sessionRef, scene.documentSyncJson, documentSyncRef);\n\n'+s[b:]
edit('onPreviewHidden={hidePreview}','onPreview={showPreview}')
open(p,'w',encoding='utf-8').write(s)
