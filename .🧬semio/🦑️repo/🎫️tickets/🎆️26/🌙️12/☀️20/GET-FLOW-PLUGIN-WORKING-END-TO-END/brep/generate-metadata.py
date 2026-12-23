"""Writes the Brep extension's translations and catalogue from the tables below and checks them against the operator inventory.

Run from the repository root: python3 -I <this file>
"""

import json
import pathlib
import sys

ROOT = pathlib.Path("✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep")

OPERATORS = """
brep.bool.compoundCut|Cut Many|Mehrfach abziehen|Subtracts every tool solid from the target.|Zieht alle Werkzeugkörper vom Ziel ab.|✂️|CutN|target,tools|solid
brep.bool.cut|Cut|Abziehen|Subtracts the second solid from the first.|Zieht den zweiten Körper vom ersten ab.|➖️|Cut|a,b|solid
brep.bool.fuse|Fuse|Vereinigen|Unites two solids into one.|Vereinigt zwei Körper zu einem.|➕️|Fuse|a,b|solid
brep.bool.intersect|Intersect|Schneiden|Keeps the volume shared by two solids.|Behält das gemeinsame Volumen zweier Körper.|✴️|Isct|a,b|solid
brep.bool.unionAll|Union All|Alle vereinigen|Unites all solids of a list.|Vereinigt alle Körper einer Liste.|🤝️|UniA|solids|solid
brep.brep|Brep|Brep|Takes geometry apart into vertices, edges, faces and shells.|Zerlegt Geometrie in Ecken, Kanten, Flächen und Schalen.|🧊️|Brep|brep,edgeLabels,faceLabels,sourceHandle|brepOut,vertex,edge,face,shell,selectedEdges,selectedFaces,sourceIndex,errors
brep.curve.approximate|Approximate Curve|Ausgleichskurve|Fits a smooth curve close to the points.|Legt eine glatte Kurve nahe an die Punkte.|〰️|Aprx|points,degree,controlPoints|curve
brep.curve.arc|Arc|Bogen|A circular arc between two angles.|Ein Kreisbogen zwischen zwei Winkeln.|🌈️|Arc|center,normal,radius,startAngle,endAngle|curve
brep.curve.circle|Circle|Kreis|A circle from center, normal and radius.|Ein Kreis aus Mittelpunkt, Normale und Radius.|⭕️|Circ|center,normal,radius|curve
brep.curve.divide|Divide Curve|Kurve teilen|Points and tangents at equal distances along a curve.|Punkte und Tangenten in gleichen Abständen entlang einer Kurve.|➗️|Div|curve,count|points,tangents,parameters
brep.curve.ellipse|Ellipse|Ellipse|An ellipse from center, normal and both radii.|Eine Ellipse aus Mittelpunkt, Normale und beiden Radien.|🥚️|Elli|center,normal,semiMajor,semiMinor|curve
brep.curve.frames|Curve Frames|Kurvenrahmen|Planes across a curve at equal distances.|Ebenen quer zu einer Kurve in gleichen Abständen.|🚂️|Frms|curve,count|planes
brep.curve.helix|Helix|Schraubenlinie|A helix around an axis.|Eine Schraubenlinie um eine Achse.|🧬️|Helx|origin,axis,radius,pitch,turns|curve
brep.curve.interpolate|Interpolate Curve|Interpolationskurve|A smooth curve through the points.|Eine glatte Kurve durch die Punkte.|🪢️|Intp|points,degree|curve
brep.curve.join|Join Curves|Kurven verbinden|One wire from curves that meet end to end.|Ein Linienzug aus Kurven, die aneinander anschließen.|🔗️|Join|curves|wire
brep.curve.line|Line|Strecke|A straight line between two points.|Eine gerade Strecke zwischen zwei Punkten.|📏️|Line|start,end|curve
brep.curve.offset|Offset Curve|Kurve versetzen|A parallel curve at a distance in the curve plane.|Eine Parallelkurve im Abstand in der Kurvenebene.|↔️|OffC|curve,distance,normal|result
brep.curve.polygon|Polygon|Vieleck|A regular polygon.|Ein regelmäßiges Vieleck.|🛑️|Ngon|radius,sides|wire
brep.curve.polyline|Polyline|Polylinie|Straight segments through the points.|Gerade Abschnitte durch die Punkte.|📈️|PLin|points|wire
brep.curve.project|Project Curve|Kurve projizieren|Drops a curve onto a surface along its normals.|Lotet eine Kurve entlang der Normalen auf eine Fläche.|🔦️|Proj|curve,surface|result
brep.curve.rectangle|Rectangle|Rechteck|A rectangle outline.|Der Umriss eines Rechtecks.|🖼️|Rect|width,height|wire
brep.curve.trim|Trim Curve|Kurve kürzen|The part between two fractions of the curve length.|Der Teil zwischen zwei Anteilen der Kurvenlänge.|🪓️|Trim|curve,start,end|result
brep.edge|Edge|Kante|Carries one edge.|Trägt eine Kante.|📐️|Edge|edge,handle|edgeOut,handleOut,errors
brep.eval.curveClosestParameter|Closest on Curve|Nächster Kurvenpunkt|The point of a curve nearest to a point.|Der Kurvenpunkt, der einem Punkt am nächsten liegt.|🎯️|ClsC|curve,point|parameter,pointOut,distance
brep.eval.curveCurvature|Curve Curvature|Kurvenkrümmung|The curvature of a curve at a parameter.|Die Krümmung einer Kurve an einem Parameter.|➰️|Curv|curve,parameter|curvature
brep.eval.curveDomain|Curve Domain|Kurvenbereich|The parameter range of a curve.|Der Parameterbereich einer Kurve.|📶️|Dom|curve|span
brep.eval.curvePoint|Point on Curve|Punkt auf Kurve|The point of a curve at a parameter.|Der Kurvenpunkt an einem Parameter.|📍️|CPnt|curve,parameter|point
brep.eval.curveTangent|Curve Tangent|Kurventangente|The tangent of a curve at a parameter.|Die Tangente einer Kurve an einem Parameter.|↗️|CTan|curve,parameter|tangent
brep.eval.surfNormal|Surface Normal|Flächennormale|The normal of a surface at u and v.|Die Normale einer Fläche bei u und v.|⬆️|SNrm|surface,u,v|normal
brep.eval.surfPoint|Point on Surface|Punkt auf Fläche|The point of a surface at u and v.|Der Flächenpunkt bei u und v.|📌️|SPnt|surface,u,v|point
brep.eval.surfaceClosestUv|Closest on Surface|Nächster Flächenpunkt|The point of a surface nearest to a point.|Der Flächenpunkt, der einem Punkt am nächsten liegt.|🧲️|ClsS|surface,point|u,v,pointOut,distance
brep.face|Face|Fläche|Carries one face.|Trägt eine Fläche.|⬜️|Face|face,handle|faceOut,handleOut,errors
brep.geometry|Geometry|Geometrie|Carries one geometry of any kind.|Trägt eine Geometrie beliebiger Art.|🔷️|Geo|geometry,handle,kind|geometryOut,handleOut,kindOut,errors
brep.intersect.contours|Contours|Höhenlinien|Cuts a solid at several heights into closed curves.|Schneidet einen Körper auf mehreren Höhen in Ringkurven.|🗻️|Cont|solid,heights,direction|curves,levels,cutHeights,areas
brep.intersect.curveCurve|Curve Intersection|Kurvenschnitt|Where two curves meet.|Wo sich zwei Kurven treffen.|❌️|CxC|a,b,tolerance|wire
brep.intersect.curveSurface|Curve Surface Cut|Kurve-Fläche-Schnitt|Where a curve pierces a surface.|Wo eine Kurve eine Fläche durchstößt.|🪡️|CxS|curve,surface,tolerance|wire
brep.intersect.section|Section Faces|Schnittflächen|The faces in which a plane cuts a solid.|Die Flächen, in denen eine Ebene einen Körper schneidet.|🔪️|Sect|solid,planeOrigin,planeNormal|faces
brep.intersect.sectionCurves|Section Curves|Schnittkurven|The closed curves in which a plane cuts a solid.|Die Ringkurven, in denen eine Ebene einen Körper schneidet.|🍰️|SecC|solid,plane|curves,area
brep.intersect.split|Split|Teilen|Splits a solid by a plane into both halves.|Teilt einen Körper an einer Ebene in beide Hälften.|🪚️|Splt|solid,planeOrigin,planeNormal|positive,negative
brep.intersect.surfaceSurface|Surface Intersection|Flächenschnitt|The curves where two surfaces meet.|Die Kurven, in denen sich zwei Flächen treffen.|⚔️|SxS|a,b,tolerance|wires
brep.io.exportDwg|Export DWG|DWG ausgeben|Writes a shape as a triangle mesh in an AutoCAD DWG file (Base64).|Schreibt eine Form als Dreiecksnetz in eine AutoCAD-DWG-Datei (Base64).|📤️|Dwg|geometry,deflection|dwg
brep.io.exportObj|Export OBJ|OBJ ausgeben|Writes geometry as OBJ text.|Schreibt Geometrie als OBJ-Text.|🗳️|Obj|geometry,deflection|obj
brep.io.exportStep|Export STEP|STEP ausgeben|Writes geometry as STEP text.|Schreibt Geometrie als STEP-Text.|🪜️|Step|geometry|step
brep.io.exportStl|Export STL|STL ausgeben|Writes geometry as STL data.|Schreibt Geometrie als STL-Daten.|🖨️|Stl|geometry,deflection|stl
brep.io.importDwg|Import DWG|DWG einlesen|Reads the mesh of an AutoCAD DWG file given as Base64.|Liest das Netz einer als Base64 gegebenen AutoCAD-DWG-Datei.|📂️|iDwg|data,tolerance|geometry
brep.io.importObj|Import OBJ|OBJ einlesen|Reads geometry from OBJ text.|Liest Geometrie aus OBJ-Text.|📨️|iObj|data,tolerance|geometry
brep.io.importStep|Import STEP|STEP einlesen|Reads geometry from STEP text.|Liest Geometrie aus STEP-Text.|🛬️|iStp|data|geometry
brep.io.importStl|Import STL|STL einlesen|Reads geometry from STL data.|Liest Geometrie aus STL-Daten.|🖋️|iStl|data,tolerance|geometry
brep.measure.area|Area|Flächeninhalt|The area of all faces.|Der Inhalt aller Flächen.|🧮️|Area|geometry|area
brep.measure.boundingBox|Bounding Box|Hüllquader|The smallest axis aligned box around geometry.|Der kleinste achsparallele Quader um die Geometrie.|📦️|BBox|geometry|box
brep.measure.centerOfMass|Center of Mass|Schwerpunkt|The center of mass of geometry.|Der Schwerpunkt der Geometrie.|⚖️|CoM|geometry|center
brep.measure.classify|Point in Solid|Punkt im Körper|Whether a point is inside, outside or on a solid.|Ob ein Punkt innen, außen oder auf einem Körper liegt.|❓️|Clsf|solid,point|classification
brep.measure.closestPoint|Closest Point|Nächster Punkt|The point of geometry nearest to a point.|Der Geometriepunkt, der einem Punkt am nächsten liegt.|🧷️|Clos|geometry,point|pointOut
brep.measure.distance|Distance|Abstand|The smallest distance between two geometries.|Der kleinste Abstand zweier Geometrien.|👣️|Dist|a,b|distance
brep.measure.length|Length|Länge|The length of curves or edges.|Die Länge von Kurven oder Kanten.|🐍️|Len|geometry|length
brep.measure.validate|Validate|Prüfen|Reports whether geometry is sound.|Meldet, ob die Geometrie fehlerfrei ist.|✅️|Vali|geometry|report
brep.measure.volume|Volume|Volumen|The volume of solids.|Das Volumen von Körpern.|🧪️|Vol|geometry|volume
brep.mesh|Polygon Mesh|Polygonnetz|Carries a polygon mesh with its data and preview.|Trägt ein Polygonnetz mit Daten und Vorschau.|🕸️|Mesh|mesh,data,preview|meshOut,dataOut,previewOut,errors
brep.mesh.analyze|Analyze Mesh|Netz untersuchen|Counts elements and measures a mesh.|Zählt Elemente und misst ein Netz.|🔬️|Anly|mesh|vertices,faces,edges,triangles,boundaryEdges,nonManifoldEdges,inconsistentEdges,degenerateTriangles,area,volume,minimum,maximum
brep.mesh.bevel|Bevel Mesh Edges|Netzkanten fasen|Bevels chosen edges of a mesh.|Fast ausgewählte Netzkanten an.|⛏️|Bevl|mesh,edges,amount,segments|meshOut
brep.mesh.box|Mesh Box|Netzquader|A box as a polygon mesh.|Ein Quader als Polygonnetz.|🎲️|MBox|width,height,depth|meshOut
brep.mesh.bridge|Bridge Mesh Loops|Netzschleifen verbinden|Connects two boundary loops with faces.|Verbindet zwei Randschleifen mit Flächen.|🌉️|Brdg|mesh,edges|meshOut
brep.mesh.combine|Combine Meshes|Netze zusammenfassen|Puts two meshes into one.|Fasst zwei Netze zu einem zusammen.|🧺️|Comb|mesh,other|meshOut
brep.mesh.cone|Mesh Cone|Netzkegel|A cone as a polygon mesh.|Ein Kegel als Polygonnetz.|🔺️|MCon|radius,height,segments|meshOut
brep.mesh.construct|Construct Mesh|Netz aufbauen|Builds a mesh from vertex and face data.|Baut ein Netz aus Ecken- und Flächendaten.|🏗️|Cons|data|meshOut
brep.mesh.cylinder|Mesh Cylinder|Netzzylinder|A cylinder as a polygon mesh.|Ein Zylinder als Polygonnetz.|🛢️|MCyl|radius,height,segments|meshOut
brep.mesh.decimate|Simplify Mesh|Netz vereinfachen|Reduces the number of faces.|Verringert die Zahl der Flächen.|📉️|Simp|mesh,ratio|meshOut
brep.mesh.deleteFaces|Delete Mesh Faces|Netzflächen löschen|Removes chosen faces.|Entfernt ausgewählte Flächen.|🗑️|DelF|mesh,faces|meshOut
brep.mesh.difference|Subtract Convex Mesh|Konvexes Netz abziehen|Subtracts a convex mesh from a convex mesh.|Zieht ein konvexes Netz von einem konvexen Netz ab.|🕳️|MSub|mesh,other|meshOut
brep.mesh.dissolveEdges|Dissolve Mesh Edges|Netzkanten auflösen|Removes edges and merges their faces.|Entfernt Kanten und vereint ihre Flächen.|🫧️|DisE|mesh,edges|meshOut
brep.mesh.dissolveVertices|Dissolve Mesh Vertices|Netzecken auflösen|Removes vertices and merges their faces.|Entfernt Ecken und vereint ihre Flächen.|💧️|DisV|mesh,selection|meshOut
brep.mesh.exportGlb|Mesh to GLB|Netz als GLB|Writes a mesh as GLB data.|Schreibt ein Netz als GLB-Daten.|🎁️|mGlb|mesh|glb
brep.mesh.exportJson|Mesh to JSON|Netz als JSON|Writes a mesh as JSON text.|Schreibt ein Netz als JSON-Text.|🧾️|mJsn|mesh|text
brep.mesh.exportObj|Mesh to OBJ|Netz als OBJ|Writes a mesh as OBJ text.|Schreibt ein Netz als OBJ-Text.|📮️|mObj|mesh|text
brep.mesh.exportStl|Mesh to STL|Netz als STL|Writes a mesh as STL data.|Schreibt ein Netz als STL-Daten.|📠️|mStl|mesh|stl
brep.mesh.extrude|Extrude Mesh Faces|Netzflächen extrudieren|Pulls chosen faces outward.|Zieht ausgewählte Flächen heraus.|⏫️|Extr|mesh,faces,distance|meshOut
brep.mesh.extrudeBoundary|Extrude Mesh Border|Netzrand extrudieren|Pulls chosen boundary edges outward.|Zieht ausgewählte Randkanten heraus.|⤴️|ExtB|mesh,edges,offset|meshOut
brep.mesh.fillHoles|Fill Mesh Holes|Netzlöcher füllen|Closes the holes of a mesh.|Schließt die Löcher eines Netzes.|🩹️|Fill|mesh|meshOut
brep.mesh.flip|Flip Mesh Faces|Netzflächen wenden|Reverses the facing of chosen faces.|Kehrt die Ausrichtung gewählter Flächen um.|🙃️|Flip|mesh,faces|meshOut
brep.mesh.fromBrep|Mesh from B-Rep|Netz aus B-Rep|Tessellates geometry into a mesh.|Zerlegt Geometrie in ein Netz.|🏭️|Tess|geometry,deflection|meshOut
brep.mesh.importGlb|Mesh from GLB|Netz aus GLB|Reads a mesh from GLB data.|Liest ein Netz aus GLB-Daten.|🛒️|fGlb|data|meshOut
brep.mesh.importObj|Mesh from OBJ|Netz aus OBJ|Reads a mesh from OBJ text.|Liest ein Netz aus OBJ-Text.|📬️|fObj|data|meshOut
brep.mesh.importStl|Mesh from STL|Netz aus STL|Reads a mesh from STL data.|Liest ein Netz aus STL-Daten.|🛄️|fStl|data|meshOut
brep.mesh.inset|Inset Mesh Faces|Netzflächen einrücken|Adds smaller faces inside chosen faces.|Setzt kleinere Flächen in gewählte Flächen.|🔳️|Inst|mesh,faces,amount|meshOut
brep.mesh.inspectEdge|Inspect Mesh Edge|Netzkante ansehen|The ends and length of one edge.|Enden und Länge einer Kante.|🥖️|EdgI|mesh,index|start,end,length
brep.mesh.inspectFace|Inspect Mesh Face|Netzfläche ansehen|The corners, normal and center of one face.|Ecken, Normale und Mitte einer Fläche.|🔍️|FacI|mesh,index|vertices,normal,center
brep.mesh.inspectVertex|Inspect Mesh Vertex|Netzecke ansehen|The position of one vertex.|Die Lage einer Ecke.|👁️|VtxI|mesh,index|point
brep.mesh.intersect|Intersect Convex Meshes|Konvexe Netze schneiden|Keeps the volume shared by two convex meshes.|Behält das gemeinsame Volumen zweier konvexer Netze.|🔘️|MIsc|mesh,other|meshOut
brep.mesh.knifeCut|Knife Cut Mesh Face|Netzfläche zerschneiden|Cuts one face between two points.|Zerschneidet eine Fläche zwischen zwei Punkten.|🗡️|Knif|mesh,start,end,face|meshOut
brep.mesh.loopCut|Cut Mesh Loops|Netzschleife schneiden|Adds cuts around an edge loop.|Fügt Schnitte entlang einer Kantenschleife ein.|🎀️|Loop|mesh,edges,cuts|meshOut
brep.mesh.markSeams|Mark UV Seams|UV-Nähte markieren|Marks edges as seams for unwrapping.|Markiert Kanten als Nähte zum Abwickeln.|🧵️|Seam|mesh,edges,seam|meshOut
brep.mesh.mergeCoplanar|Merge Flat Mesh Faces|Ebene Netzflächen vereinen|Joins neighboring faces of one plane.|Vereint benachbarte Flächen einer Ebene.|🫓️|Copl|mesh|meshOut
brep.mesh.mergeVertices|Merge Mesh Vertices|Netzecken zusammenführen|Merges chosen vertices into one.|Führt gewählte Ecken zu einer zusammen.|🫂️|Merg|mesh,selection,mode,tolerance|meshOut
brep.mesh.mirror|Mirror Mesh Half|Netzhälfte spiegeln|Mirrors one half of a mesh onto the other.|Spiegelt eine Netzhälfte auf die andere.|🪞️|MMir|mesh,axis,tolerance|meshOut
brep.mesh.moveProportional|Soft Move Mesh|Netz weich verschieben|Moves vertices with a falloff around them.|Verschiebt Ecken mit abnehmendem Einfluss.|🫳️|Soft|mesh,selection,center,offset,radius|meshOut
brep.mesh.moveVertices|Move Mesh Vertices|Netzecken verschieben|Moves chosen vertices.|Verschiebt gewählte Ecken.|🕹️|MovV|mesh,vertices,offset|meshOut
brep.mesh.orient|Orient Mesh Faces|Netzflächen ausrichten|Makes all faces point the same way.|Richtet alle Flächen einheitlich aus.|🧭️|Orie|mesh|meshOut
brep.mesh.plane|Mesh Plane|Netzebene|A rectangle as a polygon mesh.|Ein Rechteck als Polygonnetz.|🏁️|MPln|width,depth|meshOut
brep.mesh.recomputeNormals|Recompute Normals|Normalen neu berechnen|Recalculates the normals of a mesh.|Berechnet die Normalen eines Netzes neu.|♻️|Nrml|mesh|meshOut
brep.mesh.rotate|Rotate Mesh|Netz drehen|Turns a mesh about an axis.|Dreht ein Netz um eine Achse.|🔄️|MRot|mesh,axis,angle|meshOut
brep.mesh.rotateComponents|Rotate Mesh Parts|Netzteile drehen|Turns chosen vertices, edges or faces.|Dreht gewählte Ecken, Kanten oder Flächen.|🌀️|RotC|mesh,mode,selection,pivot,center,axis,angle|meshOut
brep.mesh.scale|Scale Mesh|Netz skalieren|Resizes a mesh.|Ändert die Größe eines Netzes.|🐜️|MScl|mesh,factor|meshOut
brep.mesh.scaleComponents|Scale Mesh Parts|Netzteile skalieren|Resizes chosen vertices, edges or faces.|Skaliert gewählte Ecken, Kanten oder Flächen.|🤏️|SclC|mesh,mode,selection,pivot,center,factor|meshOut
brep.mesh.setShading|Set Mesh Shading|Netzschattierung|Sets flat or smooth shading.|Stellt flache oder glatte Schattierung ein.|🌗️|Shad|mesh,faces,smooth|meshOut
brep.mesh.snapVertices|Snap to Grid|Am Raster fangen|Moves vertices onto a grid.|Verschiebt Ecken auf ein Raster.|🪝️|Snap|mesh,selection,grid|meshOut
brep.mesh.sphere|Mesh Ico Sphere|Netz-Ikosphäre|A sphere of triangles.|Eine Kugel aus Dreiecken.|⚽️|IcoS|radius,subdivisions|meshOut
brep.mesh.subdivide|Subdivide Mesh|Netz unterteilen|Splits chosen faces into smaller ones.|Unterteilt gewählte Flächen.|🔠️|Subd|mesh,faces|meshOut
brep.mesh.toBrep|B-Rep from Mesh|B-Rep aus Netz|Builds faceted geometry from a mesh.|Baut facettierte Geometrie aus einem Netz.|💎️|ToBr|mesh,tolerance|geometry
brep.mesh.torus|Mesh Torus|Netztorus|A torus as a polygon mesh.|Ein Torus als Polygonnetz.|🍩️|MTor|major,minor,segments,rings|meshOut
brep.mesh.transform|Transform Mesh|Netz transformieren|Applies a matrix to a mesh.|Wendet eine Matrix auf ein Netz an.|🔢️|Xfrm|mesh,matrix|meshOut
brep.mesh.translate|Move Mesh|Netz verschieben|Moves a whole mesh.|Verschiebt ein ganzes Netz.|🚚️|MMov|mesh,offset|meshOut
brep.mesh.translateComponents|Move Mesh Parts|Netzteile verschieben|Moves chosen vertices, edges or faces.|Verschiebt gewählte Ecken, Kanten oder Flächen.|👉️|MovC|mesh,mode,selection,offset|meshOut
brep.mesh.triangulate|Triangulate Mesh|Netz triangulieren|Splits all faces into triangles.|Zerlegt alle Flächen in Dreiecke.|🍕️|Tri|mesh|meshOut
brep.mesh.union|Union Convex Meshes|Konvexe Netze vereinen|Unites two convex meshes.|Vereinigt zwei konvexe Netze.|⛓️|MUni|mesh,other|meshOut
brep.mesh.unwrapUv|Unwrap UVs|UVs abwickeln|Lays the surface of a mesh out flat.|Breitet die Netzoberfläche flach aus.|🗺️|Uv|mesh|meshOut
brep.mesh.uvSphere|Mesh UV Sphere|Netz-UV-Kugel|A sphere of rings and segments.|Eine Kugel aus Ringen und Segmenten.|🌐️|UvSp|radius,segments,rings|meshOut
brep.mesh.weld|Weld Mesh|Netz verschweißen|Merges vertices closer than a tolerance.|Vereint Ecken innerhalb einer Toleranz.|🔥️|Weld|mesh,tolerance|meshOut
brep.plane.construct|Construct Plane|Ebene aufbauen|A plane from origin, normal and x direction.|Eine Ebene aus Ursprung, Normale und x-Richtung.|🏳️|Pln|origin,normal,xAxis|plane
brep.plane.deconstruct|Deconstruct Plane|Ebene zerlegen|The origin and axes of a plane.|Ursprung und Achsen einer Ebene.|🧩️|PlnD|plane|origin,xAxis,yAxis,normal
brep.plane.fromFace|Plane from Face|Ebene aus Fläche|The plane of a flat face.|Die Ebene einer ebenen Fläche.|🪪️|PlnF|face|plane
brep.plane.fromPoints|Plane from 3 Points|Ebene aus 3 Punkten|The plane through three points.|Die Ebene durch drei Punkte.|⛳️|Pln3|a,b,c|plane
brep.plane.offset|Offset Plane|Ebene versetzen|Moves a plane along its normal.|Verschiebt eine Ebene entlang ihrer Normale.|🔝️|PlnO|plane,distance|plane
brep.plane.rotate|Rotate Plane|Ebene drehen|Turns a plane about an axis through its origin.|Dreht eine Ebene um eine Achse durch ihren Ursprung.|🧿️|PlnR|plane,axis,angle|plane
brep.prim3d.box|Box|Quader|A box with a corner at the world origin.|Ein Quader mit einer Ecke im Weltursprung.|🗄️|Box|width,depth,height|solid
brep.prim3d.boxOnPlane|Box on Plane|Quader auf Ebene|A box with a corner at the plane origin.|Ein Quader mit einer Ecke im Ebenenursprung.|🧱️|BoxP|plane,width,depth,height|solid
brep.prim3d.cone|Cone|Kegel|A cone standing on the world origin.|Ein Kegel auf dem Weltursprung.|🗼️|Cone|radius,height|solid
brep.prim3d.coneOnPlane|Cone on Plane|Kegel auf Ebene|A cone standing on a plane.|Ein Kegel auf einer Ebene.|🍦️|ConP|plane,radius,height|solid
brep.prim3d.convexHull|Convex Hull|Konvexe Hülle|The smallest convex solid around the points.|Der kleinste konvexe Körper um die Punkte.|💠️|Hull|points|solid
brep.prim3d.cylinder|Cylinder|Zylinder|A cylinder standing on the world origin.|Ein Zylinder auf dem Weltursprung.|🕯️|Cyl|radius,height|solid
brep.prim3d.cylinderOnPlane|Cylinder on Plane|Zylinder auf Ebene|A cylinder standing on a plane.|Ein Zylinder auf einer Ebene.|🥫️|CylP|plane,radius,height|solid
brep.prim3d.sphere|Sphere|Kugel|A sphere around the world origin.|Eine Kugel um den Weltursprung.|🏀️|Sph|radius|solid
brep.prim3d.sphereOnPlane|Sphere on Plane|Kugel auf Ebene|A sphere around the plane origin.|Eine Kugel um den Ebenenursprung.|🔮️|SphP|plane,radius|solid
brep.prim3d.torus|Torus|Torus|A torus around the world z axis.|Ein Torus um die z-Achse der Welt.|🍪️|Tor|major,minor|solid
brep.prim3d.torusOnPlane|Torus on Plane|Torus auf Ebene|A torus lying in a plane.|Ein Torus, der in einer Ebene liegt.|🛟️|TorP|plane,major,minor|solid
brep.select.facesByDirection|Faces by Direction|Flächen nach Richtung|The flat faces that point in a direction.|Die ebenen Flächen, die in eine Richtung weisen.|🚏️|FDir|geometry,direction,tolerance|faces,names,count
brep.select.largestFace|Largest Faces|Größte Flächen|The faces with the largest area.|Die Flächen mit dem größten Inhalt.|🐘️|FBig|geometry,count|faces,names,count,areas
brep.shell|Shell|Schale|Carries one shell.|Trägt eine Schale.|🐚️|Shel|shell,handle|shellOut,handleOut,errors
brep.solid.chamfer|Chamfer|Fasen|Chamfers all edges.|Fast alle Kanten an.|🧀️|Cham|geometry,distance|solid
brep.solid.chamferAsymmetric|Uneven Chamfer|Ungleich fasen|Chamfers all edges with two distances.|Fast alle Kanten mit zwei Abständen an.|🪒️|ChaA|geometry,d1,d2|solid
brep.solid.chamferEdges|Chamfer Edges|Kanten fasen|Chamfers chosen edges.|Fast gewählte Kanten an.|📎️|ChaE|geometry,edges,distance|solid
brep.solid.defeature|Defeature|Merkmale entfernen|Removes chosen faces and heals the solid.|Entfernt gewählte Flächen und heilt den Körper.|🧽️|Defe|geometry,faces|solid
brep.solid.draft|Draft|Formschräge|Tilts chosen faces by a draft angle.|Neigt gewählte Flächen um eine Formschräge.|⛰️|Drft|geometry,faces,pullDirection,neutralPoint,angle|solid
brep.solid.extrude|Extrude Wire|Linienzug extrudieren|Sweeps a closed wire along a vector.|Zieht einen geschlossenen Linienzug entlang eines Vektors.|🔼️|ExtW|wire,vector|solid
brep.solid.fillet|Fillet|Verrunden|Rounds all edges.|Rundet alle Kanten ab.|🧈️|Fil|geometry,radius|solid
brep.solid.filletEdges|Fillet Edges|Kanten verrunden|Rounds chosen edges.|Rundet gewählte Kanten ab.|🪃️|FilE|geometry,edges,radius|solid
brep.solid.filletVariable|Variable Fillet|Variabel verrunden|Rounds edges with a changing radius.|Rundet Kanten mit veränderlichem Radius.|🌙️|FilV|geometry,radiusStart,radiusEnd|solid
brep.solid.offsetSolid|Offset Solid|Körper versetzen|Grows or shrinks a solid by a distance.|Vergrößert oder verkleinert einen Körper.|🎈️|OffS|geometry,distance|solid
brep.solid.shell|Hollow|Aushöhlen|Hollows a solid to a wall thickness.|Höhlt einen Körper auf eine Wandstärke aus.|🥥️|Holl|geometry,thickness,openFaces|solid
brep.surf.coons|Coons Patch|Coons-Fläche|A surface between four boundary curves.|Eine Fläche zwischen vier Randkurven.|🪟️|Coon|curves|surface
brep.surf.grid|Surface Grid|Flächenraster|Points and normals on a grid across a surface.|Punkte und Normalen im Raster über einer Fläche.|🎚️|SGrd|surface,countU,countV,size|points,normals
brep.surf.nurbsGrid|Surface from Grid|Fläche aus Raster|A smooth surface through a grid of points.|Eine glatte Fläche durch ein Punktraster.|🥅️|NGrd|points,rows,degreeU,degreeV|surface
brep.surf.offset|Offset Face|Fläche versetzen|A parallel face at a distance.|Eine parallele Fläche im Abstand.|📑️|OffF|face,distance|faceOut
brep.surf.planarFace|Face from Points|Fläche aus Punkten|A flat face through corner points.|Eine ebene Fläche durch Eckpunkte.|🀄️|PFac|points|face
brep.surf.planarFaceWire|Flat Face from Wire|Ebene Fläche aus Zug|A flat face inside a closed wire.|Eine ebene Fläche in einem geschlossenen Zug.|🎞️|WFac|wire|face
brep.surf.plane|Plane Surface|Ebene Fläche|An unbounded flat surface.|Eine unbegrenzte ebene Fläche.|⬛️|PSrf|origin,normal|surface
brep.surf.thicken|Thicken|Aufdicken|Gives a face a thickness.|Gibt einer Fläche eine Dicke.|🥪️|Thik|face,thickness|solid
brep.sweep.extrude|Extrude Face|Fläche extrudieren|Sweeps a face along a vector.|Zieht eine Fläche entlang eines Vektors.|🏢️|ExtF|face,vector|solid
brep.sweep.helical|Helical Sweep|Schraubzug|Sweeps a profile along a helix.|Führt ein Profil entlang einer Schraubenlinie.|🌪️|Heli|profile,axisOrigin,axisDirection,radius,pitch,turns|solid
brep.sweep.loft|Loft|Ausformung|A solid through several profiles.|Ein Körper durch mehrere Profile.|🏺️|Loft|profiles,smooth|solid
brep.sweep.pipe|Pipe|Rohr|Sweeps a profile along a path with a guide.|Führt ein Profil entlang eines Pfades mit Leitkurve.|🚰️|Pipe|profile,path,guide|solid
brep.sweep.revolve|Revolve|Rotationskörper|Turns a face about an axis.|Dreht eine Fläche um eine Achse.|🎡️|Revo|face,axisOrigin,axisDirection,angle|solid
brep.sweep.sweep|Sweep|Ziehen|Sweeps a profile along a path.|Führt ein Profil entlang eines Pfades.|🧹️|Swep|profile,path|solid
brep.topology.compound|Compound|Verbund|Groups solids into one compound.|Fasst Körper zu einem Verbund zusammen.|🗃️|Cmpd|solids|compound
brep.topology.edges|Edges|Kanten|All edges with stable names.|Alle Kanten mit festen Namen.|🥢️|Edgs|geometry|edges,names,count
brep.topology.explode|Explode|Zerlegen|The solids of a compound.|Die Körper eines Verbunds.|💥️|Expl|compound|solids
brep.topology.faces|Faces|Flächen|All faces with stable names.|Alle Flächen mit festen Namen.|🎴️|Facs|geometry|faces,names,count
brep.topology.label|Label|Kennung|The persistent label of geometry.|Die dauerhafte Kennung der Geometrie.|🏷️|Labl|geometry|label
brep.topology.shells|Shells|Schalen|The shells of a solid.|Die Schalen eines Körpers.|🦪️|Shls|solid|shells
brep.topology.vertices|Vertices|Ecken|All vertices with stable names and positions.|Alle Ecken mit festen Namen und Lagen.|🔵️|Vtcs|geometry|vertices,names,count,points
brep.util.convertToNurbs|Convert to NURBS|In NURBS wandeln|Rewrites geometry as NURBS.|Schreibt Geometrie als NURBS um.|🔀️|Nurb|geometry|geometryOut
brep.util.faceFromWire|Face from Wire|Fläche aus Zug|A face bounded by a wire.|Eine von einem Linienzug begrenzte Fläche.|🔲️|FcWr|wire|face
brep.util.heal|Heal|Reparieren|Repairs small defects of a solid.|Behebt kleine Fehler eines Körpers.|🩺️|Heal|geometry,tolerance|solid
brep.util.sew|Sew|Vernähen|Stitches faces into a solid.|Vernäht Flächen zu einem Körper.|🧶️|Sew|faces,tolerance|solid
brep.util.vertex|Vertex from Point|Ecke aus Punkt|A vertex at a point.|Eine Ecke an einem Punkt.|🎱️|VtxP|point|vertex
brep.vertex|Vertex|Ecke|Carries one vertex.|Trägt eine Ecke.|⏺️|Vtx|vertex,handle|vertexOut,handleOut,errors
brep.xform.circularPattern|Circular Pattern|Kreismuster|Copies geometry around an axis.|Kopiert Geometrie rund um eine Achse.|🎠️|CPat|geometry,axis,count|compound
brep.xform.copy|Copy|Kopieren|An independent copy of geometry.|Eine unabhängige Kopie der Geometrie.|📋️|Copy|geometry|geometryOut
brep.xform.curveArray|Array Along Curve|Reihe entlang Kurve|Copies geometry at equal distances along a curve.|Kopiert Geometrie in gleichen Abständen an einer Kurve.|🚃️|CArr|geometry,curve,count,align|copies
brep.xform.gridPattern|Grid Pattern|Rastermuster|Copies geometry in two directions.|Kopiert Geometrie in zwei Richtungen.|🧇️|GPat|geometry,dirX,dirY,spacingX,spacingY,countX,countY|compound
brep.xform.linearPattern|Linear Pattern|Reihenmuster|Copies geometry along a direction.|Kopiert Geometrie entlang einer Richtung.|🚥️|LPat|geometry,direction,spacing,count|compound
brep.xform.mirror|Mirror|Spiegeln|Mirrors geometry at a plane.|Spiegelt Geometrie an einer Ebene.|🦋️|Mirr|geometry,origin,normal|geometryOut
brep.xform.orient|Orient|Ausrichten|Moves geometry from one plane onto another.|Bewegt Geometrie von einer Ebene auf eine andere.|⚓️|Orie|geometry,from,to|result
brep.xform.rotate|Rotate|Drehen|Turns geometry about the world origin.|Dreht Geometrie um den Weltursprung.|⚙️|Rot|geometry,angle,axis|geometryOut
brep.xform.rotateAbout|Rotate About|Um Punkt drehen|Turns geometry about an axis through a point.|Dreht Geometrie um eine Achse durch einen Punkt.|🛞️|RotA|geometry,origin,axis,angle|geometryOut
brep.xform.scale|Scale|Skalieren|Resizes geometry about a center.|Skaliert Geometrie um einen Mittelpunkt.|↕️|Scal|geometry,factor,center|geometryOut
brep.xform.translate|Translate|Verschieben|Moves geometry by an offset.|Verschiebt Geometrie um einen Versatz.|🚀️|Move|geometry,offset|geometryOut
"""

