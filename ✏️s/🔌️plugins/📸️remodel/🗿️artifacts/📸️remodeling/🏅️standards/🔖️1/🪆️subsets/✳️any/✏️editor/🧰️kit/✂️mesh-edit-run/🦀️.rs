//! ✂️ Vocabulary and declaration of the mesh-editing tool run: job kinds, stages, counters, reasons and the framework
//! `ToolRunDefinition`, shared by the Model-mode tool and the job in the editor crate.

use semio_framework_tool_run::{JobKindId, ToolRunCounterDefinition, ToolRunDefinition, ToolRunReasonDefinition, ToolRunRebasePolicy, ToolRunReconfigurePolicy, ToolRunSettingsReads, ToolRunStageDefinition, ToolRunTraceKind, ToolRunVerdict};
use semio_ui_locale::LocalizedLabel;
use std::collections::BTreeMap;

/// 🆔️ The mesh-editing tool.
pub const MESH_EDIT_TOOL_ID: &str = "meshEdit";

/// 🏃️ The run job kind.
pub const MESH_EDIT_RUN_JOB_KIND: &str = "remodeling.mesh-edit.run";

/// 🔍️ The finalize revalidation job kind.
pub const MESH_EDIT_REVALIDATE_JOB_KIND: &str = "remodeling.mesh-edit.revalidate";

/// 🪟️ The Model window kind whose config holds the edit settings.
pub const MESH_EDIT_WINDOW_KIND_ID: &str = "remodeling-main";

/// 🧭️ The stages of a mesh edit, in order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MeshEditRunStage {
    Load,
    Edit,
    Store,
}

impl MeshEditRunStage {
    pub const ALL: [Self; 3] = [Self::Load, Self::Edit, Self::Store];

    pub fn index(self) -> u16 {
        self as u16
    }

    pub fn id(self) -> &'static str {
        match self {
            Self::Load => "load",
            Self::Edit => "edit",
            Self::Store => "store",
        }
    }

    pub fn label(self) -> LocalizedLabel {
        match self {
            Self::Load => LocalizedLabel::native("Reading the mesh", "Netz wird gelesen"),
            Self::Edit => LocalizedLabel::native("Editing the mesh", "Netz wird bearbeitet"),
            Self::Store => LocalizedLabel::native("Preparing the result", "Ergebnis wird vorbereitet"),
        }
    }
}

/// 🔢️ Counters every progress snapshot carries, in this order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MeshEditRunCounter {
    TrianglesBefore,
    TrianglesAfter,
    HolesFilled,
    HolesSkipped,
    ComponentsRemoved,
}

impl MeshEditRunCounter {
    pub const ALL: [Self; 5] = [Self::TrianglesBefore, Self::TrianglesAfter, Self::HolesFilled, Self::HolesSkipped, Self::ComponentsRemoved];

    pub fn index(self) -> u16 {
        self as u16
    }

    pub fn id(self) -> &'static str {
        match self {
            Self::TrianglesBefore => "trianglesBefore",
            Self::TrianglesAfter => "trianglesAfter",
            Self::HolesFilled => "holesFilled",
            Self::HolesSkipped => "holesSkipped",
            Self::ComponentsRemoved => "componentsRemoved",
        }
    }

    pub fn label(self) -> LocalizedLabel {
        match self {
            Self::TrianglesBefore => LocalizedLabel::native("Triangles before", "Dreiecke vorher"),
            Self::TrianglesAfter => LocalizedLabel::native("Triangles after", "Dreiecke nachher"),
            Self::HolesFilled => LocalizedLabel::native("Holes filled", "Geschlossene Löcher"),
            Self::HolesSkipped => LocalizedLabel::native("Holes left open", "Offen gelassene Löcher"),
            Self::ComponentsRemoved => LocalizedLabel::native("Parts removed", "Entfernte Teile"),
        }
    }
}

/// 🗒️ Why a step happened; codes are ordinals.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MeshEditRunReason {
    MeshLoaded,
    Edited,
    HolesSkipped,
    Unchanged,
    NoMesh,
    MeshUnreadable,
    InvalidSettings,
    NothingLeft,
    MeshNotStored,
    ResultReady,
    InputsChanged,
}

impl MeshEditRunReason {
    pub const ALL: [Self; 11] = [Self::MeshLoaded, Self::Edited, Self::HolesSkipped, Self::Unchanged, Self::NoMesh, Self::MeshUnreadable, Self::InvalidSettings, Self::NothingLeft, Self::MeshNotStored, Self::ResultReady, Self::InputsChanged];

    pub fn code(self) -> u16 {
        self as u16
    }

