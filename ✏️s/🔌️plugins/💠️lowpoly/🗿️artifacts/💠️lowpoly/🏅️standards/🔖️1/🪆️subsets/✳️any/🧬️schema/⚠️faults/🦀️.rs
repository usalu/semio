//! ⚠️ The one fault vocabulary of the lowpoly artifact: every refusal the editor, engine and io raise, with its stable
//! code and its localised notice naming cause and remedy (English, German). See [`semio_plugin::Fault`].

use semio_framework_3d::mesh::operations::MeshFault;
use semio_plugin::{Fault, FaultCode, FaultOrigin};
use semio_ui_locale::LocalizedLabel;

macro_rules! lowpoly_faults {
    ($($variant:ident => $code:literal, $en:literal, $de:literal;)* @mesh { $($mesh:ident => $mesh_variant:ident, $mesh_code:literal;)* }) => {
        /// 🚫️ Why a lowpoly action was refused.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum LowpolyFaultKind { $($variant,)* $($mesh_variant,)* }

        impl LowpolyFaultKind {
            pub const ALL: &'static [Self] = &[$(Self::$variant,)* $(Self::$mesh_variant,)*];

            pub const fn code(self) -> &'static str {
                match self { $(Self::$variant => $code,)* $(Self::$mesh_variant => $mesh_code,)* }
            }

            pub const fn text(self) -> (&'static str, &'static str) {
                match self { $(Self::$variant => ($en, $de),)* $(Self::$mesh_variant => MeshFault::$mesh.message(),)* }
            }
        }

        impl LowpolyFaultKind {
            /// 🧱️ The notice of a refused mesh operation.
            pub const fn of_mesh(fault: MeshFault) -> Self {
                match fault { $(MeshFault::$mesh => Self::$mesh_variant,)* }
            }
        }
    };
}

