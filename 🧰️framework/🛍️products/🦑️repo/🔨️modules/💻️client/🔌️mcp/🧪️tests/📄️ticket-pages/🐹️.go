package main

import (
 "encoding/json"
 "os"
 "testing"
 sandbox "github.com/usalu/semio/repo/workspace/sandbox"
)

func TestTicketPagesReassembleAndRejectStaleCursor(t *testing.T) {
 raw, err := os.ReadFile(sandbox.OriginPath("🧫️fixtures", "📄️ticket-pages", "🔣️.json")); if err != nil { t.Fatal(err) }
 var fixture struct { Text, Expected string; Size int }; if err := json.Unmarshal(raw, &fixture); err != nil { t.Fatal(err) }
 cursor, joined := "", ""
 for { page, next, err := ticketPage(fixture.Text, cursor, fixture.Size); if err != nil { t.Fatal(err) }; joined += page; if next == "" { break }; if _, _, err := ticketPage(fixture.Text+"changed", next, fixture.Size); err == nil { t.Fatal("stale cursor accepted") }; cursor = next }
 if joined != fixture.Expected { t.Fatalf("got %q, want %q", joined, fixture.Expected) }
}
