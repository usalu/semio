import { strict as assert } from "node:assert";
import { Database } from "bun:sqlite";

const fixture = await Bun.file("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🧪️tests/🔬️wgpu-shell-input/🖥️display-and-table-transfer/retired-world-maintenance.json").json();
using database = new Database(":memory:");
const actual = database.query(`
  WITH RECURSIVE inputs(step, has_caller, work, grant_items) AS (VALUES (1, 0, 0, 0), (2, 1, 0, 1), (3, 1, 1, 0), (4, 1, 1, 1)),
  turns(step, pending, chrome, birth_items) AS (
    VALUES (0, 1, 0, 0)
    UNION ALL
    SELECT inputs.step,
      CASE WHEN inputs.has_caller AND inputs.work AND inputs.grant_items THEN 0 ELSE turns.pending END,
      CASE WHEN NOT inputs.has_caller THEN 1 ELSE turns.chrome END,
      CASE WHEN inputs.has_caller AND inputs.work AND inputs.grant_items THEN 1 ELSE 0 END
    FROM turns JOIN inputs ON inputs.step = turns.step + 1
  ), fault(owner, faulted, work, grant_items) AS (VALUES (1, 1, 1, 0))
  SELECT (SELECT pending FROM turns WHERE step=1) AS ownerlessPending,
    (SELECT pending FROM turns WHERE step=2) AS deniedPending,
    (SELECT pending FROM turns WHERE step=3) AS zeroGrantPending,
    (SELECT pending FROM turns WHERE step=4) AS fundedPending,
    (SELECT birth_items FROM turns WHERE step=4) AS terrainBirthItems,
    (SELECT chrome FROM turns WHERE step=1) AS unrelatedChromeAdvanced,
    (SELECT owner > 0 AND NOT faulted FROM fault) AS faultBlockedPending,
    (SELECT owner FROM fault) AS faultOwnerRetained,
    (SELECT faulted AND NOT (work AND grant_items > 0) FROM fault) AS deniedRetryPreservesFault,
    (SELECT faulted AND work AND (grant_items + 1) > 0 FROM fault) AS fundedRetryClearsFault
`).get() as Record<string, number>;
assert.deepEqual(actual, { ...fixture, unrelatedChromeAdvanced: Number(fixture.unrelatedChromeAdvanced), faultBlockedPending: Number(fixture.faultBlockedPending), deniedRetryPreservesFault: Number(fixture.deniedRetryPreservesFault), fundedRetryClearsFault: Number(fixture.fundedRetryClearsFault) });
const base = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine";
const view = await Bun.file(`${base}/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🍱️view-chrome/🖼️chrome-frame-and-main-window/🦀️.rs`).text();
const dispatch = await Bun.file(`${base}/🎯️targets/🧊️wgpu/🧊️renderer/🛎️frame-actions/🔁️runtime-apply/🦀️.rs`).text();
const action = dispatch.slice(dispatch.indexOf("if matches!(work, FrameDeferredWork::ShellMaintenance)"));
assert.ok(!view.includes("advance_world3d_retirement_step()"));
assert.ok(view.includes("self.surfaces.chrome_maintenance_pending(&self.chrome)"));
assert.ok(action.includes("interaction.shell.surfaces.world3d_retirement_pending()"));
assert.ok(action.includes("if let Some(fault) = interaction.shell.surfaces.world3d_retirement_fault()"));
assert.ok(action.includes("mailbox.record_frame_fault(\"retired terrain owner refused\")"));
assert.ok(action.indexOf("advance_world3d_retirement_step_in(cx)") < action.indexOf("#[cfg(not(target_arch = \"wasm32\"))]"));
for (const required of ["cursor_value.phase = 0", "cursor_value.shell_maintenance = true", "*cursor = Some(cursor_value)", "cancel_interaction_reservation()", "runtime.return_interaction(interaction)", "return Err(error)"]) assert.ok(action.slice(0, action.indexOf("#[cfg(not(target_arch = \"wasm32\"))]")).includes(required), required);
const surfaces = await Bun.file(`${base}/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🫧️surfaces/🖼️chrome-frame-and-main-window/🦀️.rs`).text();
const retirement = surfaces.slice(surfaces.indexOf("pub fn advance_world3d_retirement_step_in"), surfaces.indexOf("pub fn close_component_world_step"));
assert.ok(surfaces.includes("!self.retired_world3d_states.is_empty() && self.world3d_retirement_fault.is_none()"));
assert.ok(retirement.indexOf("context.retirement_should_yield() || context.retained_grant().maximum_items == 0") < retirement.indexOf("self.world3d_retirement_fault = None"));
assert.ok(retirement.includes("context.retained_grant().restricted_by(Self::WORLD3D_RETIREMENT_TERRAIN_GRANT)"));
assert.equal(retirement.split("context.consume_retained(terrain.ownership)?").length - 1, 1);
assert.ok(retirement.indexOf("WorldTerrainMeshPublicationStep::Pending |") < retirement.indexOf("step_world3d_dynamic_retirement(state, context)?"));
console.log("SQLite agrees with the chrome retirement fixture.");
