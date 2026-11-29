//! 🗣️ Sourcing curation app — the single `app_labels!` block plus the locale resolver every taxonomy node
//! reaches for. Deliberately ONE block for the whole app (never split per window): the macro's value is
//! that every locale combination is compile-checked in one place.


//#region 🔖️Labels
semio_ui_locale::app_labels! {
    /// 🗣️ Complete UI label set for the curation app; one field per label makes every locale combination compile-checked.
    pub struct SourcingLabels {
        window_pool: native_en "Pool", native_de "Pool", reuse_en "Pool", reuse_de "Pool";
        window_curated: native_en "Curated", native_de "Kuratiert", reuse_en "Curated", reuse_de "Kuratiert";
        window_preview: native_en "Preview", native_de "Vorschau", reuse_en "Preview", reuse_de "Vorschau";
        window_grid: native_en "Grid", native_de "Raster", reuse_en "Grid", reuse_de "Raster";
        grid_instance_display: native_en "Instance display", native_de "Instanzdarstellung", reuse_en "Instance display", reuse_de "Instanzdarstellung";
        grid_instance_display_line_behind: native_en "Line behind grid", native_de "Linie hinter Raster", reuse_en "Line behind grid", reuse_de "Linie hinter Raster";
        grid_instance_display_representative: native_en "Representative only", native_de "Nur Vertreter", reuse_en "Representative only", reuse_de "Nur Vertreter";
        grid_instance_display_representative_with_count: native_en "Representative and count", native_de "Vertreter und Anzahl", reuse_en "Representative and count", reuse_de "Vertreter und Anzahl";
        mode_curation: native_en "Curation", native_de "Kuratierung", reuse_en "Curation", reuse_de "Kuratierung";
        search: native_en "Search", native_de "Suchen", reuse_en "Search", reuse_de "Suchen";
        search_placeholder: native_en "Search…", native_de "Suchen…", reuse_en "Search…", reuse_de "Suchen…";
        minimum_availability: native_en "Minimum availability", native_de "Mindestverfügbarkeit", reuse_en "Minimum availability", reuse_de "Mindestverfügbarkeit";
        all_typologies: native_en "All Typologies", native_de "Alle Typologien", reuse_en "All Typologies", reuse_de "Alle Typologien";
        col_name: native_en "Name", native_de "Name", reuse_en "Name", reuse_de "Name";
        col_module: native_en "Module", native_de "Modul", reuse_en "Module", reuse_de "Modul";
        col_typology: native_en "Typology", native_de "Typologie", reuse_en "Typology", reuse_de "Typologie";
        col_availability: native_en "Availability", native_de "Verfügbarkeit", reuse_en "Availability", reuse_de "Verfügbarkeit";
        col_curated: native_en "Curated", native_de "Kuratiert", reuse_en "Curated", reuse_de "Kuratiert";
        col_count: native_en "Count", native_de "Anzahl", reuse_en "Count", reuse_de "Anzahl";
        col_actions: native_en "Actions", native_de "Aktionen", reuse_en "Actions", reuse_de "Aktionen";
        curate: native_en "Curate", native_de "Kuratieren", reuse_en "Curate", reuse_de "Kuratieren";
        curate_less: native_en "Curate One Less", native_de "Eine weniger kuratieren", reuse_en "Curate One Less", reuse_de "Eine weniger kuratieren";
        restock: native_en "Restock From Catalogue", native_de "Bestand aus Katalog", reuse_en "Restock From Catalogue", reuse_de "Bestand aus Katalog";
        remove: native_en "Remove", native_de "Entfernen", reuse_en "Remove", reuse_de "Entfernen";
        no_selection: native_en "No selection", native_de "Keine Auswahl", reuse_en "No selection", reuse_de "Keine Auswahl";
        stock: native_en "Stock", native_de "Bestand", reuse_en "Stock", reuse_de "Bestand";
        no_stock: native_en "No stock yet", native_de "Noch kein Bestand", reuse_en "No stock yet", reuse_de "Noch kein Bestand";
    }
}
//#endregion 🔖️Labels

//#region 🔖️Resolvers
pub fn sourcing_curation_labels(view_state: &semio_plugin::ViewModel) -> &'static SourcingLabels {
    semio_plugin::resolve_labels::<SourcingLabels>(view_state)
}
//#endregion 🔖️Resolvers

//#region 🧪️Tests

//#endregion 🧪️Tests
