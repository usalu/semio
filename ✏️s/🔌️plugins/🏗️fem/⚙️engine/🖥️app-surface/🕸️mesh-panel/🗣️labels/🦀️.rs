//! 🗣️ The English and German labels of the shared FEM mesh, solver and mesh-quality panel rows. Both FEM apps resolve them next to their own label set, so a mesh term is spelled once per locale and never drifts between the 2D and the 3D panel.

//#region 🔖️Labels
semio_ui_locale::app_labels! {
    /// 🗣️ Complete label set of the mesh, solver and mesh-quality rows; one field per label makes every locale combination compile-checked.
    pub struct FemMeshLabels {
        mesh: native_en "Mesh", native_de "Netz", reuse_en "Mesh", reuse_de "Netz";
        mesh_settings: native_en "Mesh Settings", native_de "Netzeinstellungen", reuse_en "Mesh Settings", reuse_de "Netzeinstellungen";
        mesh_quality: native_en "Mesh Quality", native_de "Netzqualität", reuse_en "Mesh Quality", reuse_de "Netzqualität";
        mesh_sizes: native_en "Local Mesh Sizes", native_de "Lokale Netzweiten", reuse_en "Local Mesh Sizes", reuse_de "Lokale Netzweiten";
        mesh_singularities: native_en "Singularities", native_de "Singularitäten", reuse_en "Singularities", reuse_de "Singularitäten";
        mesh_adaptive: native_en "Adaptive Refinement", native_de "Adaptive Verfeinerung", reuse_en "Adaptive Refinement", reuse_de "Adaptive Verfeinerung";
        solver_settings: native_en "Solver Settings", native_de "Löser-Einstellungen", reuse_en "Solver Settings", reuse_de "Löser-Einstellungen";
        element_order: native_en "Element Order", native_de "Elementordnung", reuse_en "Element Order", reuse_de "Elementordnung";
        order_linear: native_en "Linear", native_de "Linear", reuse_en "Linear", reuse_de "Linear";
        order_quadratic: native_en "Quadratic", native_de "Quadratisch", reuse_en "Quadratic", reuse_de "Quadratisch";
        global_size: native_en "Global Mesh Size", native_de "Globale Netzweite", reuse_en "Global Mesh Size", reuse_de "Globale Netzweite";
        min_size: native_en "Smallest Mesh Size", native_de "Kleinste Netzweite", reuse_en "Smallest Mesh Size", reuse_de "Kleinste Netzweite";
        max_size: native_en "Largest Mesh Size", native_de "Größte Netzweite", reuse_en "Largest Mesh Size", reuse_de "Größte Netzweite";
        growth_rate: native_en "Growth Rate", native_de "Wachstumsrate", reuse_en "Growth Rate", reuse_de "Wachstumsrate";
        min_angle: native_en "Minimum Angle", native_de "Mindestwinkel", reuse_en "Minimum Angle", reuse_de "Mindestwinkel";
        max_elements: native_en "Element Budget", native_de "Elementbudget", reuse_en "Element Budget", reuse_de "Elementbudget";
        smoothing_iterations: native_en "Smoothing Iterations", native_de "Glättungsdurchläufe", reuse_en "Smoothing Iterations", reuse_de "Glättungsdurchläufe";
        singularity_mode: native_en "Singularity Handling", native_de "Singularitätsbehandlung", reuse_en "Singularity Handling", reuse_de "Singularitätsbehandlung";
        mode_off: native_en "Off", native_de "Aus", reuse_en "Off", reuse_de "Aus";
        mode_detect: native_en "Detect", native_de "Erkennen", reuse_en "Detect", reuse_de "Erkennen";
        mode_refine: native_en "Refine", native_de "Verfeinern", reuse_en "Refine", reuse_de "Verfeinern";
        corner_angle: native_en "Re-entrant Corner Angle", native_de "Winkel einspringender Ecken", reuse_en "Re-entrant Corner Angle", reuse_de "Winkel einspringender Ecken";
        size_ratio: native_en "Local Size Ratio", native_de "Verhältnis der lokalen Netzweite", reuse_en "Local Size Ratio", reuse_de "Verhältnis der lokalen Netzweite";
        refinement_radius: native_en "Refinement Radius", native_de "Verfeinerungsradius", reuse_en "Refinement Radius", reuse_de "Verfeinerungsradius";
        point_loads: native_en "Refine at Point Loads", native_de "Bei Punktlasten verfeinern", reuse_en "Refine at Point Loads", reuse_de "Bei Punktlasten verfeinern";
        point_supports: native_en "Refine at Point Supports", native_de "Bei Punktlagern verfeinern", reuse_en "Refine at Point Supports", reuse_de "Bei Punktlagern verfeinern";
        adaptive_enabled: native_en "Enabled", native_de "Aktiviert", reuse_en "Enabled", reuse_de "Aktiviert";
        target_error: native_en "Target Error (%)", native_de "Zielfehler (%)", reuse_en "Target Error (%)", reuse_de "Zielfehler (%)";
        adaptive_iterations: native_en "Adaptive Iterations", native_de "Adaptive Durchläufe", reuse_en "Adaptive Iterations", reuse_de "Adaptive Durchläufe";
        singular_reach: native_en "Singularity Reach (edges)", native_de "Singularitätsreichweite (Kanten)", reuse_en "Singularity Reach (edges)", reuse_de "Singularitätsreichweite (Kanten)";
        pass_growth: native_en "Pass Growth Cap (x)", native_de "Durchlaufzuwachs (x)", reuse_en "Pass Growth Cap (x)", reuse_de "Durchlaufzuwachs (x)";
        default_value: native_en "Default", native_de "Standard", reuse_en "Default", reuse_de "Standard";
        value_range: native_en "Range", native_de "Bereich", reuse_en "Range", reuse_de "Bereich";
        automatic: native_en "Automatic", native_de "Automatisch", reuse_en "Automatic", reuse_de "Automatisch";
        invalid_value: native_en "Outside the allowed range", native_de "Außerhalb des zulässigen Bereichs", reuse_en "Outside the allowed range", reuse_de "Außerhalb des zulässigen Bereichs";
        settings_invalid: native_en "Invalid settings", native_de "Ungültige Einstellungen", reuse_en "Invalid settings", reuse_de "Ungültige Einstellungen";
        size_target: native_en "Target", native_de "Ziel", reuse_en "Target", reuse_de "Ziel";
        target_kind: native_en "Target Kind", native_de "Zieltyp", reuse_en "Target Kind", reuse_de "Zieltyp";
        target_id: native_en "Target ID", native_de "Zielkennung", reuse_en "Target ID", reuse_de "Zielkennung";
        kind_node: native_en "Node", native_de "Knoten", reuse_en "Node", reuse_de "Knoten";
        kind_element: native_en "Element", native_de "Element", reuse_en "Element", reuse_de "Element";
        kind_region: native_en "Region", native_de "Bereich", reuse_en "Region", reuse_de "Bereich";
        kind_solid: native_en "Solid", native_de "Volumenkörper", reuse_en "Solid", reuse_de "Volumenkörper";
        kind_point: native_en "Point", native_de "Punkt", reuse_en "Point", reuse_de "Punkt";
        coord_x: native_en "X", native_de "X", reuse_en "X", reuse_de "X";
        coord_y: native_en "Y", native_de "Y", reuse_en "Y", reuse_de "Y";
        coord_z: native_en "Z", native_de "Z", reuse_en "Z", reuse_de "Z";
        size_value: native_en "Mesh Size", native_de "Netzweite", reuse_en "Mesh Size", reuse_de "Netzweite";
        size_radius: native_en "Radius", native_de "Radius", reuse_en "Radius", reuse_de "Radius";
        remove_size: native_en "Remove", native_de "Entfernen", reuse_en "Remove", reuse_de "Entfernen";
        add_node_size: native_en "Add Node Size", native_de "Netzweite am Knoten hinzufügen", reuse_en "Add Node Size", reuse_de "Netzweite am Knoten hinzufügen";
        add_element_size: native_en "Add Element Size", native_de "Netzweite am Element hinzufügen", reuse_en "Add Element Size", reuse_de "Netzweite am Element hinzufügen";
        add_region_size: native_en "Add Region Size", native_de "Netzweite im Bereich hinzufügen", reuse_en "Add Region Size", reuse_de "Netzweite im Bereich hinzufügen";
        add_solid_size: native_en "Add Solid Size", native_de "Netzweite im Volumenkörper hinzufügen", reuse_en "Add Solid Size", reuse_de "Netzweite im Volumenkörper hinzufügen";
        add_point_size: native_en "Add Point Size", native_de "Netzweite am Punkt hinzufügen", reuse_en "Add Point Size", reuse_de "Netzweite am Punkt hinzufügen";
        no_sizes: native_en "No local mesh sizes yet", native_de "Noch keine lokalen Netzweiten", reuse_en "No local mesh sizes yet", reuse_de "Noch keine lokalen Netzweiten";
        no_target: native_en "Nothing to attach a size to yet", native_de "Noch nichts vorhanden, woran eine Netzweite hängen kann", reuse_en "Nothing to attach a size to yet", reuse_de "Noch nichts vorhanden, woran eine Netzweite hängen kann";
        solver: native_en "Solver", native_de "Löser", reuse_en "Solver", reuse_de "Löser";
        solver_direct: native_en "Direct (sparse LDLᵀ)", native_de "Direkt (dünnbesetztes LDLᵀ)", reuse_en "Direct (sparse LDLᵀ)", reuse_de "Direkt (dünnbesetztes LDLᵀ)";
        solver_iterative: native_en "Iterative (PCG)", native_de "Iterativ (PCG)", reuse_en "Iterative (PCG)", reuse_de "Iterativ (PCG)";
        tolerance: native_en "Solver Tolerance", native_de "Löser-Toleranz", reuse_en "Solver Tolerance", reuse_de "Löser-Toleranz";
        solver_iterations: native_en "Solver Iteration Limit", native_de "Iterationsgrenze des Lösers", reuse_en "Solver Iteration Limit", reuse_de "Iterationsgrenze des Lösers";
        preconditioner: native_en "Preconditioner", native_de "Vorkonditionierer", reuse_en "Preconditioner", reuse_de "Vorkonditionierer";
        precond_jacobi: native_en "Jacobi", native_de "Jacobi", reuse_en "Jacobi", reuse_de "Jacobi";
        precond_ssor: native_en "SSOR", native_de "SSOR", reuse_en "SSOR", reuse_de "SSOR";
        residual_limit: native_en "Residual Limit", native_de "Restkraftgrenze", reuse_en "Residual Limit", reuse_de "Restkraftgrenze";
        eigen_tolerance: native_en "Eigenvalue Tolerance", native_de "Eigenwert-Toleranz", reuse_en "Eigenvalue Tolerance", reuse_de "Eigenwert-Toleranz";
        eigen_iterations: native_en "Eigenvalue Iteration Limit", native_de "Iterationsgrenze der Eigenwerte", reuse_en "Eigenvalue Iteration Limit", reuse_de "Iterationsgrenze der Eigenwerte";
        formulation: native_en "Formulation", native_de "Formulierung", reuse_en "Formulation", reuse_de "Formulierung";
        plane_stress: native_en "Plane Stress", native_de "Ebener Spannungszustand", reuse_en "Plane Stress", reuse_de "Ebener Spannungszustand";
        plane_strain: native_en "Plane Strain", native_de "Ebener Verzerrungszustand", reuse_en "Plane Strain", reuse_de "Ebener Verzerrungszustand";
        report_of: native_en "Mesh of", native_de "Netz von", reuse_en "Mesh of", reuse_de "Netz von";
        quality_elements: native_en "Elements", native_de "Elemente", reuse_en "Elements", reuse_de "Elemente";
        quality_nodes: native_en "Nodes", native_de "Knoten", reuse_en "Nodes", reuse_de "Knoten";
        smallest_angle: native_en "Smallest Angle", native_de "Kleinster Winkel", reuse_en "Smallest Angle", reuse_de "Kleinster Winkel";
        largest_angle: native_en "Largest Angle", native_de "Größter Winkel", reuse_en "Largest Angle", reuse_de "Größter Winkel";
        max_aspect: native_en "Largest Aspect Ratio", native_de "Größtes Seitenverhältnis", reuse_en "Largest Aspect Ratio", reuse_de "Größtes Seitenverhältnis";
        edge_range: native_en "Edge Length Range", native_de "Kantenlängenbereich", reuse_en "Edge Length Range", reuse_de "Kantenlängenbereich";
        angle_histogram: native_en "Angle Distribution", native_de "Winkelverteilung", reuse_en "Angle Distribution", reuse_de "Winkelverteilung";
        singularity_list: native_en "Singularities Found", native_de "Gefundene Singularitäten", reuse_en "Singularities Found", reuse_de "Gefundene Singularitäten";
        no_singularities: native_en "No singularities found", native_de "Keine Singularitäten gefunden", reuse_en "No singularities found", reuse_de "Keine Singularitäten gefunden";
        singularity_corner: native_en "Re-entrant corner", native_de "Einspringende Ecke", reuse_en "Re-entrant corner", reuse_de "Einspringende Ecke";
        singularity_load: native_en "Point load", native_de "Punktlast", reuse_en "Point load", reuse_de "Punktlast";
        singularity_support: native_en "Point support", native_de "Punktlager", reuse_en "Point support", reuse_de "Punktlager";
        truncated_warning: native_en "Mesh truncated: the element budget stopped the refinement. Raise the element budget or use a coarser mesh size.", native_de "Netz abgeschnitten: Das Elementbudget hat die Verfeinerung gestoppt. Erhöhen Sie das Elementbudget oder wählen Sie eine gröbere Netzweite.", reuse_en "Mesh truncated: the element budget stopped the refinement. Raise the element budget or use a coarser mesh size.", reuse_de "Netz abgeschnitten: Das Elementbudget hat die Verfeinerung gestoppt. Erhöhen Sie das Elementbudget oder wählen Sie eine gröbere Netzweite.";
        error_estimate: native_en "Error Estimate (ZZ)", native_de "Fehlerschätzer (ZZ)", reuse_en "Error Estimate (ZZ)", reuse_de "Fehlerschätzer (ZZ)";
        adaptive_passes: native_en "Adaptive Passes", native_de "Adaptive Durchläufe", reuse_en "Adaptive Passes", reuse_de "Adaptive Durchläufe";
        adaptive_pass: native_en "Pass", native_de "Durchlauf", reuse_en "Pass", reuse_de "Durchlauf";
        adaptive_pass_value: native_en "elements, error", native_de "Elemente, Fehler", reuse_en "elements, error", reuse_de "Elemente, Fehler";
        adaptive_target: native_en "Target Error", native_de "Zielfehler", reuse_en "Target Error", reuse_de "Zielfehler";
        adaptive_stop: native_en "Stopped Because", native_de "Beendet, weil", reuse_en "Stopped Because", reuse_de "Beendet, weil";
        adaptive_running: native_en "Running", native_de "Läuft", reuse_en "Running", reuse_de "Läuft";
        stop_converged: native_en "Target error reached", native_de "Zielfehler erreicht", reuse_en "Target error reached", reuse_de "Zielfehler erreicht";
        stop_max_iterations: native_en "Pass limit reached", native_de "Durchlaufgrenze erreicht", reuse_en "Pass limit reached", reuse_de "Durchlaufgrenze erreicht";
        stop_max_elements: native_en "Element budget reached", native_de "Elementbudget erreicht", reuse_en "Element budget reached", reuse_de "Elementbudget erreicht";
        stop_no_refinement: native_en "No element asks for refinement", native_de "Kein Element verlangt Verfeinerung", reuse_en "No element asks for refinement", reuse_de "Kein Element verlangt Verfeinerung";
        no_report: native_en "No mesh report yet. It appears once the model window has meshed the document.", native_de "Noch kein Netzbericht. Er erscheint, sobald das Modellfenster das Dokument vernetzt hat.", reuse_en "No mesh report yet. It appears once the model window has meshed the document.", reuse_de "Noch kein Netzbericht. Er erscheint, sobald das Modellfenster das Dokument vernetzt hat.";
        reports_hidden: native_en "More mesh reports not shown (panel limit)", native_de "Weitere Netzberichte nicht angezeigt (Fenstergrenze)", reuse_en "More mesh reports not shown (panel limit)", reuse_de "Weitere Netzberichte nicht angezeigt (Fenstergrenze)";
    }
}

/// 🇩🇪️ Label fields whose German spelling IS the English one: a symbol (`X`, `SSOR`), an international term (`Linear`, `Jacobi`) or a borrowed word (`Element`, `Radius`). Everything NOT named here must differ.
pub const FEM_MESH_LABELS_IDENTICAL_BY_DESIGN: &[&str] = &["order_linear", "kind_element", "coord_x", "coord_y", "coord_z", "size_radius", "precond_jacobi", "precond_ssor"];
//#endregion 🔖️Labels
