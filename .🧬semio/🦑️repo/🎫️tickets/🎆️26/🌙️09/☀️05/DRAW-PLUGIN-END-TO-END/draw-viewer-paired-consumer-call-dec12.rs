semio_s_artifact_draw_drawing_scene_mounted::with_viewer_lanes(operation, |layers, raster_sources, bounds| {
                        use semio_plugin::{BorrowedCanvas2dLane, Canvas2dSceneLane};
                        let lanes = [
                            BorrowedCanvas2dLane { lane: Canvas2dSceneLane::Layers, payload: layers.lane, digest: layers.digest, segments: layers.segments },
                            BorrowedCanvas2dLane { lane: Canvas2dSceneLane::RasterSources, payload: raster_sources.lane, digest: raster_sources.digest, segments: raster_sources.segments },
                        ];
                        canvas::render_mounted_lanes(&lanes, bounds, &canvas::config::current(cfg), view_state)
                    })