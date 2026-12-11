# React Window Retirement

The reactor collects deferred and arena-starved renders before dispatching SurfaceHidden. The hide removed the surface context, but the same turn still rendered the previously collected surface, terminating the actor. Surface mutations now wait for pending original renders; hiding forgets deferred and starved retries; the render pass checks current context ownership before reserving a queued surface. Tests cover selective retry retirement. Browser and build verification are owned by the main task.