CHANNELS = """
a|First|Erstes|A
align|Align|Ausrichten|Al
amount|Amount|Betrag|Am
angle|Angle|Winkel|An
area|Area|Inhalt|Ar
areas|Areas|Inhalte|As
axis|Axis|Achse|X
axisDirection|Axis Direction|Achsrichtung|XD
axisOrigin|Axis Origin|Achsursprung|XO
b|Second|Zweites|B
boundaryEdges|Boundary Edges|Randkanten|BE
box|Box|Quader|Bx
brep|Brep Data|Brep-Daten|Br
brepOut|Brep Result|Brep-Ergebnis|Br
c|Third|Drittes|C
center|Center|Mittelpunkt|Ce
classification|Classification|Einordnung|Cl
compound|Compound|Verbund|Cp
controlPoints|Control Points|Kontrollpunkte|CP
copies|Copies|Kopien|Cs
count|Count|Anzahl|N
countU|Count U|Anzahl U|NU
countV|Count V|Anzahl V|NV
countX|Count X|Anzahl X|NX
countY|Count Y|Anzahl Y|NY
curvature|Curvature|Krümmung|Cv
curve|Curve|Kurve|Cu
curves|Curves|Kurven|Cr
cutHeights|Cut Heights|Schnitthöhen|CH
cuts|Cuts|Schnitte|Ct
d1|First Distance|Erster Abstand|D1
d2|Second Distance|Zweiter Abstand|D2
data|Data|Daten|Da
dataOut|Data Result|Daten-Ergebnis|Da
deflection|Deflection|Abweichung|Df
degenerateTriangles|Degenerate Triangles|Entartete Dreiecke|DT
degree|Degree|Grad|Dg
degreeU|Degree U|Grad U|GU
degreeV|Degree V|Grad V|GV
depth|Depth|Tiefe|De
dirX|Direction X|Richtung X|DX
dirY|Direction Y|Richtung Y|DY
direction|Direction|Richtung|Dr
distance|Distance|Abstand|Ds
dwg|DWG Data|DWG-Daten|Dw
edge|Edge|Kante|E
edgeLabels|Edge Labels|Kantenkennungen|EL
edgeOut|Edge Result|Kanten-Ergebnis|Eo
edges|Edges|Kanten|Es
end|End|Ende|En
endAngle|End Angle|Endwinkel|EA
errors|Errors|Fehler|Er
face|Face|Fläche|F
faceLabels|Face Labels|Flächenkennungen|FL
faceOut|Face Result|Flächen-Ergebnis|Fo
faces|Faces|Flächen|Fs
factor|Factor|Faktor|Fa
from|From Plane|Von Ebene|Fr
geometry|Geometry|Geometrie|G
geometryOut|Geometry Result|Geometrie-Ergebnis|Go
glb|GLB Data|GLB-Daten|Gl
grid|Grid Spacing|Rasterweite|Gd
guide|Guide|Leitkurve|Gu
handle|Handle|Verweis|Ha
handleOut|Handle Result|Verweis-Ergebnis|Ho
height|Height|Höhe|H
heights|Heights|Höhen|Hs
inconsistentEdges|Inconsistent Edges|Widersprüchliche Kanten|IE
index|Index|Nummer|I
kind|Kind|Art|K
kindOut|Kind Result|Art-Ergebnis|Ko
label|Label|Kennung|Lb
length|Length|Länge|L
levels|Levels|Ebenenhöhen|Lv
major|Major Radius|Großer Radius|R1
matrix|Matrix|Matrixwerte|Mx
maximum|Maximum|Größtwert|Mx
mesh|Mesh|Netz|M
meshOut|Mesh Result|Netz-Ergebnis|Mo
minimum|Minimum|Kleinstwert|Mn
minor|Minor Radius|Kleiner Radius|R2
mode|Mode|Modus|Md
names|Names|Namen|Nm
negative|Negative Side|Negative Seite|Ng
neutralPoint|Neutral Point|Neutraler Punkt|NP
nonManifoldEdges|Non-manifold Edges|Nicht-mannigfaltige Kanten|NM
normal|Normal|Normale|No
normals|Normals|Normalen|Ns
obj|OBJ Text|OBJ-Text|Ob
offset|Offset|Versatz|Of
openFaces|Open Faces|Offene Flächen|OF
origin|Origin|Ursprung|O
other|Other Mesh|Anderes Netz|M2
parameter|Parameter|Parameterwert|T
parameters|Parameters|Parameterwerte|Ts
path|Path|Pfad|Pa
pitch|Pitch|Steigung|Pi
pivot|Pivot|Drehpunktart|Pv
plane|Plane|Ebene|Pl
planeNormal|Plane Normal|Ebenennormale|PN
planeOrigin|Plane Origin|Ebenenursprung|PO
planes|Planes|Ebenen|Ps
point|Point|Punkt|P
pointOut|Point Result|Punkt-Ergebnis|Po
points|Points|Punkte|Ps
positive|Positive Side|Positive Seite|Ps
preview|Preview|Vorschau|Pr
previewOut|Preview Result|Vorschau-Ergebnis|Vo
profile|Profile|Profil|Pf
profiles|Profiles|Profile|Ps
pullDirection|Pull Direction|Entformrichtung|PD
radius|Radius|Halbmesser|R
radiusEnd|End Radius|Endradius|RE
radiusStart|Start Radius|Anfangsradius|RS
ratio|Ratio|Anteil|Ra
report|Report|Bericht|Rp
result|Result|Ergebnis|Re
rings|Rings|Ringe|Rn
rows|Rows|Reihen|Rw
seam|Seam|Naht|Se
segments|Segments|Segmente|Sg
selectedEdges|Selected Edges|Gewählte Kanten|SE
selectedFaces|Selected Faces|Gewählte Flächen|SF
selection|Selection|Auswahl|Sl
semiMajor|Semi-major Axis|Große Halbachse|S1
semiMinor|Semi-minor Axis|Kleine Halbachse|S2
shell|Shell|Schale|Sh
shellOut|Shell Result|Schalen-Ergebnis|So
shells|Shells|Schalen|Ss
sides|Sides|Seiten|Sd
size|Unbounded Size|Größe ohne Rand|Sz
smooth|Smooth|Glatt|Sm
solid|Solid|Körper|S
solids|Solids|Körperliste|Sx
sourceHandle|Source Handle|Quellverweis|SH
sourceIndex|Source Index|Quellnummer|SI
spacing|Spacing|Abstandsschritt|Sp
spacingX|Spacing X|Schritt X|PX
spacingY|Spacing Y|Schritt Y|PY
span|Span|Bereich|Sa
start|Start|Anfang|St
startAngle|Start Angle|Anfangswinkel|SA
step|STEP Text|STEP-Text|Sp
stl|STL Data|STL-Daten|Sl
subdivisions|Subdivisions|Unterteilungen|Su
surface|Surface|Freiformfläche|Sf
tangent|Tangent|Tangente|Tg
tangents|Tangents|Tangenten|Tn
target|Target|Ziel|Tt
text|Text|Textwert|Tx
textOut|Text Result|Text-Ergebnis|To
thickness|Thickness|Dicke|Th
to|To Plane|Nach Ebene|TP
tolerance|Tolerance|Toleranz|Tl
tools|Tools|Werkzeuge|Ts
triangles|Triangles|Dreiecke|Tr
turns|Turns|Windungen|Tu
u|U Parameter|U-Parameter|U
v|V Parameter|V-Parameter|V
value|Value|Wert|Va
valueOut|Value Result|Wert-Ergebnis|Vo
vector|Vector|Vektor|Vc
vertex|Vertex|Ecke|Vx
vertexOut|Vertex Result|Ecken-Ergebnis|Vo
vertices|Vertices|Ecken|Vs
volume|Volume|Rauminhalt|Vl
width|Width|Breite|W
wire|Wire|Linienzug|Wi
wires|Wires|Linienzüge|Ws
xAxis|X Axis|X-Achse|Xa
yAxis|Y Axis|Y-Achse|Ya
"""


