"""🔧 Insert the held frame owner in the captured fixture."""
def retirement_fixture(ticket):
    original=(ticket/'check-canvas-frame-grouped-fixture-dec13.rs').read_text()
    start=original.index('fn fixture_retire_painter(')
    stop=original.index('fn fixture_retire_handoff_port(',start)
    return original[:start]+(ticket/'check-canvas-frame-grouped-held-fixture-dec13.rs').read_text()+original[stop:]
