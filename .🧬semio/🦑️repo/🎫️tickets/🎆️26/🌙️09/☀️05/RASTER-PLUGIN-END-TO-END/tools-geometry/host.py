p='🟦️.tsx'
s=open(p,encoding='utf-8').read()
def edit(old,new):
    global s
    assert s.count(old)==1,(old,s.count(old))
    s=s.replace(old,new)
edit('import { PixelEditingOverlay } from "./✍️editing/🟦️.tsx";\n','''import { PixelEditingOverlay } from "./✍️editing/🟦️.tsx";
import { TransformOverlay } from "./✍️editing/🔄️transform/🟦️.tsx";
import { hidePreviewed, isTransformTool } from "./✍️editing/🔄️transform/🟦️.ts";
''')
edit('''  const paintWitness = useMemo(() => paint2dPaintWitnessDom(scene.documentSyncJson, scene.assetsJson), [scene.documentSyncJson, scene.assetsJson]);
''','''  const paintWitness = useMemo(() => paint2dPaintWitnessDom(scene.documentSyncJson, scene.assetsJson), [scene.documentSyncJson, scene.assetsJson]);
  const documentRef = useRef(scene.documentSyncJson);
  documentRef.current = scene.documentSyncJson;
  const hidePreview = useCallback((ids: readonly string[]) => {
    const session = sessionRef.current;
    if (!session) return;
    session.syncDocumentJson(hidePreviewed(documentRef.current, ids));
    documentSyncRef.current = documentRef.current;
    session.renderFrame();
  }, []);
''')
edit('''dispatch={dispatch} onWheel={onWheel} onCameraChange={(next,ended)=>{previewCamera(next);if(ended)dispatchCamera();}} />}
''','''dispatch={dispatch} onWheel={onWheel} onCameraChange={(next,ended)=>{previewCamera(next);if(ended)dispatchCamera();}} />}
      {!isNavigator && !isViewer && isTransformTool(scene.activeUtility) && <TransformOverlay tool={scene.activeUtility} documentJson={scene.documentSyncJson} assetsJson={scene.assetsJson} assetExtentsJson={paintWitness.assetsJson} selectionJson={scene.selectionJson} pixelSelectionJson={scene.pixelSelectionJson} paintTarget={scene.paintTarget} camera={cameraRef} container={containerRef} dispatch={dispatch} onWheel={onWheel} onPreviewHidden={hidePreview} />}
''')
open(p,'w',encoding='utf-8').write(s)