lowpoly_faults! {
    ObjectMissing => "lowpoly.object.missing", "The object no longer exists. Select another object and try again.", "Das Objekt existiert nicht mehr. Wählen Sie ein anderes Objekt und versuchen Sie es erneut.";
    ObjectNoneActive => "lowpoly.object.none-active", "There is no object to work on. Add a primitive or import a mesh first.", "Es gibt kein Objekt zum Bearbeiten. Fügen Sie zuerst einen Grundkörper hinzu oder importieren Sie ein Netz.";
    LayerMissing => "lowpoly.paint.layer-missing", "The paint layer no longer exists. Select another layer and try again.", "Die Malebene existiert nicht mehr. Wählen Sie eine andere Ebene und versuchen Sie es erneut.";
    ColorInvalid => "lowpoly.paint.color-invalid", "This is not a colour. Enter a hex code such as #ff8000.", "Das ist keine Farbe. Geben Sie einen Hexcode wie #ff8000 ein.";
    TextureSizeInvalid => "lowpoly.paint.texture-size", "This texture size is not offered. Choose 64, 128, 256, 512 or 1024.", "Diese Texturgröße wird nicht angeboten. Wählen Sie 64, 128, 256, 512 oder 1024.";
    InvalidTexture => "lowpoly.paint.invalid-texture", "The paint layer must be empty or contain a whole RGBA square of the object’s texture side (16, 32, 64, 128, 256, 512 or 1024). Remove the layer and add a new one.", "Die Malebene muss leer sein oder ein ganzes RGBA-Quadrat in der Texturkante des Objekts (16, 32, 64, 128, 256, 512 oder 1024) enthalten. Entfernen Sie die Ebene und legen Sie eine neue an.";
    LayerLast => "lowpoly.paint.last-layer", "The last paint layer stays. Clear it instead.", "Die letzte Malebene bleibt. Leeren Sie sie stattdessen.";
    LayerNoneBelow => "lowpoly.paint.no-layer-below", "There is no layer below to merge into. Choose a higher layer.", "Darunter liegt keine Ebene. Wählen Sie eine höhere Ebene.";
    LayerValueInvalid => "lowpoly.paint.layer-value", "This layer setting is not usable. Choose a name, position, opacity or blend mode within the offered values.", "Diese Ebeneneinstellung ist unbrauchbar. Wählen Sie Name, Position, Deckkraft oder Mischmodus aus den angebotenen Werten.";
    BrushInvalid => "lowpoly.paint.brush-invalid", "The brush settings are not usable. Choose a size, hardness and opacity within their ranges.", "Die Pinseleinstellungen sind unbrauchbar. Wählen Sie Größe, Härte und Deckkraft innerhalb der erlaubten Bereiche.";
    PointInvalid => "lowpoly.paint.point-invalid", "The pointer position is not a usable number. Move the pointer back over the surface and try again.", "Die Zeigerposition ist keine brauchbare Zahl. Bewegen Sie den Zeiger zurück auf die Fläche und versuchen Sie es erneut.";
    GestureRefused => "lowpoly.gesture.refused", "The tool could not continue the gesture. Release the pointer and start again.", "Das Werkzeug konnte die Geste nicht fortsetzen. Lassen Sie den Zeiger los und beginnen Sie erneut.";
    GestureStale => "lowpoly.gesture.stale", "The document changed while you were working, so the unfinished gesture was discarded. Start it again.", "Das Dokument wurde während der Arbeit geändert, die unfertige Geste wurde verworfen. Beginnen Sie erneut.";
    MeshMissing => "lowpoly.mesh.missing", "The object has no mesh. Undo the last change or delete the object.", "Das Objekt hat kein Netz. Machen Sie die letzte Änderung rückgängig oder löschen Sie das Objekt.";
    MeshInvalid => "lowpoly.mesh.invalid", "The mesh data is damaged and cannot be used. Undo the last change or import the mesh again.", "Die Netzdaten sind beschädigt und unbrauchbar. Machen Sie die letzte Änderung rückgängig oder importieren Sie das Netz erneut.";
    SelectionEmpty => "lowpoly.selection.empty", "Nothing suitable is selected. Select vertices, edges or faces for this operation first.", "Nichts Passendes ist ausgewählt. Wählen Sie zuerst Punkte, Kanten oder Flächen für diesen Vorgang.";
    SelectionStale => "lowpoly.selection.stale", "The selection no longer matches the mesh. Select again.", "Die Auswahl passt nicht mehr zum Netz. Wählen Sie erneut aus.";
    OperationRefused => "lowpoly.operation.refused", "The operation cannot be applied with this selection or these values. Change the selection or the parameters.", "Die Operation lässt sich mit dieser Auswahl oder diesen Werten nicht anwenden. Ändern Sie die Auswahl oder die Parameter.";
    NothingChanged => "lowpoly.operation.nothing-changed", "The operation changed nothing. Change the selection or the parameters.", "Der Vorgang hat nichts verändert. Ändern Sie die Auswahl oder die Parameter.";
    OperationSelection => "lowpoly.operation.selection", "Select the faces, edges or vertices this operation edits, then start it again.", "Wählen Sie die Flächen, Kanten oder Eckpunkte, die diese Operation bearbeitet, und starten Sie sie erneut.";
    OperationClosed => "lowpoly.operation.closed", "No operation is open for this selection. Start it again.", "Für diese Auswahl ist keine Operation offen. Starten Sie sie erneut.";
    CameraViewUnknown => "lowpoly.camera.view", "This view does not exist. Choose front, back, left, right, top or bottom.", "Diese Ansicht gibt es nicht. Wählen Sie vorne, hinten, links, rechts, oben oder unten.";
    CameraNothingToFrame => "lowpoly.camera.frame", "There is nothing to frame. Add an object first.", "Es gibt nichts einzupassen. Fügen Sie zuerst ein Objekt hinzu.";
    NumberInvalid => "lowpoly.input.number-invalid", "A value is not a usable number. Enter a finite number.", "Ein Wert ist keine brauchbare Zahl. Geben Sie eine endliche Zahl ein.";
    PrimitiveUnknown => "lowpoly.input.primitive-unknown", "This primitive is not available. Choose one from the catalogue.", "Dieser Grundkörper ist nicht verfügbar. Wählen Sie einen aus dem Katalog.";
    DocumentTooLarge => "lowpoly.document.too-large", "The document exceeds what one edit can hold. Delete objects or layers, or split the work into several documents.", "Das Dokument übersteigt, was eine Änderung fassen kann. Löschen Sie Objekte oder Ebenen oder verteilen Sie die Arbeit auf mehrere Dokumente.";
    EditTooLarge => "lowpoly.edit.too-large", "This change is too large to save in one step. Apply it to a smaller part.", "Diese Änderung ist zu groß, um in einem Schritt gespeichert zu werden. Wenden Sie sie auf einen kleineren Teil an.";
    ExportFailed => "lowpoly.export.failed", "The mesh could not be exported. Check the mesh for damaged faces and try again.", "Das Netz konnte nicht exportiert werden. Prüfen Sie das Netz auf beschädigte Flächen und versuchen Sie es erneut.";
    MediaFormat => "lowpoly.media.format", "This file type is not supported. Use OBJ, PLY, STL, glTF, GLB, DWG, DXF, a lowpoly JSON or text document, or a ZIP holding an OBJ with its materials.", "Dieser Dateityp wird nicht unterstützt. Verwenden Sie OBJ, PLY, STL, glTF, GLB, DWG, DXF, ein Lowpoly-JSON- oder -Textdokument oder eine ZIP-Datei mit OBJ und Materialien.";
    MediaUnreadable => "lowpoly.media.unreadable", "The file is damaged or incomplete and could not be read. Export it again from the program that made it.", "Die Datei ist beschädigt oder unvollständig und konnte nicht gelesen werden. Exportieren Sie sie erneut aus dem Ursprungsprogramm.";
    MediaEmpty => "lowpoly.media.empty", "There are no polygon faces to transfer. Choose a file or objects that contain a mesh surface.", "Es gibt keine Flächen zu übertragen. Wählen Sie eine Datei oder Objekte mit einer Netzoberfläche.";
    MediaTooLarge => "lowpoly.media.too-large", "The model has more than 100,000 faces. Reduce it (decimate) in the program that made it, then import again.", "Das Modell hat mehr als 100.000 Flächen. Reduzieren Sie es (Dezimieren) im Ursprungsprogramm und importieren Sie erneut.";
    MediaFaceTooLarge => "lowpoly.media.face-too-large", "A face of the model has more than 1,024 corners. Triangulate it in the program that made it, then import again.", "Eine Fläche des Modells hat mehr als 1.024 Ecken. Triangulieren Sie sie im Ursprungsprogramm und importieren Sie erneut.";
    MediaUnsupported => "lowpoly.media.unsupported", "The file uses a feature that cannot be read, such as compressed geometry or external buffers. Export it as a self-contained, uncompressed GLB.", "Die Datei nutzt eine Funktion, die nicht gelesen werden kann, etwa komprimierte Geometrie oder externe Puffer. Exportieren Sie sie als eigenständige, unkomprimierte GLB.";
    MediaFull => "lowpoly.media.full", "The scene already holds 64 objects. Delete or join objects, or import with Replace.", "Die Szene enthält bereits 64 Objekte. Löschen oder verbinden Sie Objekte, oder importieren Sie mit Ersetzen.";
    ObjectLocked => "lowpoly.object.locked", "The object is locked. Unlock it in the object list first.", "Das Objekt ist gesperrt. Entsperren Sie es zuerst in der Objektliste.";
    GroupMissing => "lowpoly.object.group-missing", "No group is selected or the group no longer exists. Select a group in the object list.", "Keine Gruppe ist ausgewählt oder die Gruppe existiert nicht mehr. Wählen Sie eine Gruppe in der Objektliste.";
    ObjectSelectionNeeded => "lowpoly.object.selection-needed", "Select more objects: joining and aligning need two, distributing needs three.", "Wählen Sie mehr Objekte aus: Verbinden und Ausrichten brauchen zwei, Verteilen braucht drei.";
    PaintPhaseUnknown => "lowpoly.paint.phase-unknown", "The paint gesture has an unknown phase and was not applied. Release the pointer and start again.", "Die Malgeste hat eine unbekannte Phase und wurde nicht angewendet. Lassen Sie den Zeiger los und beginnen Sie erneut.";
    PaintTransientMissing => "lowpoly.paint.transient-context-required", "Painting needs the open window's working state, which is missing. Reopen the window and try again.", "Zum Malen fehlt der Arbeitszustand des geöffneten Fensters. Öffnen Sie das Fenster erneut und versuchen Sie es noch einmal.";
    UvUnwrap => "lowpoly.uv.unwrap", "The surface could not be unwrapped. Remove degenerate faces or mark more seams and try again.", "Die Fläche konnte nicht abgewickelt werden. Entfernen Sie entartete Flächen oder markieren Sie weitere Nähte und versuchen Sie es erneut.";
    UvMargin => "lowpoly.uv.margin", "The islands do not fit into the texture with this margin. Use a smaller margin or mark fewer seams.", "Die Inseln passen mit diesem Rand nicht in die Textur. Verwenden Sie einen kleineren Rand oder markieren Sie weniger Nähte.";
    UvBehindCamera => "lowpoly.uv.behind-camera", "Part of the selection lies behind the camera. Move the camera back so that it sees every selected face.", "Ein Teil der Auswahl liegt hinter der Kamera. Fahren Sie die Kamera zurück, bis sie jede ausgewählte Fläche sieht.";
    UvIslandsNeeded => "lowpoly.uv.islands-needed", "Distributing needs at least three islands. Select more islands.", "Zum Verteilen sind mindestens drei Inseln nötig. Wählen Sie weitere Inseln aus.";
    Internal => "lowpoly.editor.internal", "The editor hit an internal error and changed nothing. Try again, and reload the document if it repeats.", "Der Editor hatte einen internen Fehler und hat nichts verändert. Versuchen Sie es erneut und laden Sie das Dokument neu, falls er sich wiederholt.";
    @mesh {
        NothingSelected => MeshNothingSelected, "lowpoly.mesh.nothing-selected";
        NeedFaces => MeshNeedFaces, "lowpoly.mesh.need-faces";
        NeedEdges => MeshNeedEdges, "lowpoly.mesh.need-edges";
        NeedVertices => MeshNeedVertices, "lowpoly.mesh.need-vertices";
        NeedTwoVertices => MeshNeedTwoVertices, "lowpoly.mesh.need-two-vertices";
        UnknownElement => MeshUnknownElement, "lowpoly.mesh.unknown-element";
        InvalidParameter => MeshInvalidParameter, "lowpoly.mesh.invalid-parameter";
        NoChange => MeshNoChange, "lowpoly.mesh.no-change";
        AmountTooLarge => MeshAmountTooLarge, "lowpoly.mesh.amount-too-large";
        NonManifold => MeshNonManifold, "lowpoly.mesh.non-manifold";
        Degenerate => MeshDegenerate, "lowpoly.mesh.degenerate";
        NeedInteriorEdge => MeshNeedInteriorEdge, "lowpoly.mesh.need-interior-edge";
        NeedQuad => MeshNeedQuad, "lowpoly.mesh.need-quad";
        NeedHole => MeshNeedHole, "lowpoly.mesh.need-hole";
        NeedTwoLoops => MeshNeedTwoLoops, "lowpoly.mesh.need-two-loops";
        MirrorOverlap => MeshMirrorOverlap, "lowpoly.mesh.mirror-overlap";
        TooLarge => MeshTooLarge, "lowpoly.mesh.too-large";
        Empty => MeshEmpty, "lowpoly.mesh.empty";
        KnifeNoSurface => MeshKnifeNoSurface, "lowpoly.mesh.knife-off-surface";
        MaterialConflict => MeshMaterialConflict, "lowpoly.mesh.material-conflict";
    }
}

impl LowpolyFaultKind {
    /// 🧯️ This refusal as a [`Fault`]; `detail` is the technical cause for logs, never shown in place of the notice.
    pub fn fault(self, detail: impl Into<String>) -> Fault {
        Fault::new(FaultOrigin::App, FaultCode::new(self.code()), detail)
    }
}

/// 📢️ The localised notice table of every [`LowpolyFaultKind`], the editor's and viewer's `fault_notices`.
pub fn lowpoly_fault_notices() -> &'static [(&'static str, LocalizedLabel)] {
    static NOTICES: std::sync::LazyLock<Vec<(&'static str, LocalizedLabel)>> = std::sync::LazyLock::new(|| {
        LowpolyFaultKind::ALL.iter().map(|kind| { let (en, de) = kind.text(); (kind.code(), LocalizedLabel::native(en, de)) }).collect()
    });
    NOTICES.as_slice()
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
