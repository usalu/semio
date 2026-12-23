// 🅰️ ANTLR4 mirror of the normative 📖️.grammar.semio (same production names,
// kebab-case -> camelCase). The grammar/slug identity below (`grammar` line + `DOCUMENT`
// lexer rule) is preserved verbatim from the prior identity fix; the .semio itself defines
// no `header`/`body`/`payload` envelope for this facet (`start mutation`), so DOCUMENT is
// kept for traceability but is not referenced by the transcribed rules below.
grammar Draw_drawing_mutations;

DOCUMENT: 'schema' [ ]+ 'drawing.drawing.mutations' ;

mutation: setLayerVisible | setLayerLocked | setLayerOpacity | setLayerBlendMode | renameLayer | updateLayerTransform | replaceLayerFill | replaceLayerStroke | replaceLayerCompositing | replaceTextPath | setLayerBooleanOperation | updateLayerTraceParams | createLayer | duplicateLayer | deleteLayer | reorderLayer | setLayerFillRule ;
setLayerVisible: 'set-layer-visible' SP id SP bool ;
setLayerLocked: 'set-layer-locked' SP id SP bool ;
setLayerFillRule: 'set-layer-fill-rule' SP id SP fillRule ;
fillRule: 'evenodd' | 'nonzero' ;
setLayerOpacity: 'set-layer-opacity' SP id SP number ;
setLayerBlendMode: 'set-layer-blend-mode' SP id SP text ;
renameLayer: 'rename-layer' SP id SP text ;
updateLayerTransform: 'update-layer-transform' SP id SP transformBlock ;
replaceLayerFill: 'replace-layer-fill' SP id SP fillBlock ;
replaceLayerStroke: 'replace-layer-stroke' SP id SP strokeBlock? ;
replaceLayerCompositing: 'replace-layer-compositing' SP id SP compositingBlock? ;
replaceTextPath: 'replace-text-path' SP id SP textPathBlock? ;
textPathBlock: 'path' '{' 'layer-id=' id SP 'start-offset=' number SP 'side=' textPathSide '}' ;
textPathSide: 'left' | 'right' ;
setLayerBooleanOperation: 'set-layer-boolean-operation' SP id SP text ;
updateLayerTraceParams: 'update-layer-trace-params' SP id SP traceParamsBlock ;
createLayer: 'create-layer' SP optId SP optNumber SP layer ;
duplicateLayer: 'duplicate-layer' SP id ;
deleteLayer: 'delete-layer' SP id ;
reorderLayer: 'reorder-layer' SP id SP optId SP number ;
transformBlock: 'transform' '{' 'x=' number SP 'y=' number SP 'scale-x=' number SP 'scale-y=' number SP 'shear=' number SP 'rotation=' number 'rad' '}' ;
traceParamsBlock: 'params' '{' 'threshold=' number SP 'simplify-epsilon=' number '}' ;
strokeBlock: 'stroke' '{' 'color=' number4 SP 'width=' number SP 'cap=' strokeCap SP 'join=' strokeJoin optDash optMiterLimit optDashOffset optAlign optStartArrow optEndArrow fill? '}' ;
strokeCap: 'butt' | 'round' | 'square' ;
strokeJoin: 'miter' | 'round' | 'bevel' ;
optDash: (SP 'dash=' numberList)? ;
optMiterLimit: (SP 'miter-limit=' number)? ;
optDashOffset: (SP 'dash-offset=' number)? ;
optAlign: (SP 'align=' ('inside' | 'outside'))? ;
optStartArrow: (SP 'start-arrow=' strokeArrowhead)? ;
optEndArrow: (SP 'end-arrow=' strokeArrowhead)? ;
strokeArrowhead: 'arrow' | 'triangle' | 'circle' | 'square' | 'bar' ;
fillBlock: 'fill' '{' fill? '}' ;
fill: solidFill | linearGradientFill | radialGradientFill | conicGradientFill | patternFill ;
conicGradientFill: 'conicGradient' '{' 'cx=' number SP 'cy=' number SP 'angle=' number SP 'stops' stopsTable '}' ;
patternFill: 'pattern' '{' 'asset=' text SP 'width=' number SP 'height=' number SP 'transform=' number6 '}' ;
compositingBlock: 'compositing' '{' maskBlock? (SP 'blur=' number)? shadowBlock? '}' ;
maskBlock: 'mask' '{' 'mode=' maskMode (SP 'source=' text)? '}' ;
maskMode: 'clip' | 'alpha' | 'luminance' ;
shadowBlock: 'shadow' '{' 'dx=' number SP 'dy=' number SP 'blur=' number SP 'color=' number4 '}' ;
solidFill: 'solid' '{' 'color=' number4 '}' ;
linearGradientFill: 'linearGradient' '{' 'x1=' number SP 'y1=' number SP 'x2=' number SP 'y2=' number SP 'stops' stopsTable '}' ;
radialGradientFill: 'radialGradient' '{' 'cx=' number SP 'cy=' number SP 'r=' number SP 'stops' stopsTable '}' ;
stopsTable: '[' 'offset:NUM' SP 'color:NUM4' ']' '{' stopRow* '}' ;
stopRow: number SP number4 ;
layer: shapeLayer | pathLayer | textLayer | imageLayer | groupLayer | booleanLayer | traceLayer ;
shapeLayer: 'shape' layerBase 'shape-kind=' text ;
pathLayer: 'path' layerBase 'segments' '{' pathSegment* '}' ;
textLayer: 'text' layerBase 'x=' number SP 'y=' number SP 'content=' text SP 'size=' number ;
imageLayer: 'image' layerBase 'image-key=' text SP 'width=' number SP 'height=' number optCrop ;
optCrop: ('crop' '{' SP? 'x=' number SP 'y=' number SP 'width=' number SP 'height=' number '}')? ;
groupLayer: 'group' layerBase 'children' '{' layer* '}' ;
booleanLayer: 'boolean' layerBase 'operation=' text SP 'children=' stringList ;
traceLayer: 'trace' layerBase 'source-key=' text traceParamsBlock ;
layerBase: 'base' '{' 'id=' text SP 'name=' text SP 'visible=' bool SP 'locked=' bool SP 'opacity=' number SP 'blend-mode=' text transformBlock '}' ;
pathSegment: moveSegment | lineSegment | quadSegment | cubicSegment | arcSegment | closeSegment ;
moveSegment: 'M' SP point ;
lineSegment: 'L' SP point ;
quadSegment: 'Q' SP point SP point ;
cubicSegment: 'C' SP point SP point SP point ;
arcSegment: 'A' SP number SP number SP number SP bool SP bool SP point ;
closeSegment: 'Z' ;
point: number ',' number ;
number4: number ',' number ',' number ',' number ;
number6: number ',' number ',' number ',' number ',' number ',' number ;
numberList: '[' number* ']' ;
stringList: '[' text* ']' ;
id: text ;
optId: '_' | id ;
optNumber: '_' | number ;
text: bareText | quotedText ;
bareText: OCTET+ ;
quotedText: DQUOTE OCTET* DQUOTE ;
number: INT | FLOAT ;
bool: 'true' | 'false' ;

// 📐 Framework dialect-primitive terminals (not defined in the .semio itself — see
// the ticket report for this deviation, same treatment as the repo's cad-mutations pair).
INT: '-'? [0-9]+ ;
FLOAT: '-'? [0-9]+ '.' [0-9]+ ;
SP: ' ' ;
OCTET: . ;
DQUOTE: '"' ;
