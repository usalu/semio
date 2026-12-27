// 🅰️ ANTLR4 mirror of the normative 📖️.grammar.semio (same production names,
// kebab-case -> camelCase). The grammar/slug identity below (`grammar` line + `DOCUMENT`
// lexer rule) is preserved verbatim from the prior identity fix; the .semio itself defines
// no `header`/`body`/`payload` envelope for this facet (`start document`), so DOCUMENT is
// kept for traceability but is not referenced by the transcribed rules below.
grammar Draw_drawing_snapshot;

DOCUMENT: 'schema' [ ]+ 'drawing.drawing.snapshot' ;

document: 'schema=' text SP 'id=' text optTitle NL layersBlock optAssets optArtboard ;
optTitle: (SP 'title=' text)? ;
optAssets: ('assets' '=' '{' NL assetEntry* '}' NL)? ;
optArtboard: ('artboard' '{' NL 'width=' number SP 'height=' number NL '}' NL)? ;
assetEntry: IDENT '=' 'mime=' text SP 'data=' text optAssetWidth optAssetHeight ;
optAssetWidth: (SP 'width=' number)? ;
optAssetHeight: (SP 'height=' number)? ;
layersBlock: 'layers' '{' layer* '}' ;
layer: shapeLayer | pathLayer | textLayer | imageLayer | groupLayer | booleanLayer | traceLayer ;
shapeLayer: 'shape' layerBase 'shape-kind=' text optRect optEllipse optCircle optLine optPolygon ;
pathLayer: 'path' layerBase 'segments' '{' pathSegment* '}' ;
textLayer: 'text' layerBase 'x=' number SP 'y=' number SP 'content=' text SP 'size=' number optTypography optTextPath ;
optTextPath: ('path' '{' 'layer-id=' text SP 'start-offset=' number SP 'side=' ('left' | 'right') '}')? ;
optTypography: ('typography' '{' (SP? 'align=' text)? (SP? 'box-width=' number)? (SP? 'line-height=' number)? (SP? 'letter-spacing=' number)? (SP? 'italic=' ('true' | 'false'))? (SP? 'weight=' number)? '}')? ;
imageLayer: 'image' layerBase 'image-key=' text SP 'width=' number SP 'height=' number optCrop ;
optCrop: ('crop' '{' SP? 'x=' number SP 'y=' number SP 'width=' number SP 'height=' number '}')? ;
groupLayer: 'group' layerBase 'children' '{' layer* '}' ;
booleanLayer: 'boolean' layerBase 'operation=' text SP 'children=' stringList ;
traceLayer: 'trace' layerBase 'source-key=' text traceParamsBlock ;
traceParamsBlock: 'params' '{' 'threshold=' number SP 'simplify-epsilon=' number '}' ;
layerBase: 'base' '{' 'id=' text SP 'name=' text SP 'visible=' bool SP 'locked=' bool SP 'opacity=' number SP 'blend-mode=' text transformBlock optAttributes '}' ;
transformBlock: 'transform' '{' 'x=' number SP 'y=' number SP 'scale-x=' number SP 'scale-y=' number SP 'shear=' number SP 'rotation=' number 'rad' '}' ;
optAttributes: ('attributes' '{' 'fill-rule=' fillRule fillBlock optStroke compositingBlock? '}')? ;
fillRule: 'evenodd' | 'nonzero' ;
fillBlock: 'fill' '{' fill? '}' ;
optStroke: ('stroke' '{' 'color=' number4 SP 'width=' number SP 'cap=' strokeCap SP 'join=' strokeJoin optDash optMiterLimit optDashOffset optAlign optStartArrow optEndArrow fill? '}')? ;
strokeCap: 'butt' | 'round' | 'square' ;
strokeJoin: 'miter' | 'round' | 'bevel' ;
optDash: (SP 'dash=' numberList)? ;
optMiterLimit: (SP 'miter-limit=' number)? ;
optDashOffset: (SP 'dash-offset=' number)? ;
optAlign: (SP 'align=' ('inside' | 'outside'))? ;
optStartArrow: (SP 'start-arrow=' strokeArrowhead)? ;
optEndArrow: (SP 'end-arrow=' strokeArrowhead)? ;
strokeArrowhead: 'arrow' | 'triangle' | 'circle' | 'square' | 'bar' ;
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
optRect: ('rect' '{' 'x=' number SP 'y=' number SP 'width=' number SP 'height=' number '}')? ;
optEllipse: ('ellipse' '{' 'cx=' number SP 'cy=' number SP 'rx=' number SP 'ry=' number '}')? ;
optCircle: ('circle' '{' 'cx=' number SP 'cy=' number SP 'r=' number '}')? ;
optLine: ('line' '{' 'x1=' number SP 'y1=' number SP 'x2=' number SP 'y2=' number '}')? ;
optPolygon: ('polygon' '{' 'points=' pointList '}')? ;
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
pointList: '[' point* ']' ;
numberList: '[' number* ']' ;
stringList: '[' text* ']' ;
text: bareText | quotedText ;
bareText: OCTET+ ;
quotedText: DQUOTE OCTET* DQUOTE ;
number: INT | FLOAT ;
bool: 'true' | 'false' ;

// 📐 Framework dialect-primitive terminals (not defined in the .semio itself — see
// the ticket report for this deviation, same treatment as the repo's cad-mutations pair).
IDENT: [A-Za-z_] [A-Za-z0-9_]* ;
INT: '-'? [0-9]+ ;
FLOAT: '-'? [0-9]+ '.' [0-9]+ ;
SP: ' ' ;
NL: '\r'? '\n' ;
OCTET: . ;
DQUOTE: '"' ;