    pub fn id(self) -> &'static str {
        match self {
            Self::MeshLoaded => "meshLoaded",
            Self::Edited => "edited",
            Self::HolesSkipped => "holesSkipped",
            Self::Unchanged => "unchanged",
            Self::NoMesh => "noMesh",
            Self::MeshUnreadable => "meshUnreadable",
            Self::InvalidSettings => "invalidSettings",
            Self::NothingLeft => "nothingLeft",
            Self::MeshNotStored => "meshNotStored",
            Self::ResultReady => "resultReady",
            Self::InputsChanged => "inputsChanged",
        }
    }

    pub fn verdict(self) -> ToolRunVerdict {
        match self {
            Self::HolesSkipped | Self::Unchanged => ToolRunVerdict::Warning,
            Self::NoMesh | Self::MeshUnreadable | Self::InvalidSettings | Self::NothingLeft | Self::MeshNotStored | Self::InputsChanged => ToolRunVerdict::Danger,
            Self::MeshLoaded | Self::Edited | Self::ResultReady => ToolRunVerdict::Success,
        }
    }

    pub fn template(self) -> LocalizedLabel {
        match self {
            Self::MeshLoaded => LocalizedLabel::native("Mesh with {0} vertices and {1} triangles read", "Netz mit {0} Eckpunkten und {1} Dreiecken gelesen"),
            Self::Edited => LocalizedLabel::native("Edited mesh has {0} vertices and {1} triangles", "Bearbeitetes Netz hat {0} Eckpunkte und {1} Dreiecke"),
            Self::HolesSkipped => LocalizedLabel::native("{0} openings were left open (too large, or a lone triangle)", "{0} Öffnungen blieben offen (zu groß oder ein einzelnes Dreieck)"),
            Self::Unchanged => LocalizedLabel::native("Nothing changed with these settings", "Mit diesen Einstellungen hat sich nichts geändert"),
            Self::NoMesh => LocalizedLabel::native("There is no mesh to edit. Run a reconstruction or import a mesh first.", "Es gibt kein Netz zum Bearbeiten. Zuerst rekonstruieren oder ein Netz importieren."),
            Self::MeshUnreadable => LocalizedLabel::native("The stored mesh could not be read", "Das gespeicherte Netz konnte nicht gelesen werden"),
            Self::InvalidSettings => LocalizedLabel::native("These mesh edit settings are not valid", "Diese Einstellungen der Netzbearbeitung sind ungültig"),
            Self::NothingLeft => LocalizedLabel::native("The edit would remove every triangle; the mesh was kept", "Die Bearbeitung würde alle Dreiecke entfernen; das Netz bleibt erhalten"),
            Self::MeshNotStored => LocalizedLabel::native("The edited mesh is too large to store", "Das bearbeitete Netz ist zu groß zum Speichern"),
            Self::ResultReady => LocalizedLabel::native("Preview ready; finalize to keep it", "Vorschau bereit; zum Behalten abschließen"),
            Self::InputsChanged => LocalizedLabel::native("The mesh changed since the run started; the edit was withdrawn", "Das Netz hat sich seit dem Start geändert; die Bearbeitung wurde zurückgezogen"),
        }
    }
}

/// ⏯️ The mesh edit run declaration: `mutating`, `rebase: revalidate`, and a restart whenever the settings the window holds change.
pub fn mesh_edit_run_definition() -> ToolRunDefinition {
    ToolRunDefinition {
        receiving: semio_framework_tool_run::ToolRunReceivingLimits::REPORTS,
        mutating: true,
        finalization: Default::default(),
        surface: Default::default(),
        rebase: ToolRunRebasePolicy::Revalidate,
        reconfigure: ToolRunReconfigurePolicy::Restart,
        unit: LocalizedLabel::native("steps", "Schritte"),
        stages: MeshEditRunStage::ALL.iter().map(|stage| ToolRunStageDefinition { id: stage.id().into(), label: stage.label() }).collect(),
        counters: MeshEditRunCounter::ALL.iter().map(|counter| ToolRunCounterDefinition { id: counter.id().into(), label: counter.label() }).collect(),
        reasons: MeshEditRunReason::ALL.iter().map(|reason| ToolRunReasonDefinition { code: reason.code(), id: reason.id().into(), verdict: reason.verdict(), template: reason.template() }).collect(),
        trace: ToolRunTraceKind::None,
        run_job: JobKindId::new(MESH_EDIT_RUN_JOB_KIND),
        revalidate_job: Some(JobKindId::new(MESH_EDIT_REVALIDATE_JOB_KIND)),
        settings: ToolRunSettingsReads { config: Vec::new(), window_config: BTreeMap::from([(MESH_EDIT_WINDOW_KIND_ID.to_string(), vec!["/meshEdit".to_string()])]) },
        windows: vec![MESH_EDIT_WINDOW_KIND_ID.into()],
        member: None,
    }
}
