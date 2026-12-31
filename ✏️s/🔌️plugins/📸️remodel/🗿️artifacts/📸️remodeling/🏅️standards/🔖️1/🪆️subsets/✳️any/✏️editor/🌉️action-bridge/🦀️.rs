//! 🌉️ Action bridge of the remodeling editor: the typed argument decoding that turns a manifest action invocation into a remodeling command. See [`super`].

use super::*;

//#region 🔖️ActionBridge
/// 🌉️ Host-args → typed-payload readers plus the action-id match — see `ArtifactEditor::command_from_action`
/// for why this exists (it did not before this migration). Kept in its own module so the routing table
/// above stays a routing table.
pub(super) mod args_bridge {
    use super::*;

    fn field<'a>(args: Option<&'a semio_framework_value::DslValue>, key: &str) -> Option<&'a semio_framework_value::DslValue> {
        args?.get(key)
    }

    /// 🔤️ A string arg — also accepts a number, so a select whose option ids are numeric (`textureSize`)
    /// reads the same whether the host sends `"2048"` or `2048`.
    fn text(args: Option<&semio_framework_value::DslValue>, key: &str) -> Option<String> {
        let value = field(args, key)?;
        value.as_str().map(str::to_owned).or_else(|| value.as_u64().map(|number| number.to_string())).or_else(|| value.as_i64().map(|number| number.to_string())).or_else(|| value.as_f64().map(|number| number.to_string()))
    }

    /// 🔢️ A numeric arg — also accepts a numeric string, which is how select-sourced numbers arrive.
    fn number(args: Option<&semio_framework_value::DslValue>, key: &str) -> Option<f64> {
        let value = field(args, key)?;
        value.as_f64().or_else(|| value.as_str()?.parse().ok())
    }

    fn flag(args: Option<&semio_framework_value::DslValue>, key: &str) -> Option<bool> {
        let value = field(args, key)?;
        value.as_bool().or_else(|| value.as_str()?.parse().ok())
    }

    fn vec3(args: Option<&semio_framework_value::DslValue>, key: &str) -> Option<[f64; 3]> {
        let items = field(args, key)?.as_array()?;
        Some([items.first()?.as_f64()?, items.get(1)?.as_f64()?, items.get(2)?.as_f64()?])
    }

    /// 🎚️ A Parameters panel control sends the edited setting as `{field, value}`; the command reads it as `{<field>: value}`.
    fn panel_edit(action: &str, args: Option<&semio_framework_value::DslValue>) -> Option<semio_framework_value::DslValue> {
        (action.starts_with("set") && action.ends_with("Params")).then_some(())?;
        Some(semio_framework_value::DslValue::object([(text(args, "field")?, field(args, "value")?.clone())]))
    }

    /// 🖱️ The World3d pointer payload: the point on the gesture plane, the pixel length there, the merge keys (Meta counts as
    /// Ctrl) and, when the host sends it, the camera as eye, target, up and 1 for orthographic.
    fn face_pointer_args(args: Option<&semio_framework_value::DslValue>) -> (Vec<f64>, f64, bool, bool, Vec<f64>) {
        let camera = field(args, "camera").and_then(|camera| {
            let orthographic = f64::from(u8::from(text(Some(camera), "projection").as_deref() == Some("orthographic")));
            Some([vec3(Some(camera), "position")?, vec3(Some(camera), "target")?, vec3(Some(camera), "up")?].concat().into_iter().chain([orthographic]).collect())
        });
        let held = |key: &str| flag(args, key).unwrap_or(false);
        (vec3(args, "position").map_or_else(Vec::new, |point| point.to_vec()), number(args, "unitsPerPixel").unwrap_or(0.0), held("shiftKey"), held("ctrlKey") || held("metaKey"), camera.unwrap_or_default())
    }

    fn unknown(action: &str) -> Fault {
        Fault::new(FaultOrigin::App, FaultCode::new("app.command.unsupported"), format!("remodeling has no command for action '{action}'"))
    }

    #[allow(clippy::too_many_lines)]
    pub fn command_from_action(action: &str, args: Option<&semio_framework_value::DslValue>) -> Result<RemodelingCommand, Fault> {
        let edited = panel_edit(action, args);
        let args = edited.as_ref().or(args);
        let text_or = |key: &str, fallback: &str| text(args, key).unwrap_or_else(|| fallback.to_string());
        let f64_or = |key: &str, fallback: f64| number(args, key).unwrap_or(fallback);
        let f32_or = |key: &str, fallback: f32| number(args, key).map_or(fallback, |value| value as f32);
        let u32_or = |key: &str, fallback: u32| number(args, key).map_or(fallback, |value| value as u32);
        let bool_or = |key: &str, fallback: bool| flag(args, key).unwrap_or(fallback);
        let u32_of = |key: &str| number(args, key).map(|value| value as u32);
        let f32_of = |key: &str| number(args, key).map(|value| value as f32);
        Ok(match action {
            "importFramePayload" => RemodelingCommand::ImportFramePayload(import_frame_payload::ImportFramePayload { payload: text_or("payload", ""), name: text_or("name", ""), index: u32_or("index", 0), total: u32_or("total", u32_or("index", 0).saturating_add(1)) }),
            "importVideoFramePayload" => RemodelingCommand::ImportVideoFramePayload(import_video_frame_payload::ImportVideoFramePayload {
                payload: text_or("payload", ""),
                name: text_or("name", ""),
                index: u32_or("index", 0),
                frame_index: u32_or("frameIndex", 0),
                timestamp_ms: f64_or("timestampMs", 0.0),
            }),
            "importVideoDone" => RemodelingCommand::ImportVideoDone(import_video_done::ImportVideoDone {
                name: text_or("name", ""),
                duration_ms: f64_or("durationMs", 0.0),
                frame_count: u32_or("frameCount", 0),
                width: u32_or("width", 0),
                height: u32_or("height", 0),
                codec: text_or("codec", ""),
            }),
            "importVideoBytesPayload" => RemodelingCommand::ImportVideoBytesPayload(import_video_bytes_payload::ImportVideoBytesPayload { payload: text_or("payload", ""), name: text_or("name", "") }),
            "addStream" => RemodelingCommand::AddStream(add_stream::AddStream { name: text_or("name", "Stream"), kind: text_or("kind", "image-sequence"), camera_id: text_or("cameraId", "") }),
            "removeStream" => RemodelingCommand::RemoveStream(remove_stream::RemoveStream { stream_id: text_or("streamId", "") }),
            "prepareGalleryPreview" => RemodelingCommand::PrepareGalleryPreview(prepare_gallery_preview::PrepareGalleryPreview { window_id: text_or("windowId", ""), asset_id: text_or("assetId", "") }),
            "setCameraPoseMode" => RemodelingCommand::SetCameraPoseMode(set_camera_pose_mode::SetCameraPoseMode { stream_id: text_or("streamId", ""), asset_id: text_or("assetId", ""), mode: text_or("mode", "") }),
            "setCameraPosition" => RemodelingCommand::SetCameraPosition(set_camera_position::SetCameraPosition { stream_id: text_or("streamId", ""), asset_id: text_or("assetId", ""), axis: text_or("axis", ""), value: f64_or("value", f64::NAN) }),
            "togglePhoto" => RemodelingCommand::TogglePhoto(toggle_photo::TogglePhoto { stream_id: text_or("streamId", ""), asset_id: text_or("assetId", "") }),
            "removePhoto" => RemodelingCommand::RemovePhoto(remove_photo::RemovePhoto { stream_id: text_or("streamId", ""), asset_id: text_or("assetId", "") }),
            "setStreamSync" => RemodelingCommand::SetStreamSync(set_stream_sync::SetStreamSync { stream_id: text_or("streamId", ""), sync_offset_ms: f64_or("syncOffsetMs", 0.0) }),
            "editCalibration" => RemodelingCommand::EditCalibration(edit_calibration::EditCalibration {
                camera_id: text_or("cameraId", ""),
                label: text(args, "label"),
                model: text(args, "model"),
                fx: number(args, "fx"),
                fy: number(args, "fy"),
                cx: number(args, "cx"),
                cy: number(args, "cy"),
                skew: number(args, "skew"),
                k1: f32_of("k1"),
                k2: f32_of("k2"),
                k3: f32_of("k3"),
                p1: f32_of("p1"),
                p2: f32_of("p2"),
                locked: flag(args, "locked"),
            }),
            "calibrateCameras" => RemodelingCommand::CalibrateCameras(calibrate_cameras::CalibrateCameras {}),
            "addGcp" => RemodelingCommand::AddGcp(add_gcp::AddGcp { name: text_or("name", "GCP"), world_x: f64_or("worldX", 0.0), world_y: f64_or("worldY", 0.0), world_z: f64_or("worldZ", 0.0) }),
            "removeGcp" => RemodelingCommand::RemoveGcp(remove_gcp::RemoveGcp { gcp_id: text_or("gcpId", "") }),
            "placeGcpObservation" => RemodelingCommand::PlaceGcpObservation(place_gcp_observation::PlaceGcpObservation {
                gcp_id: text_or("gcpId", ""),
                stream_id: text_or("streamId", ""),
                frame_index: u32_or("frameIndex", 0),
                pixel_x: f32_or("pixelX", 0.0),
                pixel_y: f32_or("pixelY", 0.0),
            }),
            "setIngestParams" => RemodelingCommand::SetIngestParams(set_ingest_params::SetIngestParams {
                frame_sample_stride: u32_of("frameSampleStride"),
                max_frames: u32_of("maxFrames"),
                downscale_long_edge_px: u32_of("downscaleLongEdgePx"),
                min_sharpness: f32_of("minSharpness"),
            }),
            "setFeatureParams" => RemodelingCommand::SetFeatureParams(set_feature_params::SetFeatureParams {
                detector: text(args, "detector"),
                target_count: u32_of("targetCount"),
                octaves: u32_of("octaves"),
                edge_threshold: f32_of("edgeThreshold"),
            }),
            "setMatchParams" => RemodelingCommand::SetMatchParams(set_match_params::SetMatchParams {
                matcher: text(args, "matcher"),
                ratio_test: f32_of("ratioTest"),
                cross_check: flag(args, "crossCheck"),
                sequential_window: u32_of("sequentialWindow"),
                max_pairs_per_frame: u32_of("maxPairsPerFrame"),
                loop_closure: flag(args, "loopClosure"),
            }),
            "setSfmParams" => RemodelingCommand::SetSfmParams(set_sfm_params::SetSfmParams {
                ransac_iterations: u32_of("ransacIterations"),
                ransac_threshold_px: f32_of("ransacThresholdPx"),
                min_track_length: u32_of("minTrackLength"),
                ba_max_iterations: u32_of("baMaxIterations"),
                robust_loss: text(args, "robustLoss"),
                huber_delta_px: f32_of("huberDeltaPx"),
            }),
            "setDenseParams" => RemodelingCommand::SetDenseParams(set_dense_params::SetDenseParams {
                resolution: text(args, "resolution"),
                window_radius_px: u32_of("windowRadiusPx"),
                min_view_consistency: u32_of("minViewConsistency"),
                confidence_threshold: f32_of("confidenceThreshold"),
                max_points: u32_of("maxPoints"),
            }),
            "setMeshParams" => RemodelingCommand::SetMeshParams(set_mesh_params::SetMeshParams {
                tsdf_voxel_size_mm: f32_of("tsdfVoxelSizeMm"),
                tsdf_truncation_mm: f32_of("tsdfTruncationMm"),
                decimate_target_triangles: u32_of("decimateTargetTriangles"),
                smoothing_iterations: u32_of("smoothingIterations"),
                texture_enabled: flag(args, "textureEnabled"),
                texture_size: u32_of("textureSize"),
                guarantee_watertight: flag(args, "guaranteeWatertight"),
                hole_fill_max_boundary_verts: u32_of("holeFillMaxBoundaryVerts"),
                self_intersection_check: flag(args, "selfIntersectionCheck"),
            }),
            "setMotionParams" => RemodelingCommand::SetMotionParams(set_motion_params::SetMotionParams {
                enabled: flag(args, "enabled"),
                max_tracks: u32_of("maxTracks"),
                track_window_px: u32_of("trackWindowPx"),
                min_track_quality: f32_of("minTrackQuality"),
                min_track_length_frames: u32_of("minTrackLengthFrames"),
            }),
            "setGeoParams" => RemodelingCommand::SetGeoParams(set_geo_params::SetGeoParams {
                enabled: flag(args, "enabled"),
                origin_lon: number(args, "originLon"),
                origin_lat: number(args, "originLat"),
                origin_alt: number(args, "originAlt"),
                gsd_m: f32_of("gsdM"),
                dsm_cell_m: f32_of("dsmCellM"),
                dtm_filter_radius_m: f32_of("dtmFilterRadiusM"),
                ortho_max_px: u32_of("orthoMaxPx"),
            }),
            "resetPlaceholderMesh" => RemodelingCommand::ResetPlaceholderMesh(reset_placeholder_mesh::ResetPlaceholderMesh {}),
            "clearSparse" => RemodelingCommand::ClearSparse(clear_sparse::ClearSparse {}),
            "clearDense" => RemodelingCommand::ClearDense(clear_dense::ClearDense {}),
            "clearMeshResult" => RemodelingCommand::ClearMeshResult(clear_mesh_result::ClearMeshResult {}),
            "clearTracks" => RemodelingCommand::ClearTracks(clear_tracks::ClearTracks {}),
            "clearGeoProducts" => RemodelingCommand::ClearGeoProducts(clear_geo_products::ClearGeoProducts {}),
            "clearResult" => RemodelingCommand::ClearResult(clear_result::ClearResult {}),
            "setCamera" => {
                let nested = field(args, "camera");
                let source = if nested.is_some() { nested } else { args };
                let default = model::windows::model::config::RemodelingModelWindowConfig::default().camera;
                RemodelingCommand::SetCamera(set_camera::SetCamera {
                    camera: store::Viewport3dOrbit {
                        position: vec3(source, "position").unwrap_or(default.position),
                        target: vec3(source, "target").unwrap_or(default.target),
                        zoom: number(source, "zoom").unwrap_or(default.zoom),
                        up: vec3(source, "up").or(default.up),
                    },
                })
            }
            "setLayerVisibility" => RemodelingCommand::SetLayerVisibility(set_layer_visibility::SetLayerVisibility { layer: text_or("layer", ""), visible: bool_or("visible", true) }),
            "setMeshEdit" => RemodelingCommand::SetMeshEdit(set_mesh_edit::SetMeshEdit { field: text_or("field", ""), value: text_or("value", "") }),
            "faceSelection" => RemodelingCommand::FaceSelection(face_selection::FaceSelection { verb: text_or("verb", &text_or("value", "")) }),
            "worldPointerDown" => {
                let (position, units_per_pixel, shift_key, ctrl_key, camera) = face_pointer_args(args);
                RemodelingCommand::WorldPointerDown(face_pointer::WorldPointerDown { position, units_per_pixel, shift_key, ctrl_key, camera })
            }
            "worldPointerMove" => {
                let (position, units_per_pixel, shift_key, ctrl_key, camera) = face_pointer_args(args);
                RemodelingCommand::WorldPointerMove(face_pointer::WorldPointerMove { position, units_per_pixel, shift_key, ctrl_key, camera })
            }
            "worldPointerUp" => {
                let (position, units_per_pixel, shift_key, ctrl_key, camera) = face_pointer_args(args);
                RemodelingCommand::WorldPointerUp(face_pointer::WorldPointerUp { position, units_per_pixel, shift_key, ctrl_key, camera })
            }
            "setInspection" => RemodelingCommand::SetInspection(set_inspection::SetInspection { field: text_or("field", ""), value: text_or("value", "") }),
            "setFrameCursor" => RemodelingCommand::SetFrameCursor(set_frame_cursor::SetFrameCursor { frame_ordinal: flag(args, "frameOrdinal").filter(|value| *value).map(|_| u32_or("value", 0)), stream_id: text(args, "streamId").or_else(|| field(args, "frameIndex").and_then(|_| text(args, "value"))), frame_index: u32_or("frameIndex", u32_or("value", 0)) }),
            "playFrames" => RemodelingCommand::PlayFrames(play_frames::PlayFrames { window_id: text(args, "windowId"), playback: field(args, "playback").map(|_| u32_or("playback", 0)) }),
            "setDisplayMode" => RemodelingCommand::SetDisplayMode(set_display_mode::SetDisplayMode { display: text_or("display", &text_or("value", "textured")) }),
            "worldPick" => RemodelingCommand::PickCamera(pick_camera::PickCamera { id: text(args, "id") }),
            "previousCamera" => RemodelingCommand::PreviousCamera(previous_camera::PreviousCamera {}),
            "nextCamera" => RemodelingCommand::NextCamera(next_camera::NextCamera {}),
            "viewCamera" => RemodelingCommand::ViewCamera(view_camera::ViewCamera {}),
            "alignTool" => RemodelingCommand::AlignTool(align_tool::AlignTool { tool: text_or("tool", "") }),
            "worldToolPick" => {
                let [x, y, z] = vec3(args, "position").unwrap_or_default();
                RemodelingCommand::AlignPick(align_pick::AlignPick { id: text_or("id", ""), x, y, z })
            }
            "alignScale" => RemodelingCommand::AlignScale(align_scale::AlignScale { distance: text_or("distance", &text_or("value", "")) }),
            "alignUnit" => RemodelingCommand::AlignUnit(align_unit::AlignUnit { unit: text_or("unit", &text_or("value", "m")) }),
            "setExportOption" => RemodelingCommand::SetExportOption(set_export_option::SetExportOption { option: text_or("option", "unit"), value: text_or("value", "auto") }),
            "alignGround" => RemodelingCommand::AlignGround(align_ground::AlignGround {}),
            "resetPlacement" => RemodelingCommand::ResetPlacement(reset_placement::ResetPlacement {}),
            "setPlacement" => RemodelingCommand::SetPlacement(set_placement::SetPlacement { field: text_or("field", ""), value: text_or("value", "") }),
            "proposeRegion" => RemodelingCommand::ProposeRegion(propose_region::ProposeRegion {}),
            "clearRegion" => RemodelingCommand::ClearRegion(clear_region::ClearRegion {}),
            "setRegion" => RemodelingCommand::SetRegion(set_region::SetRegion { field: text_or("field", ""), value: text_or("value", "") }),
            "relocateTargetVolume" => {
                let after = field(args, "after");
                let [px, py, pz] = vec3(after, "position").unwrap_or_default();
                let [sx, sy, sz] = vec3(after, "scale").unwrap_or_default();
                let turn = field(after, "quaternion").and_then(|value| value.as_array());
                let part = |at: usize| turn.and_then(|turn| turn.get(at)).and_then(|value| value.as_f64()).unwrap_or(f64::from(u8::from(at == 3)));
                RemodelingCommand::RelocateRegion(relocate_region::RelocateRegion { px, py, pz, qx: part(0), qy: part(1), qz: part(2), qw: part(3), sx, sy, sz })
            }
            "setSelection" => RemodelingCommand::AlignPick(align_pick::AlignPick { id: String::new(), x: 0.0, y: 0.0, z: 0.0 }),
            "setReportTable" => RemodelingCommand::SetReportTable(set_report_table::SetReportTable { table: text_or("table", &text_or("value", "frames")) }),
            "importFrames" => RemodelingCommand::ImportFrames(import_frames::ImportFrames {}),
            "importVideo" => RemodelingCommand::ImportVideo(import_video::ImportVideo {}),
            "importModel" => RemodelingCommand::ImportModel(import_model::ImportModel {}),
            "importModelFile" => RemodelingCommand::ImportModelFile(import_model_file::ImportModelFile { payload: text_or("payload", ""), name: text_or("name", "") }),
            "exportModel" => RemodelingCommand::ExportModel(export_model::ExportModel { format: text_or("format", &text_or("value", "glb")) }),
            "exportQcReport" => RemodelingCommand::ExportQcReport(export_qc_report::ExportQcReport {}),
            "exportMeshFile" => RemodelingCommand::ExportMeshFile(export_mesh_file::ExportMeshFile { format: text_or("format", "obj"), unit: text_or("unit", "auto"), up: text_or("up", "auto"), texture: text_or("texture", "original") }),
            "setActiveExample" => RemodelingCommand::SetActiveExample(set_active_example::SetActiveExample { example_id: text_or("exampleId", semio_s_artifact_remodel_remodeling_editor_kit::editor::remodeling::examples::REMODELING_EXAMPLE_BOOT_ID) }),
            "applyPreset" => RemodelingCommand::ApplyPreset(apply_preset::ApplyPreset { preset: text(args, "preset").unwrap_or_else(|| text_or("value", "balanced")) }),
            "importAbort" => RemodelingCommand::ImportAbort(import_abort::ImportAbort { reason: None }),
            _ => return Err(unknown(action)),
        })
    }
}
//#endregion 🔖️ActionBridge
