//! 🔨️ Table, image, surface and extension builders: the table and table row builders, the typestate image builder, the surface builder and the extension builder. See [`super`].

use super::*;

//#region 🔖️Builder
//#region 📊️Table
/// 📊️ A column-headed data table — `Component::Table`. Its rows are [`table_row`] children. Build with
/// [`table`].
pub struct TableBuilder {
    pub(super) base: NodeBase,
    pub(super) label: crate::Label,
    columns: crate::UiFixedList<crate::Label>,
    row_label: Option<crate::Label>,
    column_label: Option<crate::Label>,
    actions_label: Option<crate::Label>,
    pub(super) window: Option<crate::TreeWindow>,
    column_window: Option<crate::TreeWindow>,
    frozen_rows: Option<u32>,
    frozen_columns: Option<u32>,
    interaction_domain: Option<crate::UiText>,
    granularity: Option<crate::UiText>,
    row_headers: Option<bool>,
}

/// 🏓️ A table named `label` whose header reads `columns`. Its accessible name defaults to `label`.
pub fn table(label: crate::Label, columns: crate::UiFixedList<crate::Label>) -> TableBuilder {
    let mut base = NodeBase::stack(crate::Axis::Vertical);
    base.accessibility.label = Some(label.clone());
    TableBuilder { base, label, columns, row_label: None, column_label: None, actions_label: None, window: None, column_window: None, frozen_rows: None, frozen_columns: None, interaction_domain: None, granularity: None, row_headers: None }
}

impl TableBuilder {
    /// 🏷️ Reserves the row-header track.
    pub fn row_headers(mut self) -> Self { self.row_headers = Some(true); self }

    /// ↕️ Names the row and column domains for range status and navigation.
    pub fn axis_labels(mut self, row_label: crate::Label, column_label: crate::Label) -> Self {
        self.row_label = Some(row_label);
        self.column_label = Some(column_label);
        self
    }

    /// 🎬️ Names the trailing actions column.
    pub fn actions_label(mut self, label: crate::Label) -> Self {
        self.actions_label = Some(label);
        self
    }

    /// 🪟️ Declares which slice of the logical row list the built rows actually are — see
    /// [`crate::TreeWindow`].
    pub fn window(mut self, window: crate::TreeWindow) -> Self {
        self.window = Some(window);
        self
    }

    /// 🕹️ Makes every cell carrying a [`TableRowBuilder::cell_ids`] entry a pick target of the app-declared `domain` at `granularity`; the table's own `Activate` binding carries the `interactionSelect` verb.
    pub fn interaction_domain(mut self, domain: crate::UiText, granularity: crate::UiText) -> Self {
        self.interaction_domain = Some(domain);
        self.granularity = Some(granularity);
        self
    }

    /// 🧊️ Marks leading fixed rows and columns in the materialized table.
    pub fn frozen_bands(mut self, rows: u32, columns: u32) -> Self {
        self.frozen_rows = Some(rows);
        self.frozen_columns = Some(columns);
        self
    }

    /// ↔️ Declares which slice of the logical column list the headers and row cells contain.
    pub fn column_window(mut self, window: crate::TreeWindow) -> Self {
        self.column_window = Some(window);
        self
    }
}

impl HasBase for TableBuilder {
    fn base_mut(&mut self) -> &mut NodeBase {
        &mut self.base
    }
}

impl HasChildren for TableBuilder {}

impl HasStackLayout for TableBuilder {}

impl From<TableBuilder> for BuiltNode {
    fn from(builder: TableBuilder) -> Self {
        assemble(
            builder.base,
            crate::Component::Table(crate::TableProps {
                label: builder.label,
                columns: builder.columns,
                row_label: builder.row_label,
                column_label: builder.column_label,
                actions_label: builder.actions_label,
                window: builder.window,
                column_window: builder.column_window,
                frozen_rows: builder.frozen_rows,
                frozen_columns: builder.frozen_columns,
                keyboard_end: None,
                interaction_domain: builder.interaction_domain,
                granularity: builder.granularity,
                row_headers: builder.row_headers,
            }),
        )
    }
}

/// 🗄️ One table row — `Component::TableRow`. Cells, row actions and target are props, never child
/// records. Build with [`table_row`].
pub struct TableRowBuilder {
    pub(super) base: NodeBase,
    cells: crate::UiFixedList<crate::UiText>,
    pub(super) row_actions: crate::UiFixedList<crate::RowAction>,
    pub(super) target: Option<crate::RowTarget>,
    cell_ids: crate::UiFixedList<crate::UiText>,
    header: Option<crate::Label>,
}

