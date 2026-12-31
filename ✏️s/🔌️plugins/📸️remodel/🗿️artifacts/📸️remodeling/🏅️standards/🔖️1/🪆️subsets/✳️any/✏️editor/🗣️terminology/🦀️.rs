//! 🗣️ Remodeling play app — the complete UI label set. ONE `app_labels!` block, never split (TEMPLATE §4).

use crate::editor::remodeling::guidance::{FRAMES_RECORDED, FRAME_BLURRED, FRAME_UNPLACED, FRAME_UNREADABLE};
use semio_ui_locale::app_labels;

app_labels! {
    /// 🗣️ Complete UI label set for the remodeling play app; one field per label makes every locale
    /// combination compile-checked. Native-only (no reuse-terminology variant): remodeling's domain nouns
    /// (video/reconstruction/mesh/vertices/triangles) do not map onto the Object/Vortex/Attraction
    /// reuse vocabulary. House convention: no umlauts in German strings (ae/oe/ue/ss).
    pub struct RemodelingLabels {
        model: native_en "Model", native_de "Modell", reuse_en "Model", reuse_de "Modell";
        capture: native_en "Capture", native_de "Aufnahme", reuse_en "Capture", reuse_de "Aufnahme";
        analyze: native_en "Analyze", native_de "Analyse", reuse_en "Analyze", reuse_de "Analyse";
        default_example: native_en "Default", native_de "Standard", reuse_en "Default", reuse_de "Standard";
        geometry_representation: native_en "Geometry", native_de "Geometrie", reuse_en "Geometry", reuse_de "Geometrie";
        reusable_components: native_en "Reusable components", native_de "Wiederverwendbare Bauteile", reuse_en "Reusable components", reuse_de "Wiederverwendbare Bauteile";
        reconstruction: native_en "Reconstruction", native_de "Rekonstruktion", reuse_en "Reconstruction", reuse_de "Rekonstruktion";
        error: native_en "error", native_de "Fehler", reuse_en "error", reuse_de "Fehler";
        import_model: native_en "Import model", native_de "Modell importieren", reuse_en "Import model", reuse_de "Modell importieren";
        export_model: native_en "Export as…", native_de "Exportieren als…", reuse_en "Export as…", reuse_de "Exportieren als…";
        import_document_done: native_en "Opened the document {name}.", native_de "Dokument „{name}“ geöffnet.", reuse_en "Opened the document {name}.", reuse_de "Dokument „{name}“ geöffnet.";
        import_mesh_done: native_en "Imported the mesh of {name}; materials, groups and scene structure are not kept.", native_de "Netz aus „{name}“ importiert; Materialien, Gruppen und Szenenstruktur werden nicht übernommen.", reuse_en "Imported the mesh of {name}; materials, groups and scene structure are not kept.", reuse_de "Netz aus „{name}“ importiert; Materialien, Gruppen und Szenenstruktur werden nicht übernommen.";
        import_points_done: native_en "Imported the points of {name}; point classes and intensities are not kept.", native_de "Punkte aus „{name}“ importiert; Punktklassen und Intensitäten werden nicht übernommen.", reuse_en "Imported the points of {name}; point classes and intensities are not kept.", reuse_de "Punkte aus „{name}“ importiert; Punktklassen und Intensitäten werden nicht übernommen.";
        import_skipped_entities: native_en "{name}: skipped entities without a surface: {entities}.", native_de "„{name}“: Objekte ohne Fläche übersprungen: {entities}.", reuse_en "{name}: skipped entities without a surface: {entities}.", reuse_de "„{name}“: Objekte ohne Fläche übersprungen: {entities}.";
        export_omitted: native_en "{name} does not hold: {parts}.", native_de "„{name}“ enthält nicht: {parts}.", reuse_en "{name} does not hold: {parts}.", reuse_de "„{name}“ enthält nicht: {parts}.";
        omitted_project: native_en "photos, cameras, control points, settings and reports", native_de "Fotos, Kameras, Passpunkte, Einstellungen und Berichte", reuse_en "photos, cameras, control points, settings and reports", reuse_de "Fotos, Kameras, Passpunkte, Einstellungen und Berichte";
        omitted_point_clouds: native_en "point clouds", native_de "Punktwolken", reuse_en "point clouds", reuse_de "Punktwolken";
        omitted_faces: native_en "triangles (only their corner points)", native_de "Dreiecke (nur deren Eckpunkte)", reuse_en "triangles (only their corner points)", reuse_de "Dreiecke (nur deren Eckpunkte)";
        omitted_texture: native_en "the colour texture", native_de "die Farbtextur", reuse_en "the colour texture", reuse_de "die Farbtextur";
        omitted_colours: native_en "vertex colours", native_de "Eckpunktfarben", reuse_en "vertex colours", reuse_de "Eckpunktfarben";
        omitted_geometry: native_en "the 3D geometry (the file is one picture of the mesh)", native_de "die 3D-Geometrie (die Datei ist ein Bild des Netzes)", reuse_en "the 3D geometry (the file is one picture of the mesh)", reuse_de "die 3D-Geometrie (die Datei ist ein Bild des Netzes)";
        exchange_unsupported: native_en "Cannot import {name}: unsupported file type.", native_de "„{name}“ kann nicht importiert werden: nicht unterstützter Dateityp.", reuse_en "Cannot import {name}: unsupported file type.", reuse_de "„{name}“ kann nicht importiert werden: nicht unterstützter Dateityp.";
        exchange_empty: native_en "There is nothing to exchange in this format: {reason}", native_de "In diesem Format gibt es nichts auszutauschen: {reason}", reuse_en "There is nothing to exchange in this format: {reason}", reuse_de "In diesem Format gibt es nichts auszutauschen: {reason}";
        exchange_unreadable: native_en "Cannot exchange {name}: {reason}", native_de "„{name}“ kann nicht ausgetauscht werden: {reason}", reuse_en "Cannot exchange {name}: {reason}", reuse_de "„{name}“ kann nicht ausgetauscht werden: {reason}";
        model_empty: native_en "{name} holds no triangles or points.", native_de "„{name}“ enthält weder Dreiecke noch Punkte.", reuse_en "{name} holds no triangles or points.", reuse_de "„{name}“ enthält weder Dreiecke noch Punkte.";
        model_too_large: native_en "{name} is larger than {limit} MiB. Reduce the model and import it again.", native_de "„{name}“ ist größer als {limit} MiB. Das Modell verkleinern und erneut importieren.", reuse_en "{name} is larger than {limit} MiB. Reduce the model and import it again.", reuse_de "„{name}“ ist größer als {limit} MiB. Das Modell verkleinern und erneut importieren.";
        model_too_many: native_en "{name} has more than {limit} vertices or triangles. Reduce the model and import it again.", native_de "„{name}“ hat mehr als {limit} Punkte oder Dreiecke. Das Modell vereinfachen und erneut importieren.", reuse_en "{name} has more than {limit} vertices or triangles. Reduce the model and import it again.", reuse_de "„{name}“ hat mehr als {limit} Punkte oder Dreiecke. Das Modell vereinfachen und erneut importieren.";
        model_size_notice: native_en "Size of {name}: {size} in the units of the file; nothing is converted, so a millimetre model is 1000 times a metre model.", native_de "Größe von „{name}“: {size} in den Einheiten der Datei; nichts wird umgerechnet, ein Millimetermodell ist also 1000-mal so groß wie ein Metermodell.", reuse_en "Size of {name}: {size} in the units of the file; nothing is converted, so a millimetre model is 1000 times a metre model.", reuse_de "Größe von „{name}“: {size} in den Einheiten der Datei; nichts wird umgerechnet, ein Millimetermodell ist also 1000-mal so groß wie ein Metermodell.";
        model_unit_stated: native_en "Size of {name}: {size} m. The file states its unit ({unit}).", native_de "Größe von „{name}“: {size} m. Die Datei nennt ihre Einheit ({unit}).", reuse_en "Size of {name}: {size} m. The file states its unit ({unit}).", reuse_de "Größe von „{name}“: {size} m. Die Datei nennt ihre Einheit ({unit}).";
        model_unit_assumed: native_en "Size of {name}: {size} m. The file states no unit, so it was read as {unit}. If that is wrong, set the scale in the Align panel.", native_de "Größe von „{name}“: {size} m. Die Datei nennt keine Einheit und wurde darum als {unit} gelesen. Falls das nicht stimmt, den Maßstab im Ausrichten-Panel setzen.", reuse_en "Size of {name}: {size} m. The file states no unit, so it was read as {unit}. If that is wrong, set the scale in the Align panel.", reuse_de "Größe von „{name}“: {size} m. Die Datei nennt keine Einheit und wurde darum als {unit} gelesen. Falls das nicht stimmt, den Maßstab im Ausrichten-Panel setzen.";
        invalid_import: native_en "Cannot import {name}: unsupported or corrupt image or video data.", native_de "„{name}“ kann nicht importiert werden: nicht unterstützte oder beschädigte Bild- oder Videodaten.", reuse_en "Cannot import {name}: unsupported or corrupt image or video data.", reuse_de "„{name}“ kann nicht importiert werden: nicht unterstützte oder beschädigte Bild- oder Videodaten.";
        import_reduced: native_en "{name} was reduced from {from} to {to} pixels. The setting Parameters › Ingest › downscale long edge chooses the size; larger photos of this import are reduced the same way.", native_de "„{name}“ wurde von {from} auf {to} Pixel verkleinert. Die Einstellung Parameter › Aufnahme › Verkleinerung lange Kante bestimmt die Grösse; grössere Fotos dieses Imports werden ebenso verkleinert.", reuse_en "{name} was reduced from {from} to {to} pixels. The setting Parameters › Ingest › downscale long edge chooses the size; larger photos of this import are reduced the same way.", reuse_de "„{name}“ wurde von {from} auf {to} Pixel verkleinert. Die Einstellung Parameter › Aufnahme › Verkleinerung lange Kante bestimmt die Grösse; grössere Fotos dieses Imports werden ebenso verkleinert.";
        import_camera_differs: native_en "{name} was taken with another lens, zoom or orientation; it gets its own camera.", native_de "{name} wurde mit anderem Objektiv, Zoom oder Format aufgenommen und erhält eine eigene Kamera.", reuse_en "{name} was taken with another lens, zoom or orientation; it gets its own camera.", reuse_de "{name} wurde mit anderem Objektiv, Zoom oder Format aufgenommen und erhält eine eigene Kamera.";
        import_matched: native_en "Matched: {posed} camera poses, {depth} depth maps, {masks} masks, {geo} GPS positions.", native_de "Zugeordnet: {posed} Kameraposen, {depth} Tiefenbilder, {masks} Masken, {geo} GPS-Positionen.", reuse_en "Matched: {posed} camera poses, {depth} depth maps, {masks} masks, {geo} GPS positions.", reuse_de "Zugeordnet: {posed} Kameraposen, {depth} Tiefenbilder, {masks} Masken, {geo} GPS-Positionen.";
        import_unmatched: native_en "Without a matching photo: {names}", native_de "Ohne passendes Foto: {names}", reuse_en "Without a matching photo: {names}", reuse_de "Ohne passendes Foto: {names}";
        import_unsupported_format: native_en "{name} is a {format} file, which cannot be read. Convert it to JPEG or PNG.", native_de "„{name}“ ist eine {format}-Datei und kann nicht gelesen werden. Bitte in JPEG oder PNG umwandeln.", reuse_en "{name} is a {format} file, which cannot be read. Convert it to JPEG or PNG.", reuse_de "„{name}“ ist eine {format}-Datei und kann nicht gelesen werden. Bitte in JPEG oder PNG umwandeln.";
        import_file_refused: native_en "Cannot read {name}: {detail}", native_de "„{name}“ kann nicht gelesen werden: {detail}", reuse_en "Cannot read {name}: {detail}", reuse_de "„{name}“ kann nicht gelesen werden: {detail}";
        stream_capture: native_en "{posed} of {frames} with pose · depth {depth} · masks {masks} · GPS {geo}", native_de "{posed} von {frames} mit Pose · Tiefe {depth} · Masken {masks} · GPS {geo}", reuse_en "{posed} of {frames} with pose · depth {depth} · masks {masks} · GPS {geo}", reuse_de "{posed} von {frames} mit Pose · Tiefe {depth} · Masken {masks} · GPS {geo}";
        capture_data: native_en "Capture data", native_de "Aufnahmedaten", reuse_en "Capture data", reuse_de "Aufnahmedaten";
        import_photos: native_en "Import photos", native_de "Fotos importieren", reuse_en "Import photos", reuse_de "Fotos importieren";
        import_video: native_en "Import video", native_de "Video importieren", reuse_en "Import video", reuse_de "Video importieren";
        focal_from_camera: native_en "focal length {pixels} px (from the camera)", native_de "Brennweite {pixels} px (aus der Kamera)", reuse_en "focal length {pixels} px (from the camera)", reuse_de "Brennweite {pixels} px (aus der Kamera)";
        focal_guessed: native_en "Focal length estimated from the image size", native_de "Brennweite aus der Bildgroesse geschaetzt", reuse_en "Focal length estimated from the image size", reuse_de "Brennweite aus der Bildgroesse geschaetzt";
        video_unreadable: native_en "Cannot read the video {name}: {detail}", native_de "Das Video „{name}“ kann nicht gelesen werden: {detail}", reuse_en "Cannot read the video {name}: {detail}", reuse_de "Das Video „{name}“ kann nicht gelesen werden: {detail}";
        video_codec_unsupported: native_en "Unsupported video codec in {name}: {detail}", native_de "Nicht unterstützter Videocodec in „{name}“: {detail}", reuse_en "Unsupported video codec in {name}: {detail}", reuse_de "Nicht unterstützter Videocodec in „{name}“: {detail}";
        video_undecodable: native_en "Cannot import {name}: none of its frames could be decoded.", native_de "„{name}“ kann nicht importiert werden: Kein Bild konnte dekodiert werden.", reuse_en "Cannot import {name}: none of its frames could be decoded.", reuse_de "„{name}“ kann nicht importiert werden: Kein Bild konnte dekodiert werden.";
        video_frames_spread: native_en "{kept} frames are spread over the whole video {name}: the frame limit is reached, the sampling step would keep {eligible}.", native_de "{kept} Bilder werden über das gesamte Video „{name}“ verteilt: Das Bildlimit ist erreicht, die Abtastschrittweite ergäbe {eligible}.", reuse_en "{kept} frames are spread over the whole video {name}: the frame limit is reached, the sampling step would keep {eligible}.", reuse_de "{kept} Bilder werden über das gesamte Video „{name}“ verteilt: Das Bildlimit ist erreicht, die Abtastschrittweite ergäbe {eligible}.";
        video_frames_skipped: native_en "{skipped} of {total} frames of {name} could not be decoded and were skipped.", native_de "{skipped} von {total} Bildern aus „{name}“ konnten nicht dekodiert werden und wurden übersprungen.", reuse_en "{skipped} of {total} frames of {name} could not be decoded and were skipped.", reuse_de "{skipped} von {total} Bildern aus „{name}“ konnten nicht dekodiert werden und wurden übersprungen.";
        status: native_en "Status", native_de "Status", reuse_en "Status", reuse_de "Status";
        running: native_en "Running", native_de "Läuft", reuse_en "Running", reuse_de "Läuft";
        idle: native_en "Idle", native_de "Leerlauf", reuse_en "Idle", reuse_de "Leerlauf";
        utility: native_en "Utility", native_de "Werkzeug", reuse_en "Utility", reuse_de "Werkzeug";
        mesh: native_en "Mesh", native_de "Netz", reuse_en "Mesh", reuse_de "Netz";
        vertices: native_en "vertices", native_de "Vertices", reuse_en "vertices", reuse_de "Vertices";
        triangles: native_en "triangles", native_de "Dreiecke", reuse_en "triangles", reuse_de "Dreiecke";
        streams: native_en "Streams", native_de "Datenströme", reuse_en "Streams", reuse_de "Datenströme";
        no_streams: native_en "No photos or video imported yet", native_de "Noch keine Fotos und kein Video importiert", reuse_en "No photos or video imported yet", reuse_de "Noch keine Fotos und kein Video importiert";
        media_formats: native_en "Photos (PNG, JPEG), video (MP4, MOV) or a model (GLB, OBJ, STL, PLY, LAS, DWG, DXF, JSON)", native_de "Fotos (PNG, JPEG), Video (MP4, MOV) oder ein Modell (GLB, OBJ, STL, PLY, LAS, DWG, DXF, JSON)", reuse_en "Photos (PNG, JPEG), video (MP4, MOV) or a model (GLB, OBJ, STL, PLY, LAS, DWG, DXF, JSON)", reuse_de "Fotos (PNG, JPEG), Video (MP4, MOV) oder ein Modell (GLB, OBJ, STL, PLY, LAS, DWG, DXF, JSON)";
        photos_one: native_en "{count} photo", native_de "{count} Foto", reuse_en "{count} photo", reuse_de "{count} Foto";
        photos_other: native_en "{count} photos", native_de "{count} Fotos", reuse_en "{count} photos", reuse_de "{count} Fotos";
        frames_one: native_en "{count} frame", native_de "{count} Bild", reuse_en "{count} frame", reuse_de "{count} Bild";
        frames_other: native_en "{count} frames", native_de "{count} Bilder", reuse_en "{count} frames", reuse_de "{count} Bilder";
        photos_section: native_en "Photos", native_de "Fotos", reuse_en "Photos", reuse_de "Fotos";
        photo_used: native_en "Used in the model", native_de "Im Modell verwendet", reuse_en "Used in the model", reuse_de "Im Modell verwendet";
        photo_new: native_en "Not reconstructed yet", native_de "Noch nicht rekonstruiert", reuse_en "Not reconstructed yet", reuse_de "Noch nicht rekonstruiert";
        photo_excluded: native_en "Excluded from the next run", native_de "Beim nächsten Lauf ausgelassen", reuse_en "Excluded from the next run", reuse_de "Beim nächsten Lauf ausgelassen";
        photo_blurred: native_en "Rejected: blurred", native_de "Abgelehnt: unscharf", reuse_en "Rejected: blurred", reuse_de "Abgelehnt: unscharf";
        photo_unreadable: native_en "Rejected: cannot be read", native_de "Abgelehnt: nicht lesbar", reuse_en "Rejected: cannot be read", reuse_de "Abgelehnt: nicht lesbar";
        photo_unplaced: native_en "Rejected: no camera position found", native_de "Abgelehnt: keine Kameraposition gefunden", reuse_en "Rejected: no camera position found", reuse_de "Abgelehnt: keine Kameraposition gefunden";
        photo_exclude: native_en "Exclude", native_de "Ausschließen", reuse_en "Exclude", reuse_de "Ausschließen";
        photo_include: native_en "Include", native_de "Einschließen", reuse_en "Include", reuse_de "Einschließen";
        photo_numbered: native_en "Photo {number}", native_de "Foto {number}", reuse_en "Photo {number}", reuse_de "Foto {number}";
        photo_remove: native_en "Remove", native_de "Entfernen", reuse_en "Remove", reuse_de "Entfernen";
        decimal_mark: native_en ".", native_de ",", reuse_en ".", reuse_de ",";
        import_skipped: native_en "{skipped} of {total} files were not imported (first: {name}): unsupported or corrupt image or video data.", native_de "{skipped} von {total} Dateien wurden nicht importiert (zuerst: {name}): nicht unterstützte oder beschädigte Bild- oder Videodaten.", reuse_en "{skipped} of {total} files were not imported (first: {name}): unsupported or corrupt image or video data.", reuse_de "{skipped} von {total} Dateien wurden nicht importiert (zuerst: {name}): nicht unterstützte oder beschädigte Bild- oder Videodaten.";
        frames: native_en "frames", native_de "Bilder", reuse_en "frames", reuse_de "Bilder";
        sync_offset: native_en "sync offset", native_de "Sync-Versatz", reuse_en "sync offset", reuse_de "Sync-Versatz";
        sparse_cloud: native_en "Sparse point cloud", native_de "Dünne Punktwolke", reuse_en "Sparse point cloud", reuse_de "Dünne Punktwolke";
        dense_cloud: native_en "Dense point cloud", native_de "Dichte Punktwolke", reuse_en "Dense point cloud", reuse_de "Dichte Punktwolke";
        results_none: native_en "none", native_de "keine", reuse_en "none", reuse_de "keine";
        trajectory: native_en "Trajectory", native_de "Trajektorie", reuse_en "Trajectory", reuse_de "Trajektorie";
        poses: native_en "poses", native_de "Posen", reuse_en "poses", reuse_de "Posen";
        geo_products: native_en "Geo products", native_de "Geo-Produkte", reuse_en "Geo products", reuse_de "Geo-Produkte";
        available: native_en "available", native_de "verfügbar", reuse_en "available", reuse_de "verfügbar";
        params_ingest: native_en "Ingest", native_de "Ingest", reuse_en "Ingest", reuse_de "Ingest";
        params_feature: native_en "Feature", native_de "Merkmale", reuse_en "Feature", reuse_de "Merkmale";
        params_matching: native_en "Matching", native_de "Zuordnung", reuse_en "Matching", reuse_de "Zuordnung";
        params_sfm: native_en "SfM", native_de "SfM", reuse_en "SfM", reuse_de "SfM";
        params_dense: native_en "Dense", native_de "Dichte Punktwolke", reuse_en "Dense", reuse_de "Dichte Punktwolke";
        params_mesh: native_en "Mesh", native_de "Netz", reuse_en "Mesh", reuse_de "Netz";
        params_motion: native_en "Motion", native_de "Bewegung", reuse_en "Motion", reuse_de "Bewegung";
        params_geo: native_en "Geo", native_de "Geo", reuse_en "Geo", reuse_de "Geo";
        stride_short: native_en "stride", native_de "Schrittweite", reuse_en "stride", reuse_de "Schrittweite";
        max_short: native_en "max", native_de "max", reuse_en "max", reuse_de "max";
        downscale_short: native_en "downscale", native_de "Verkleinerung", reuse_en "downscale", reuse_de "Verkleinerung";
        target_short: native_en "target", native_de "Ziel", reuse_en "target", reuse_de "Ziel";
        octaves_short: native_en "octaves", native_de "Oktaven", reuse_en "octaves", reuse_de "Oktaven";
        ratio_short: native_en "ratio", native_de "Verhältnis", reuse_en "ratio", reuse_de "Verhältnis";
        window_short: native_en "window", native_de "Fenster", reuse_en "window", reuse_de "Fenster";
        ransac_short: native_en "ransac", native_de "Ransac", reuse_en "ransac", reuse_de "Ransac";
        min_track_short: native_en "min track", native_de "min. Spur", reuse_en "min track", reuse_de "min. Spur";
        ba_short: native_en "ba", native_de "BA", reuse_en "ba", reuse_de "BA";
        voxel_short: native_en "voxel", native_de "Voxel", reuse_en "voxel", reuse_de "Voxel";
        enabled: native_en "enabled", native_de "aktiviert", reuse_en "enabled", reuse_de "aktiviert";
        disabled: native_en "disabled", native_de "deaktiviert", reuse_en "disabled", reuse_de "deaktiviert";
        cameras_calibrated: native_en "Cameras with intrinsics", native_de "Kameras mit Intrinsik", reuse_en "Cameras with intrinsics", reuse_de "Kameras mit Intrinsik";
        measured_lenses: native_en "Lenses measured by the reconstruction", native_de "Von der Rekonstruktion gemessene Objektive", reuse_en "Lenses measured by the reconstruction", reuse_de "Von der Rekonstruktion gemessene Objektive";
        rig_extrinsics: native_en "Rig extrinsics", native_de "Rig-Extrinsik", reuse_en "Rig extrinsics", reuse_de "Rig-Extrinsik";
        cameras: native_en "Cameras", native_de "Kameras", reuse_en "Cameras", reuse_de "Kameras";
        gcps: native_en "Ground control points", native_de "Passpunkte", reuse_en "Ground control points", reuse_de "Passpunkte";
        tracks: native_en "Motion tracks", native_de "Bewegungsspuren", reuse_en "Motion tracks", reuse_de "Bewegungsspuren";
        tracks_none: native_en "No motion tracks", native_de "Keine Bewegungsspuren", reuse_en "No motion tracks", reuse_de "Keine Bewegungsspuren";
        track_static: native_en "static", native_de "ruhend", reuse_en "static", reuse_de "ruhend";
        track_moving: native_en "moving", native_de "bewegt", reuse_en "moving", reuse_de "bewegt";
        qc_none: native_en "No quality report yet", native_de "Noch kein Qualitätsbericht", reuse_en "No quality report yet", reuse_de "Noch kein Qualitätsbericht";
        qc_reprojection: native_en "Mean reprojection error", native_de "Mittlerer Reprojektionsfehler", reuse_en "Mean reprojection error", reuse_de "Mittlerer Reprojektionsfehler";
        qc_track_length: native_en "Mean track length", native_de "Mittlere Spurlänge", reuse_en "Mean track length", reuse_de "Mittlere Spurlänge";
        qc_registered_ratio: native_en "Registered frame ratio", native_de "Anteil registrierter Bilder", reuse_en "Registered frame ratio", reuse_de "Anteil registrierter Bilder";
        qc_dense_coverage: native_en "Dense coverage ratio", native_de "Abdeckung der dichten Punktwolke", reuse_en "Dense coverage ratio", reuse_de "Abdeckung der dichten Punktwolke";
        qc_gcp_rmse: native_en "GCP checkpoint RMSE", native_de "Passpunkt-Kontroll-RMSE", reuse_en "GCP checkpoint RMSE", reuse_de "Passpunkt-Kontroll-RMSE";
        qc_watertight: native_en "Watertight", native_de "Wasserdicht", reuse_en "Watertight", reuse_de "Wasserdicht";
        qc_boundary_edges: native_en "Boundary edges", native_de "Ränder", reuse_en "Boundary edges", reuse_de "Ränder";
        qc_components: native_en "Connected components", native_de "Zusammenhangskomponenten", reuse_en "Connected components", reuse_de "Zusammenhangskomponenten";
        qc_euler: native_en "Euler characteristic", native_de "Euler-Charakteristik", reuse_en "Euler characteristic", reuse_de "Euler-Charakteristik";
        qc_genus: native_en "Genus", native_de "Genus", reuse_en "Genus", reuse_de "Genus";
        qc_closed_fallback: native_en "Closed via fallback", native_de "Über Fallback geschlossen", reuse_en "Closed via fallback", reuse_de "Über Fallback geschlossen";
        qc_filled_area: native_en "Filled area (never observed)", native_de "Ergänzte Fläche (nie beobachtet)", reuse_en "Filled area (never observed)", reuse_de "Ergänzte Fläche (nie beobachtet)";
        qc_filled_area_warning: native_en "A large part of the surface was filled in to close it and is shown in neutral gray.", native_de "Ein grosser Teil der Oberfläche wurde zum Schliessen ergänzt und wird neutralgrau angezeigt.", reuse_en "A large part of the surface was filled in to close it and is shown in neutral gray.", reuse_de "Ein grosser Teil der Oberfläche wurde zum Schliessen ergänzt und wird neutralgrau angezeigt.";
        qc_yes: native_en "Yes", native_de "Ja", reuse_en "Yes", reuse_de "Ja";
        qc_no: native_en "No", native_de "Nein", reuse_en "No", reuse_de "Nein";
        qc_warning_mesh_not_watertight: native_en "The mesh is not watertight.", native_de "Das Netz ist nicht wasserdicht.", reuse_en "The mesh is not watertight.", reuse_de "Das Netz ist nicht wasserdicht.";
        qc_warning_gcp_rmse_missing: native_en "Ground control points are set, but their checkpoint error is not computed yet.", native_de "Passpunkte sind gesetzt, ihr Kontrollpunktfehler ist aber noch nicht berechnet.", reuse_en "Ground control points are set, but their checkpoint error is not computed yet.", reuse_de "Passpunkte sind gesetzt, ihr Kontrollpunktfehler ist aber noch nicht berechnet.";
        qc_export: native_en "Export QC Report", native_de "QC-Bericht exportieren", reuse_en "Export QC Report", reuse_de "QC-Bericht exportieren";
        qc_report_missing: native_en "No quality report yet. Run a reconstruction first.", native_de "Noch kein Qualitätsbericht. Zuerst eine Rekonstruktion starten.", reuse_en "No quality report yet. Run a reconstruction first.", reuse_de "Noch kein Qualitätsbericht. Zuerst eine Rekonstruktion starten.";
        qc_report_saved: native_en "Exported “remodeling-qc-report.json”.", native_de "„remodeling-qc-report.json“ exportiert.", reuse_en "Exported “remodeling-qc-report.json”.", reuse_de "„remodeling-qc-report.json“ exportiert.";
        qc_report_unwritable: native_en "The quality report could not be written.", native_de "Der Qualitätsbericht konnte nicht geschrieben werden.", reuse_en "The quality report could not be written.", reuse_de "Der Qualitätsbericht konnte nicht geschrieben werden.";
        panel_media: native_en "Media", native_de "Medien", reuse_en "Media", reuse_de "Medien";
        panel_results: native_en "Results", native_de "Ergebnisse", reuse_en "Results", reuse_de "Ergebnisse";
        panel_parameters: native_en "Parameters", native_de "Parameter", reuse_en "Parameters", reuse_de "Parameter";
        panel_calibration: native_en "Calibration", native_de "Kalibrierung", reuse_en "Calibration", reuse_de "Kalibrierung";
        panel_tracks: native_en "Tracks", native_de "Spuren", reuse_en "Tracks", reuse_de "Spuren";
        panel_qc: native_en "Quality", native_de "Qualität", reuse_en "Quality", reuse_de "Qualität";
        window_frames: native_en "Frames", native_de "Bilder", reuse_en "Frames", reuse_de "Bilder";
        window_report: native_en "Report", native_de "Bericht", reuse_en "Report", reuse_de "Bericht";
        frame_stream: native_en "Stream", native_de "Datenstrom", reuse_en "Stream", reuse_de "Datenstrom";
        frame_index: native_en "Frame", native_de "Bild", reuse_en "Frame", reuse_de "Bild";
        play: native_en "Play", native_de "Abspielen", reuse_en "Play", reuse_de "Abspielen";
        pause: native_en "Pause", native_de "Anhalten", reuse_en "Pause", reuse_de "Anhalten";
        current_frame: native_en "Current frame", native_de "Aktuelles Bild", reuse_en "Current frame", reuse_de "Aktuelles Bild";
        speed_units: native_en "units/s", native_de "Einheiten/s", reuse_en "units/s", reuse_de "Einheiten/s";
        speed_metres: native_en "m/s", native_de "m/s", reuse_en "m/s", reuse_de "m/s";
        mean_speed: native_en "Mean speed", native_de "Mittlere Geschwindigkeit", reuse_en "Mean speed", reuse_de "Mittlere Geschwindigkeit";
        report_table: native_en "Report table", native_de "Berichtstabelle", reuse_en "Report table", reuse_de "Berichtstabelle";
        report_frames: native_en "Frames", native_de "Bilder", reuse_en "Frames", reuse_de "Bilder";
        report_cameras: native_en "Cameras", native_de "Kameras", reuse_en "Cameras", reuse_de "Kameras";
        report_tracks: native_en "Tracks", native_de "Spuren", reuse_en "Tracks", reuse_de "Spuren";
        report_gcps: native_en "Ground control points", native_de "Passpunkte", reuse_en "Ground control points", reuse_de "Passpunkte";
        report_quality: native_en "Quality", native_de "Qualität", reuse_en "Quality", reuse_de "Qualität";
        report_check: native_en "Measure", native_de "Messgrösse", reuse_en "Measure", reuse_de "Messgrösse";
        report_value: native_en "Value", native_de "Wert", reuse_en "Value", reuse_de "Wert";
        report_reprojection: native_en "Reprojection error (RMS)", native_de "Reprojektionsfehler (RMS)", reuse_en "Reprojection error (RMS)", reuse_de "Reprojektionsfehler (RMS)";
        report_placed: native_en "Photos placed", native_de "Platzierte Fotos", reuse_en "Photos placed", reuse_de "Platzierte Fotos";
        report_track_length: native_en "Photos per 3D point", native_de "Fotos pro 3D-Punkt", reuse_en "Photos per 3D point", reuse_de "Fotos pro 3D-Punkt";
        report_gcp_error: native_en "Control point error", native_de "Passpunktfehler", reuse_en "Control point error", reuse_de "Passpunktfehler";
        report_warning: native_en "Warning", native_de "Warnung", reuse_en "Warning", reuse_de "Warnung";
        report_quality_empty: native_en "After a reconstruction this table shows how exact the model is and how many photos were placed. Import photos or a video, then start the Reconstruction tool.", native_de "Nach einer Rekonstruktion zeigt diese Tabelle, wie genau das Modell ist und wie viele Fotos platziert wurden. Fotos oder ein Video importieren und dann das Werkzeug Rekonstruktion starten.", reuse_en "After a reconstruction this table shows how exact the model is and how many photos were placed. Import photos or a video, then start the Reconstruction tool.", reuse_de "Nach einer Rekonstruktion zeigt diese Tabelle, wie genau das Modell ist und wie viele Fotos platziert wurden. Fotos oder ein Video importieren und dann das Werkzeug Rekonstruktion starten.";
        run_ready: native_en "Reconstruction finished. The model is ready to review.", native_de "Rekonstruktion abgeschlossen. Das Modell kann geprüft werden.", reuse_en "Reconstruction finished. The model is ready to review.", reuse_de "Rekonstruktion abgeschlossen. Das Modell kann geprüft werden.";
        run_ready_partly: native_en "Reconstruction finished: {placed} of {photos} photos could be placed.", native_de "Rekonstruktion abgeschlossen: {placed} von {photos} Fotos konnten platziert werden.", reuse_en "Reconstruction finished: {placed} of {photos} photos could be placed.", reuse_de "Rekonstruktion abgeschlossen: {placed} von {photos} Fotos konnten platziert werden.";
        run_failed: native_en "Reconstruction failed. The run panel shows why.", native_de "Rekonstruktion fehlgeschlagen. Der Grund steht bei den Angaben zum Lauf.", reuse_en "Reconstruction failed. The run panel shows why.", reuse_de "Rekonstruktion fehlgeschlagen. Der Grund steht bei den Angaben zum Lauf.";
        run_failed_partly: native_en "Reconstruction failed: {placed} of {photos} photos could be placed. The run panel shows why.", native_de "Rekonstruktion fehlgeschlagen: {placed} von {photos} Fotos konnten platziert werden. Der Grund steht bei den Angaben zum Lauf.", reuse_en "Reconstruction failed: {placed} of {photos} photos could be placed. The run panel shows why.", reuse_de "Rekonstruktion fehlgeschlagen: {placed} von {photos} Fotos konnten platziert werden. Der Grund steht bei den Angaben zum Lauf.";
        column_index: native_en "Index", native_de "Nummer", reuse_en "Index", reuse_de "Nummer";
        column_timestamp: native_en "Timestamp (ms)", native_de "Zeitpunkt (ms)", reuse_en "Timestamp (ms)", reuse_de "Zeitpunkt (ms)";
        column_asset: native_en "Asset", native_de "Datei", reuse_en "Asset", reuse_de "Datei";
        column_length: native_en "Length", native_de "Länge", reuse_en "Length", reuse_de "Länge";
        column_class: native_en "Class", native_de "Klasse", reuse_en "Class", reuse_de "Klasse";
        column_observations: native_en "Observations", native_de "Beobachtungen", reuse_en "Observations", reuse_de "Beobachtungen";
        layers: native_en "Layers", native_de "Ebenen", reuse_en "Layers", reuse_de "Ebenen";
        layer_mesh: native_en "Mesh", native_de "Netz", reuse_en "Mesh", reuse_de "Netz";
        layer_dense: native_en "Dense cloud", native_de "Dichte Punktwolke", reuse_en "Dense cloud", reuse_de "Dichte Punktwolke";
        layer_sparse: native_en "Sparse cloud", native_de "Dünne Punktwolke", reuse_en "Sparse cloud", reuse_de "Dünne Punktwolke";
        layer_cameras: native_en "Cameras", native_de "Kameras", reuse_en "Cameras", reuse_de "Kameras";
        layer_photos: native_en "Photos", native_de "Fotos", reuse_en "Photos", reuse_de "Fotos";
        layer_motion: native_en "Motion", native_de "Bewegung", reuse_en "Motion", reuse_de "Bewegung";
        layer_gcps: native_en "GCPs", native_de "Passpunkte", reuse_en "GCPs", reuse_de "Passpunkte";
        display_mode: native_en "Display", native_de "Darstellung", reuse_en "Display", reuse_de "Darstellung";
        display_solid: native_en "Solid", native_de "Massiv", reuse_en "Solid", reuse_de "Massiv";
        display_wireframe: native_en "Wireframe", native_de "Drahtgitter", reuse_en "Wireframe", reuse_de "Drahtgitter";
        display_textured: native_en "Textured", native_de "Texturiert", reuse_en "Textured", reuse_de "Texturiert";
        display_normals: native_en "Normals", native_de "Normalen", reuse_en "Normals", reuse_de "Normalen";
        camera_previous: native_en "Previous camera", native_de "Vorherige Kamera", reuse_en "Previous camera", reuse_de "Vorherige Kamera";
        camera_next: native_en "Next camera", native_de "Nächste Kamera", reuse_en "Next camera", reuse_de "Nächste Kamera";
        camera_view: native_en "View from camera", native_de "Aus der Kamera ansehen", reuse_en "View from camera", reuse_de "Aus der Kamera ansehen";
    }
}

