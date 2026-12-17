import sys
rows = """mesh|Mesh|Netz
mesh_settings|Mesh Settings|Netzeinstellungen
mesh_quality|Mesh Quality|Netzqualität
mesh_sizes|Local Mesh Sizes|Lokale Netzweiten
mesh_singularities|Singularities|Singularitäten
mesh_adaptive|Adaptive Refinement|Adaptive Verfeinerung
solver_settings|Solver Settings|Löser-Einstellungen
element_order|Element Order|Elementordnung
order_linear|Linear|Linear
order_quadratic|Quadratic|Quadratisch
global_size|Global Mesh Size|Globale Netzweite
min_size|Smallest Mesh Size|Kleinste Netzweite
max_size|Largest Mesh Size|Größte Netzweite
growth_rate|Growth Rate|Wachstumsrate
min_angle|Minimum Angle|Mindestwinkel
max_elements|Element Budget|Elementbudget
smoothing_iterations|Smoothing Iterations|Glättungsdurchläufe
singularity_mode|Singularity Handling|Singularitätsbehandlung
mode_off|Off|Aus
mode_detect|Detect|Erkennen
mode_refine|Refine|Verfeinern
corner_angle|Re-entrant Corner Angle|Winkel einspringender Ecken
size_ratio|Local Size Ratio|Verhältnis der lokalen Netzweite
refinement_radius|Refinement Radius|Verfeinerungsradius
point_loads|Refine at Point Loads|Bei Punktlasten verfeinern
point_supports|Refine at Point Supports|Bei Punktlagern verfeinern
adaptive_enabled|Enabled|Aktiviert
target_error|Target Error (%)|Zielfehler (%)
adaptive_iterations|Adaptive Iterations|Adaptive Durchläufe
default_value|Default|Standard
value_range|Range|Bereich
automatic|Automatic|Automatisch
invalid_value|Outside the allowed range|Außerhalb des zulässigen Bereichs
settings_invalid|Invalid settings|Ungültige Einstellungen
size_target|Target|Ziel
target_kind|Target Kind|Zieltyp
target_id|Target ID|Zielkennung
kind_node|Node|Knoten
kind_element|Element|Element
kind_region|Region|Bereich
kind_solid|Solid|Volumenkörper
kind_point|Point|Punkt
coord_x|X|X
coord_y|Y|Y
coord_z|Z|Z
size_value|Mesh Size|Netzweite
size_radius|Radius|Radius
remove_size|Remove|Entfernen
add_node_size|Add Node Size|Netzweite am Knoten hinzufügen
add_element_size|Add Element Size|Netzweite am Element hinzufügen
add_region_size|Add Region Size|Netzweite im Bereich hinzufügen
add_solid_size|Add Solid Size|Netzweite im Volumenkörper hinzufügen
add_point_size|Add Point Size|Netzweite am Punkt hinzufügen
no_sizes|No local mesh sizes yet|Noch keine lokalen Netzweiten
no_target|Nothing to attach a size to yet|Noch nichts vorhanden, woran eine Netzweite hängen kann
solver|Solver|Löser
solver_direct|Direct|Direkt
solver_iterative|Iterative|Iterativ
tolerance|Solver Tolerance|Löser-Toleranz
solver_iterations|Solver Iteration Limit|Iterationsgrenze des Lösers
preconditioner|Preconditioner|Vorkonditionierer
precond_jacobi|Jacobi|Jacobi
precond_ssor|SSOR|SSOR
residual_limit|Residual Limit|Restkraftgrenze
eigen_tolerance|Eigenvalue Tolerance|Eigenwert-Toleranz
eigen_iterations|Eigenvalue Iteration Limit|Iterationsgrenze der Eigenwerte
formulation|Formulation|Formulierung
plane_stress|Plane Stress|Ebener Spannungszustand
plane_strain|Plane Strain|Ebener Verzerrungszustand
report_of|Mesh of|Netz von
quality_elements|Elements|Elemente
quality_nodes|Nodes|Knoten
smallest_angle|Smallest Angle|Kleinster Winkel
largest_angle|Largest Angle|Größter Winkel
max_aspect|Largest Aspect Ratio|Größtes Seitenverhältnis
edge_range|Edge Length Range|Kantenlängenbereich
angle_histogram|Angle Distribution|Winkelverteilung
singularity_list|Singularities Found|Gefundene Singularitäten
no_singularities|No singularities found|Keine Singularitäten gefunden
singularity_corner|Re-entrant corner|Einspringende Ecke
singularity_load|Point load|Punktlast
singularity_support|Point support|Punktlager
truncated_warning|Mesh truncated: the element budget stopped the refinement. Raise the element budget or use a coarser mesh size.|Netz abgeschnitten: Das Elementbudget hat die Verfeinerung gestoppt. Erhöhen Sie das Elementbudget oder wählen Sie eine gröbere Netzweite.
error_estimate|Error Estimate (ZZ)|Fehlerschätzer (ZZ)
no_report|No mesh report yet. It appears once the model window has meshed the document.|Noch kein Netzbericht. Er erscheint, sobald das Modellfenster das Dokument vernetzt hat."""
out=[];ident=[]
for line in rows.split("\n"):
    f,e,d=line.split("|")
    if e==d: ident.append(f)
    out.append(f'        {f}: native_en "{e}", native_de "{d}", reuse_en "{e}", reuse_de "{d}";')
body="\n".join(out)
idl=", ".join(f'"{i}"' for i in ident)
src=f'''//! 🗣️ The English and German labels of the shared FEM mesh, solver and mesh-quality panel rows. Both FEM apps resolve them next to their own label set, so a mesh term is spelled once per locale and never drifts between the 2D and the 3D panel.

//#region 🔖️Labels
semio_ui_locale::app_labels! {{
    /// 🗣️ Complete label set of the mesh, solver and mesh-quality rows; one field per label makes every locale combination compile-checked.
    pub struct FemMeshLabels {{
{body}
    }}
}}

/// 🇩🇪️ Label fields whose German spelling IS the English one: a symbol (`X`, `SSOR`), an international term (`Linear`, `Jacobi`) or a borrowed word (`Element`, `Radius`). Everything NOT named here must differ.
pub const FEM_MESH_LABELS_IDENTICAL_BY_DESIGN: &[&str] = &[{idl}];
//#endregion 🔖️Labels
'''
open(sys.argv[1],"w",encoding="utf-8").write(src)
print(len(out), ident)