/// 📋️ A table row reading `cells`, positional to its table's columns.
pub fn table_row(cells: crate::UiFixedList<crate::UiText>) -> TableRowBuilder {
    TableRowBuilder { base: NodeBase::stack(crate::Axis::Horizontal), cells, row_actions: crate::UiFixedList::default(), target: None, cell_ids: crate::UiFixedList::default(), header: None }
}

impl TableRowBuilder {
    /// 🏷️ Sets the authored row identity.
    pub fn header(mut self, header: crate::Label) -> Self { self.header = Some(header); self }

    /// ➕️ Appends one row action — a verb on the row's [`crate::RowTarget`].
    #[expect(clippy::result_large_err, reason = "A full row-action list returns its builder and original action owner for caller-directed retirement.")]
    pub fn try_row_action(mut self, row_action: crate::RowAction) -> Result<Self, (Self, crate::RowAction)> {
        match self.row_actions.try_push(row_action) {
            Ok(()) => Ok(self),
            Err(row_action) => Err((self, row_action)),
        }
    }

    /// 🧭️ Names the pick id of each cell, positional to the row's cells.
    pub fn cell_ids(mut self, cell_ids: crate::UiFixedList<crate::UiText>) -> Self {
        self.cell_ids = cell_ids;
        self
    }

    /// 🎯️ Sets the ONE target every row action and the activation of this row fire on.
    pub fn target(mut self, target: crate::RowTarget) -> Self {
        self.target = Some(target);
        self
    }
}

impl HasBase for TableRowBuilder {
    fn base_mut(&mut self) -> &mut NodeBase {
        &mut self.base
    }
}

impl HasChildren for TableRowBuilder {}

impl From<TableRowBuilder> for BuiltNode {
    fn from(builder: TableRowBuilder) -> Self {
        assemble(builder.base, crate::Component::TableRow(crate::TableRowProps { cells: builder.cells, row_actions: builder.row_actions, target: builder.target, cell_ids: builder.cell_ids, header: builder.header }))
    }
}
//#endregion 📊️Table

/// 📍️ Typestate marker: [`ImageBuilder::alt`]/[`ImageBuilder::decorative`] not yet called. An [Design notes](README.md#source-notes-128).
pub struct NoAlt;

/// 📌️ Typestate marker: [`ImageBuilder::alt`] or [`ImageBuilder::decorative`] was called, so the image
/// carries a decided accessible name (either real alt text or an explicit decorative opt-out). Only
/// `ImageBuilder<HasAlt>` implements `Into<BuiltNode>`, which is what makes [`Buildable::build`]
/// available on it and not on `ImageBuilder<NoAlt>`.
pub struct HasAlt(ImageAlt);

/// 🖼️ Whether an [`ImageBuilder`] carries real accessible text or has deliberately opted out —
/// `ImageBuilder<HasAlt>` stores this value directly in its typestate payload, so no optional runtime
/// invariant or panicking owner transition exists.
#[expect(clippy::large_enum_variant, reason = "Image accessibility typestate owns its bounded label inline without an extra allocation during construction.")]
enum ImageAlt {
    Text(crate::Label),
    Decorative,
}

/// 💿️ An image — `Component::Image`. Build with [`image`], which returns `ImageBuilder<NoAlt>`; call [Design notes](README.md#source-notes-152).
#[doc = concat!("```compile_fail\n", include_str!("../../🧪️tests/🚫️image-description-required/🦀️.rs"), "\n```\n\n")]
#[doc = concat!("```\n", include_str!("../../🧪️tests/🖼️image-described/🦀️.rs"), "\n```")]
pub struct ImageBuilder<State = NoAlt> {
    pub(super) base: NodeBase,
    src: crate::UiText,
    source_body_bytes: Option<u32>,
    pub(super) alt: State,
}

/// 📥️ An image loaded from `src`, in state [`NoAlt`] — call [`ImageBuilder::alt`] or
/// [`ImageBuilder::decorative`] before `.try_build()` becomes callable at all.
// 🚫️async: U1 run-to-completion frame transaction — see ticket 26/08/20 📌️important.md
pub fn image(src: crate::UiText) -> ImageBuilder<NoAlt> {
    ImageBuilder { base: NodeBase::leaf(), src, source_body_bytes: None, alt: NoAlt }
}

impl<State> ImageBuilder<State> {
    /// ♿️ Supplies the accessible alt text, unlocking `.try_build()` by transitioning to [`HasAlt`].
    pub fn alt(self, alt: crate::Label) -> ImageBuilder<HasAlt> {
        ImageBuilder { base: self.base, src: self.src, source_body_bytes: self.source_body_bytes, alt: HasAlt(ImageAlt::Text(alt)) }
    }