def rows(table, width):
    for line in table.strip().splitlines():
        cells = line.split("|")
        assert len(cells) == width, line
        yield cells


def main():
    channels = {name: (en, de, code) for name, en, de, code in rows(CHANNELS, 4)}
    translations, operators, problems, used = {}, {}, [], set()
    for row in rows(OPERATORS, 9):
        operator, name_en, name_de, summary_en, summary_de, icon, abbreviation, inputs, outputs = row
        sides = [[n for n in side.split(",") if n] for side in (inputs, outputs)]
        for side in sides:
            for field, index in (("code", 2), ("full name", 0)):
                values = [channels[n][index] for n in side if n in channels]
                clashes = sorted({v for v in values if values.count(v) > 1})
                if clashes:
                    problems.append(f"{operator}: duplicate {field} {clashes}")
        missing = [n for side in sides for n in side if n not in channels]
        if missing:
            problems.append(f"{operator}: unknown channels {missing}")
            continue
        for limit, value, label in ((4, abbreviation, "abbreviation"), (80, summary_en, "summary"), (80, summary_de, "Zusammenfassung")):
            if len(value) > limit:
                problems.append(f"{operator}: {label} too long: {value}")
        used.update(n for side in sides for n in side)
        translations[operator] = {
            "name": {"en": name_en, "de": name_de},
            "summary": {"en": summary_en, "de": summary_de},
            "channels": {n: {"en": channels[n][0], "de": channels[n][1]} for side in sides for n in side},
        }
        operators[operator] = {"icon": f"emoji:{icon}", "abbreviation": abbreviation}
    problems += [f"channel {name}: code {code} too long" for name, (_, _, code) in channels.items() if len(code) > 2]
    problems += [f"channel {name} is unused" for name in channels if name not in used]
    if problems:
        sys.exit("\n".join(problems))

    def write(path, value):
        path.parent.mkdir(parents=True, exist_ok=True)
        lines = ",\n".join(f"  {json.dumps(key, ensure_ascii=False)}: {json.dumps(item, ensure_ascii=False)}" for key, item in sorted(value.items()))
        path.write_text("{\n" + lines + "\n}\n", encoding="utf-8")

    write(ROOT / "🌐️translations" / "🔣️.json", translations)
    codes = ",\n".join(f"    {json.dumps(name)}: {json.dumps({'code': code, 'abbreviation': name[:4] if len(name) <= 4 else code}, ensure_ascii=False)}" for name, (_, _, code) in sorted(channels.items()) if name in used)
    ops = ",\n".join(f"    {json.dumps(key)}: {json.dumps(item, ensure_ascii=False)}" for key, item in sorted(operators.items()))
    target = ROOT / "🏷️catalogue" / "🔣️.json"
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_text('{\n  "operators": {\n' + ops + '\n  },\n  "channels": {\n' + codes + "\n  }\n}\n", encoding="utf-8")
    print(f"{len(operators)} operators, {len(used)} channels")


if __name__ == "__main__":
    main()