/// 🌐️ Resolves the label set for the config's current BCP-47 locale tag.
pub fn remodeling_labels(view_state: &semio_plugin::ViewModel) -> &'static RemodelingLabels {
    semio_plugin::resolve_labels::<RemodelingLabels>(view_state)
}

impl RemodelingLabels {
    /// ⚠️ A quality report warning in this language; a code without a label is shown as it is, and a note about single
    /// pictures is none, because the advice names those pictures.
    pub fn qc_warning<'a>(&self, code: &'a str) -> Option<&'a str> {
        let note = [FRAME_BLURRED, FRAME_UNREADABLE, FRAME_UNPLACED].iter().any(|note| code.strip_prefix(note).is_some_and(|rest| rest.starts_with(':')));
        (!note && code != FRAMES_RECORDED).then(|| match code {
            "mesh-not-watertight" => self.qc_warning_mesh_not_watertight.as_str(),
            "gcp-checkpoint-rmse-missing" => self.qc_warning_gcp_rmse_missing.as_str(),
            code => code,
        })
    }

    /// 📣️ The notice of an ended reconstruction run; the counts are named when not every photo was placed.
    pub fn run_notice(&self, failed: bool, counts: Option<(u64, u64)>) -> String {
        match counts.filter(|(placed, photos)| placed < photos) {
            Some((placed, photos)) => {
                let label = if failed { &self.run_failed_partly } else { &self.run_ready_partly };
                label.fill(&[("placed", &placed.to_string()), ("photos", &photos.to_string())]).into_string()
            }
            None => if failed { &self.run_failed } else { &self.run_ready }.as_str().to_string(),
        }
    }

    /// ☑️ A quality report truth value in this language.
    pub fn qc_truth(&self, value: bool) -> &str {
        if value { self.qc_yes.as_str() } else { self.qc_no.as_str() }
    }
}