    /// 🙈️ Explicitly opts out: the image is decorative and hidden from the accessibility tree.
    /// Unlocks `.try_build()` by transitioning to [`HasAlt`], the same as [`ImageBuilder::alt`].
    pub fn decorative(self) -> ImageBuilder<HasAlt> {
        ImageBuilder { base: self.base, src: self.src, source_body_bytes: self.source_body_bytes, alt: HasAlt(ImageAlt::Decorative) }
    }
}

impl ImageBuilder<HasAlt> {
    /// 📼️ Attaches the single retained source carrier keyed by this image source.
    #[expect(clippy::result_large_err, reason = "A rejected carrier retains its builder and exact node ownership.")]
    pub fn try_source_body(mut self, bytes: u32, carrier: BuiltNode) -> Result<Self, (Self, BuiltNode)> {
        if bytes == 0 || self.source_body_bytes.is_some() || carrier.key != self.src {
            return Err((self, carrier));
        }
        if let Err(carrier) = self.base.children.try_push(carrier) {
            return Err((self, carrier));
        }
        self.source_body_bytes = Some(bytes);
        Ok(self)
    }
}

impl<State> HasBase for ImageBuilder<State> {
    fn base_mut(&mut self) -> &mut NodeBase {
        &mut self.base
    }
}

impl From<ImageBuilder<HasAlt>> for BuiltNode {
    fn from(builder: ImageBuilder<HasAlt>) -> Self {
        let ImageBuilder { mut base, src, source_body_bytes, alt } = builder;
        let HasAlt(alt) = alt;
        let alt_label = match alt {
            ImageAlt::Text(label) => {
                base.accessibility.label.get_or_insert_with(|| label.clone());
                Some(label)
            }
            ImageAlt::Decorative => {
                base.accessibility.hidden = true;
                None
            }
        };
        assemble(base, crate::Component::Image(crate::ImageProps { src, alt: alt_label, source_body_bytes }))
    }
}
//#endregion 🖼️Image

//#region 🗺️Surface
/// 🗺️ An embedded product surface — `Component::Surface`. Build with [`surface`].
pub struct SurfaceBuilder {
    pub(super) base: NodeBase,
    pub(super) props: crate::SurfaceProps,
}

/// 🎒️ A surface carrying `props` verbatim — every field of [`crate::SurfaceProps`] is the product's
/// own concern, not something this builder second-guesses.
// 🚫️async: U1 run-to-completion frame transaction — see ticket 26/08/20 📌️important.md
pub fn surface(props: crate::SurfaceProps) -> SurfaceBuilder {
    SurfaceBuilder { base: NodeBase::leaf(), props }
}

impl HasBase for SurfaceBuilder {
    fn base_mut(&mut self) -> &mut NodeBase {
        &mut self.base
    }
}

/// 👶️ A surface's children are NOT rendered chrome — a renderer draws `props` and nothing else. They [Design notes](README.md#source-notes-232).
impl HasChildren for SurfaceBuilder {}

impl From<SurfaceBuilder> for BuiltNode {
    fn from(builder: SurfaceBuilder) -> Self {
        assemble(builder.base, crate::Component::Surface(builder.props))
    }
}
//#endregion 🗺️Surface

//#region 🧩️Extension
/// 🧩️ An external plugin slot — `Component::Extension`. Build with [`extension`].
pub struct ExtensionBuilder {
    pub(super) base: NodeBase,
    extension: crate::UiText,
    pub(super) props: crate::UiValue,
}

/// 🔌️ An extension slot addressed by `name`.
// 🚫️async: U1 run-to-completion frame transaction — see ticket 26/08/20 📌️important.md
pub fn extension(name: crate::UiText) -> ExtensionBuilder {
    ExtensionBuilder { base: NodeBase::leaf(), extension: name, props: crate::UiValue::Null }
}

impl ExtensionBuilder {
    /// 📦️ Sets the opaque props payload passed to the slot.
    pub fn props(mut self, props: crate::UiValue) -> Self {
        self.props = props;
        self
    }
}

impl HasBase for ExtensionBuilder {
    fn base_mut(&mut self) -> &mut NodeBase {
        &mut self.base
    }
}

impl From<ExtensionBuilder> for BuiltNode {
    fn from(builder: ExtensionBuilder) -> Self {
        assemble(builder.base, crate::Component::Extension(crate::ExtensionProps { extension: builder.extension, props: builder.props }))
    }
}
//#endregion 🧩️Extension
//#endregion 🔖️Builder
